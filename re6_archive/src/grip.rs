//! Mesh-aware finger grip: collision data, cached distance field, and the per-chain solver.
//!
//! Engine-side math only (glam types via Bevy, no ECS). The Bevy glue — when to solve, temporal
//! state, writing joint rotations — lives in `examples/play.rs` (`procedural_finger_grip`).
//! Design notes and measurements: `AGENT_HANDOFF.md` "Dynamic mesh-aware finger grip".
//!
//! Frames: everything here is in the **weapon-root frame** (the weapon render mesh's bind frame).
//! Callers pass the wrist matrix already expressed in that frame, so no per-sample transforms.
//!
//! Cost model: per-triangle queries happen only (a) once at load (`DistanceField::build`) and
//! (b) in `GripMesh::closest`, which callers run only on solve ticks for the fingertip goal.
//! The solver inner loop (`solve_chain`) reads the cached field only.

use bevy::math::{IVec3, Mat4, Quat, Vec3};
use bevy::transform::components::Transform;

use crate::bevy_bridge::build_rig;
use crate::model::{ModError, Model};

/// Tunables. `Default` = shipped values; `from_env` applies `GRIP_*` overrides for live tuning.
/// Lengths in cm, angles in rad, rates per second.
#[derive(Debug, Clone)]
pub struct GripParams {
    /// Phalanx radius: joint / tip samples are bone-centre points, the skin is this far out.
    pub finger_radius: f32,
    /// Extra padding between finger skin and prop surface (env `GRIP_PAD_MM`, millimetres).
    pub pad: f32,
    /// Influence ramp on the animated finger-to-surface distance: full at `near`, none at `far`.
    pub near: f32,
    pub far: f32,
    /// Hinge range relative to the animated pose (− extend, + curl).
    pub limit: (f32, f32),
    /// CCD warm start: per-step clamp, passes, and tip-at-goal deadband.
    pub ccd_step: f32,
    pub ccd_iters: usize,
    pub deadband: f32,
    /// Contact refinement: coarse → fine probe steps.
    pub descent_steps: [f32; 4],
    /// Cost weights: penetration (per cm² of padding violation), hold (per rad² from last target).
    pub pen_weight: f32,
    pub hold_weight: f32,
    /// Output smoothing per 60 Hz frame (`GRIP_ALPHA`); frame-rate independent via `alpha_for`.
    pub alpha: f32,
    /// Angular velocity cap on the smoothed output.
    pub max_vel: f32,
    /// Maximum re-solve rate per chain (`GRIP_SOLVE_HZ`); output smoothing still runs every frame.
    pub solve_hz: f32,
    /// Re-solve hysteresis: a new target replaces the cached one only if some joint moved more
    /// than this (rad). Kills sub-step probe noise (the descent's finest step is 0.03).
    pub target_deadband: f32,
    /// A hand freezes once every chain's output is within this of its target (rad).
    pub freeze_eps: f32,
    /// Input change that wakes a chain: wrist translation (cm) / any joint rotation (rad).
    pub wake_pos: f32,
    pub wake_rot: f32,
    /// Distance field node spacing and narrow band (`GRIP_FIELD_CELL`, cm).
    pub field_cell: f32,
    pub field_band: f32,
    /// Support-hand palm push-out: max wrist pivot (rad).
    pub palm_max: f32,
    /// Finger lanes: neighbouring fingers of one hand get their goal probe biased this far apart
    /// along the weapon's long axis (cm), so they wrap side by side instead of crossing on the same
    /// closest point (`GRIP_LANE`, 0 disables). The thumb keeps the plain closest point.
    pub lane: f32,
    /// `GRIP_WRAP=1`: aim each fingertip at the prop's *far* surface along the palm→tip ray, so the
    /// fingers wrap around the prop instead of stopping on the nearest surface point.
    pub wrap: bool,
}

impl Default for GripParams {
    fn default() -> Self {
        Self {
            finger_radius: 0.8,
            pad: 0.6,
            near: 6.0,
            far: 12.0,
            limit: (-0.30, 1.20),
            ccd_step: 0.20,
            ccd_iters: 4,
            deadband: 0.35,
            descent_steps: [0.24, 0.12, 0.06, 0.03],
            pen_weight: 50.0,
            hold_weight: 8.0,
            alpha: 0.15,
            max_vel: 6.0,
            solve_hz: 30.0,
            target_deadband: 0.04,
            freeze_eps: 0.001,
            wake_pos: 0.02,
            wake_rot: 0.002,
            field_cell: 0.5,
            field_band: 2.5,
            palm_max: 0.20,
            lane: 0.6,
            wrap: false,
        }
    }
}

impl GripParams {
    pub fn from_env() -> Self {
        let mut p = Self::default();
        let get = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
        if let Some(v) = get("GRIP_PAD_MM") { p.pad = v / 10.0 }
        if let Some(v) = get("GRIP_ALPHA") { p.alpha = v.clamp(0.01, 1.0) }
        if let Some(v) = get("GRIP_SOLVE_HZ") { p.solve_hz = v.max(1.0) }
        if let Some(v) = get("GRIP_FIELD_CELL") { p.field_cell = v.clamp(0.1, 2.0) }
        if let Some(v) = get("GRIP_PALM_MAX") { p.palm_max = v.clamp(0.05, 1.2) }
        if let Some(v) = get("GRIP_LANE") { p.lane = v.clamp(0.0, 4.0) }
        if std::env::var("GRIP_WRAP").is_ok_and(|v| v == "1") { p.wrap = true }
        p
    }
    /// Skin + padding: the clearance every finger sample must keep from the surface.
    pub fn contact(&self) -> f32 { self.finger_radius + self.pad }
    /// Smoothing factor for a `dt` frame equal to `alpha` per 1/60 s.
    pub fn alpha_for(&self, dt: f32) -> f32 { 1.0 - (1.0 - self.alpha).powf(dt * 60.0) }
}

/// Signed surface query result (negative `dist` = inside, by the outward normal).
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub dist: f32,
    pub point: Vec3,
    pub normal: Vec3,
}

/// LOD0 triangle surface of a held prop in the weapon-root frame.
#[derive(Debug, Clone, Default)]
pub struct GripMesh {
    pub triangles: Vec<[Vec3; 3]>,
    /// Outward unit normal per triangle (mean authored vertex normal; winding fallback).
    pub normals: Vec<Vec3>,
    /// Dominant skinning bone **id** per triangle (e.g. shotgun pump slide = id 1).
    pub bones: Vec<u16>,
}

impl GripMesh {
    /// LOD0, non-shadow primitives of a weapon/prop `.mod`, in its root-bone bind frame.
    pub fn from_model(model: &Model, data: &[u8]) -> Result<Self, ModError> {
        let rig = build_rig(&model.bones);
        let inv = rig.locals.first().map_or(Mat4::IDENTITY, |r| r.inverse());
        let mut out = Self::default();
        for (p, mp) in model.decode(data)?.into_iter().zip(&model.primitives) {
            if !mp.in_lod0() || mp.is_shadow_shell() { continue }
            for ix in p.indices.chunks_exact(3) {
                let Some(v) = ix.iter().map(|&i| p.vertices.get(i as usize)).collect::<Option<Vec<_>>>() else { continue };
                let tri = [0, 1, 2].map(|k| inv.transform_point3(Vec3::from_array(v[k].position)));
                let wind = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                let mean = inv.transform_vector3(v.iter().map(|v| Vec3::from_array(v.normal)).sum::<Vec3>()).normalize_or_zero();
                // Dominant bone of the first vertex's heaviest influence (props are rigid per part).
                let w = &v[0];
                let k = (0..4).fold(0, |b, i| if w.weights[i] > w.weights[b] { i } else { b });
                let bone = model.bones.get(w.joints[k] as usize).map_or(0, |b| b.id as u16);
                out.triangles.push(tri);
                out.normals.push(if mean == Vec3::ZERO { wind } else { mean });
                out.bones.push(bone);
            }
        }
        Ok(out)
    }

    /// Triangle indices skinned to bone id `bone` (`invert` = everything else).
    pub fn zone(&self, bone: u16, invert: bool) -> Vec<usize> {
        (0..self.triangles.len()).filter(|&i| (self.bones[i] == bone) != invert).collect()
    }

    /// Exact signed closest-surface query over `tris` (brute force: solve ticks only).
    pub fn closest(&self, p: Vec3, tris: &[usize]) -> Option<Hit> {
        let mut best: Option<(f32, f32, usize, Vec3)> = None; // (dist, alignment, tri, point)
        for &i in tris {
            let t = &self.triangles[i];
            let q = closest_point_triangle(p, t[0], t[1], t[2]);
            let d = p.distance(q);
            let align = if d > 1e-6 { ((p - q) / d).dot(self.normals[i]).abs() } else { 1.0 };
            if better(d, align, best.map(|b| (b.0, b.1))) { best = Some((d, align, i, q)) }
        }
        best.map(|(d, _, i, q)| {
            let n = self.normals[i];
            Hit { dist: if (p - q).dot(n) < 0.0 { -d } else { d }, point: q, normal: n }
        })
    }
}

/// Nearest wins; near-ties (shared edges/vertices) go to the face whose normal best matches the
/// query direction, which makes the inside/outside sign correct at convex edges.
fn better(d: f32, align: f32, cur: Option<(f32, f32)>) -> bool {
    match cur {
        None => true,
        Some((bd, ba)) => d < bd - 1e-4 || (d <= bd + 1e-4 && align > ba),
    }
}

/// Narrow-band signed distance field sampled on a regular grid (trilinear lookup), built once
/// per weapon at load. Outside the band (or the grid) it reads `+band`: far enough that no
/// padding term fires. Deep interiors (> band from every face) also read `+band` — fine for
/// fingers, which never get there from outside.
#[derive(Debug, Clone)]
pub struct DistanceField {
    origin: Vec3,
    cell: f32,
    dims: IVec3,
    band: f32,
    d: Vec<f32>,
}

impl DistanceField {
    pub fn build(mesh: &GripMesh, cell: f32, band: f32) -> Self {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for t in &mesh.triangles { for v in t { lo = lo.min(*v); hi = hi.max(*v) } }
        if mesh.triangles.is_empty() { lo = Vec3::ZERO; hi = Vec3::ZERO }
        let origin = lo - Vec3::splat(band + cell);
        let dims = ((hi + Vec3::splat(band + cell) - origin) / cell).ceil().as_ivec3() + IVec3::ONE;
        let count = (dims.x * dims.y * dims.z) as usize;
        let mut d = vec![band; count];
        let mut abs = vec![band; count];
        let mut align = vec![0.0f32; count];
        for (i, t) in mesh.triangles.iter().enumerate() {
            let n = mesh.normals[i];
            let tlo = ((t[0].min(t[1]).min(t[2]) - Vec3::splat(band) - origin) / cell).floor().as_ivec3().max(IVec3::ZERO);
            let thi = ((t[0].max(t[1]).max(t[2]) + Vec3::splat(band) - origin) / cell).ceil().as_ivec3().min(dims - IVec3::ONE);
            for z in tlo.z..=thi.z { for y in tlo.y..=thi.y { for x in tlo.x..=thi.x {
                let p = origin + IVec3::new(x, y, z).as_vec3() * cell;
                let q = closest_point_triangle(p, t[0], t[1], t[2]);
                let dist = p.distance(q);
                if dist >= band { continue }
                let k = ((z * dims.y + y) * dims.x + x) as usize;
                let al = if dist > 1e-6 { ((p - q) / dist).dot(n).abs() } else { 1.0 };
                if better(dist, al, Some((abs[k], align[k]))) {
                    abs[k] = dist;
                    align[k] = al;
                    d[k] = if (p - q).dot(n) < 0.0 { -dist } else { dist };
                }
            }}}
        }
        Self { origin, cell, dims, band, d }
    }

    /// Saturation value: samples at `>= band` mean "farther than the band", not a distance.
    pub fn band(&self) -> f32 { self.band }

    /// Trilinear signed distance at `p` (weapon-root frame).
    pub fn sample(&self, p: Vec3) -> f32 {
        let g = (p - self.origin) / self.cell;
        let i = g.floor().as_ivec3();
        if i.cmplt(IVec3::ZERO).any() || (i + IVec3::ONE).cmpge(self.dims).any() { return self.band }
        let f = g - i.as_vec3();
        let at = |x: i32, y: i32, z: i32| self.d[(((i.z + z) * self.dims.y + i.y + y) * self.dims.x + i.x + x) as usize];
        let lx = |y, z| at(0, y, z) + (at(1, y, z) - at(0, y, z)) * f.x;
        let ly = |z| lx(0, z) + (lx(1, z) - lx(0, z)) * f.y;
        ly(0) + (ly(1) - ly(0)) * f.z
    }

    /// Outward direction (normalized central-difference gradient).
    pub fn gradient(&self, p: Vec3) -> Vec3 {
        let h = self.cell * 0.5;
        Vec3::new(
            self.sample(p + Vec3::X * h) - self.sample(p - Vec3::X * h),
            self.sample(p + Vec3::Y * h) - self.sample(p - Vec3::Y * h),
            self.sample(p + Vec3::Z * h) - self.sample(p - Vec3::Z * h),
        ).normalize_or_zero()
    }

    pub fn memory_bytes(&self) -> usize { self.d.len() * 4 }
}

/// Chain FK with hinge angles `theta` scaled by `w`; matrices knuckle → last joint.
pub fn chain_world(wrist: Mat4, base: &[Transform], hinge: &[Option<Vec3>], theta: &[f32], w: f32) -> Vec<Mat4> {
    let mut m = wrist;
    base.iter().enumerate().map(|(j, t)| {
        let mut t = *t;
        if let Some(a) = hinge[j] { t.rotation = t.rotation * Quat::from_axis_angle(a, theta[j] * w) }
        m *= t.compute_matrix();
        m
    }).collect()
}

/// Approximate fingertip pad: 3/4 of the last segment's length past the distal joint.
pub fn chain_tip(mats: &[Mat4], base: &[Transform]) -> Vec3 {
    let n = mats.len();
    if n < 2 { return mats[0].w_axis.truncate() }
    mats[n - 1].transform_point3(base[n - 1].translation * 0.75)
}

/// Collision samples of the segment driven by joint `j`: midpoint and end (tip for the last).
pub fn segment_samples(mats: &[Mat4], base: &[Transform], j: usize) -> [Vec3; 2] {
    let a = mats[j].w_axis.truncate();
    let b = if j + 1 < mats.len() { mats[j + 1].w_axis.truncate() } else { chain_tip(mats, base) };
    [a.lerp(b, 0.5), b]
}

/// Signed clearance of every segment sample (for traces / regression checks).
pub fn clearances(field: &DistanceField, mats: &[Mat4], base: &[Transform]) -> Vec<f32> {
    (0..mats.len()).flat_map(|j| segment_samples(mats, base, j)).map(|p| field.sample(p)).collect()
}

/// March from `from` (outside the prop) along `dir` and return the point just *inside* the far
/// surface — where a wrapped fingertip presses. `closest()` can only ever offer the near surface,
/// so a fingertip that already rests on the prop has nothing left to curl toward and the hand reads
/// as an open, loose grip (Hydra forend). The field is a signed distance, so the ray enters
/// (`<= 0`) and must come back out (`> 0`); `None` when it does not pierce anything in `max_len`.
pub fn far_contact(
    field: &DistanceField,
    from: Vec3,
    dir: Vec3,
    max_len: f32,
    contact: f32,
) -> Option<Vec3> {
    let step = (field.cell * 0.5).max(0.25);
    let (mut t, mut entered) = (0.0, false);
    while t < max_len {
        t += step;
        let s = field.sample(from + dir * t);
        if s <= 0.0 {
            entered = true;
        } else if entered {
            return Some(from + dir * (t - contact).max(0.0));
        }
    }
    None
}

/// One chain's solve inputs, all in the weapon-root frame.
pub struct ChainSolve<'a> {
    pub wrist: Mat4,
    pub base: &'a [Transform],
    pub hinge: &'a [Option<Vec3>],
    /// Fingertip target (surface point + normal · contact).
    pub goal: Vec3,
    /// CCD warm start and hold reference (last target).
    pub prev: &'a [f32],
}

/// CCD toward the goal, then coordinate-descent contact refinement on
/// `J = pen·Σ max(0, contact − d)² + |tip − goal|² + hold·|θ − θ_prev|²` (field lookups only).
/// Descent runs from the CCD result and from θ = 0; the cheaper start wins.
pub fn solve_chain(p: &GripParams, field: &DistanceField, c: &ChainSolve) -> Vec<f32> {
    let n = c.base.len();
    let contact = p.contact();
    let mut solved = c.prev.to_vec();
    solved.resize(n, 0.0);
    'ccd: for _ in 0..p.ccd_iters {
        for j in (0..n).rev() {
            let Some(a) = c.hinge[j] else { continue };
            let mats = chain_world(c.wrist, c.base, c.hinge, &solved, 1.0);
            let tip = chain_tip(&mats, c.base);
            if tip.distance(c.goal) < p.deadband { break 'ccd }
            let origin = mats[j].w_axis.truncate();
            let axis = mats[j].transform_vector3(a).normalize_or_zero();
            let (to_tip, to_goal) = (tip - origin, c.goal - origin);
            let (pt, pg) = (to_tip - axis * axis.dot(to_tip), to_goal - axis * axis.dot(to_goal));
            if pt.length_squared() < 1e-4 || pg.length_squared() < 1e-4 { continue }
            let ang = axis.dot(pt.cross(pg)).atan2(pt.dot(pg)).clamp(-p.ccd_step, p.ccd_step);
            solved[j] = (solved[j] + ang).clamp(p.limit.0, p.limit.1);
        }
    }
    let cost = |th: &[f32]| {
        let mats = chain_world(c.wrist, c.base, c.hinge, th, 1.0);
        let pen: f32 = (0..n).flat_map(|j| segment_samples(&mats, c.base, j))
            .map(|s| (contact - field.sample(s)).max(0.0).powi(2)).sum();
        let hold: f32 = th.iter().zip(c.prev).map(|(a, b)| (a - b) * (a - b)).sum();
        p.pen_weight * pen + chain_tip(&mats, c.base).distance_squared(c.goal) + p.hold_weight * hold
    };
    let descend = |mut th: Vec<f32>| {
        let mut cur = cost(&th);
        for step in p.descent_steps {
            for _sweep in 0..2 {
                let mut moved = false;
                for j in 0..n {
                    if c.hinge[j].is_none() { continue }
                    for d in [-step, step] {
                        let t = (th[j] + d).clamp(p.limit.0, p.limit.1);
                        if t == th[j] { continue }
                        let mut trial = th.clone();
                        trial[j] = t;
                        let cst = cost(&trial);
                        if cst < cur - 1e-4 { th = trial; cur = cst; moved = true; break }
                    }
                }
                if !moved { break }
            }
        }
        (cur, th)
    };
    let (ca, a) = descend(solved);
    let (cb, b) = descend(vec![0.0; n]);
    if cb < ca { b } else { a }
}

/// Support-hand palm push-out: a wrist pivot (weapon frame, about the wrist) that lifts palm
/// samples violating `contact` out along the field gradient. `palm` = palm sample points for
/// the *current* wrist. Returns the rotation vector (axis · angle), |angle| ≤ `palm_max`.
pub fn palm_pushout(p: &GripParams, field: &DistanceField, wrist: Vec3, palm: &[Vec3]) -> Vec3 {
    let contact = p.contact();
    let mut rot = Quat::IDENTITY;
    for _ in 0..3 {
        let (mut torque, mut lever2, mut count) = (Vec3::ZERO, 0.0, 0);
        for &s in palm {
            let s = wrist + rot * (s - wrist);
            let v = contact - field.sample(s);
            if v <= 0.0 { continue }
            let r = s - wrist;
            torque += r.cross(field.gradient(s) * v);
            lever2 += r.length_squared();
            count += 1;
        }
        if count == 0 || torque.length_squared() < 1e-8 { break }
        // Small-angle step: angle ≈ |push| / |lever| per violating sample.
        let step = torque / (lever2 / count as f32) / count as f32;
        rot = (Quat::from_scaled_axis(step) * rot).normalize();
    }
    let v = rot.to_scaled_axis();
    if v.length() > p.palm_max { v.normalize() * p.palm_max } else { v }
}

/// Closest point on triangle `abc` to `p` (Ericson, Real-Time Collision Detection §5.1.5).
pub fn closest_point_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 { return a }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 { return b }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { return a + ab * (d1 / (d1 - d3)) }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 { return c }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { return a + ac * (d2 / (d2 - d6)) }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Closed axis-aligned box (outward normals) as a GripMesh.
    fn cube(h: f32) -> GripMesh {
        let mut m = GripMesh::default();
        for axis in 0..3 {
            for s in [-1.0f32, 1.0] {
                let n = Vec3::from_array(std::array::from_fn(|k| if k == axis { s } else { 0.0 }));
                let (u, v) = (Vec3::from_array(std::array::from_fn(|k| (k == (axis + 1) % 3) as i32 as f32)),
                              Vec3::from_array(std::array::from_fn(|k| (k == (axis + 2) % 3) as i32 as f32)));
                let c = n * h;
                let q = [c - u * h - v * h, c + u * h - v * h, c + u * h + v * h, c - u * h + v * h];
                for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                    m.triangles.push(t);
                    m.normals.push(n);
                    m.bones.push(axis as u16);
                }
            }
        }
        m
    }

    #[test]
    fn closest_signs_inside_and_outside() {
        let m = cube(2.0);
        let all: Vec<usize> = (0..m.triangles.len()).collect();
        let out = m.closest(Vec3::new(3.0, 0.2, 0.1), &all).unwrap();
        assert!((out.dist - 1.0).abs() < 1e-4 && out.normal.x > 0.9);
        let inside = m.closest(Vec3::new(1.5, 0.0, 0.0), &all).unwrap();
        assert!((inside.dist + 0.5).abs() < 1e-4);
        // Diagonal outside a convex edge: tie between two faces must still read outside.
        let edge = m.closest(Vec3::new(3.0, 3.0, 0.0), &all).unwrap();
        assert!(edge.dist > 1.0);
    }

    #[test]
    fn field_matches_exact_query() {
        let m = cube(2.0);
        let f = DistanceField::build(&m, 0.25, 2.0);
        let all: Vec<usize> = (0..m.triangles.len()).collect();
        for p in [Vec3::new(2.6, 0.3, -0.4), Vec3::new(1.4, 0.1, 0.2), Vec3::new(0.0, -2.9, 1.0), Vec3::new(2.5, 2.5, 0.0)] {
            let exact = m.closest(p, &all).unwrap().dist;
            assert!((f.sample(p) - exact).abs() < 0.15, "{p}: field {} exact {exact}", f.sample(p));
        }
        assert_eq!(f.sample(Vec3::splat(50.0)), 2.0);
        assert!(f.gradient(Vec3::new(2.6, 0.0, 0.0)).x > 0.9);
    }

    #[test]
    fn far_contact_pierces_to_the_far_surface() {
        let m = cube(2.0);
        let f = DistanceField::build(&m, 0.5, 2.5);
        // Ray down the middle: enters at x = -2, so the far surface sits at x = +2.
        let p = far_contact(&f, Vec3::new(-6.0, 0.0, 0.0), Vec3::X, 12.0, 0.8).expect("cube is pierced");
        assert!((p.x - 1.2).abs() < 0.4, "far contact {p} should sit just inside x = 2");
        // A ray that stops before the near face must not invent a contact.
        assert!(far_contact(&f, Vec3::new(-6.0, 0.0, 0.0), Vec3::X, 3.0, 0.8).is_none());
        // Missed entirely.
        assert!(far_contact(&f, Vec3::new(-6.0, 9.0, 0.0), Vec3::X, 12.0, 0.8).is_none());
    }

    #[test]
    fn zone_split() {
        let m = cube(1.0);
        assert_eq!(m.zone(0, false).len(), 4);
        assert_eq!(m.zone(0, true).len(), 8);
    }

    #[test]
    fn palm_pushout_rotates_out_of_surface() {
        // Wrist outside a slab top (z = 0 plane via cube top face at z = 2), palm dipping in.
        let m = cube(2.0);
        let f = DistanceField::build(&m, 0.25, 2.5);
        let p = GripParams::default();
        let wrist = Vec3::new(0.0, 0.0, 4.0);
        let palm = [Vec3::new(1.5, 0.0, 2.2), Vec3::new(1.5, 0.5, 2.2)];
        let r = palm_pushout(&p, &f, wrist, &palm);
        let lifted = wrist + Quat::from_scaled_axis(r) * (palm[0] - wrist);
        assert!(f.sample(lifted) > f.sample(palm[0]), "{r}");
    }
}

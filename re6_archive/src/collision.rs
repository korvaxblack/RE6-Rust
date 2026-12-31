//! Character-vs-stage collision queries over a parsed `.sbc` ([`crate::sbc::Sbc`]).
//!
//! Engine-agnostic (plain `[f32; 3]`, centimetres, Y up) so the controller logic can be unit
//! tested without Bevy. Triangles go into a uniform XZ grid; two queries cover a walking
//! character:
//! - [`CollisionWorld::ground`]: highest floor surface under a point within a height window
//!   (step-up / step-down).
//! - [`CollisionWorld::wall`]: first steep triangle crossed by a horizontal move segment, with its
//!   horizontal normal so the caller can slide along it.
//!
//! ponytail: floor/wall split is purely by normal slope (|n.y| ≥ [`FLOOR_MIN_NY`]). Surface flags
//! (`.sbc` attr records) are kept per triangle but only the cover probe reads them.

use crate::sbc::Sbc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CollisionKind {
    World,
    Prop,
}

/// cos(60°): steeper triangles are walls, flatter ones floors. Winding is not trusted (floors may
/// face either way), so the test is on |n.y|.
pub const FLOOR_MIN_NY: f32 = 0.5;
const CELL: f32 = 200.0;

/// Native player triangle mask (`cPosAdjust::mFilter`, uPlayer init `0x00a75623`).
pub const PLAYER_FILTER: u32 = 0x3dbf_ffff;

/// Native relaxed mask (`FUN_00a453d0` / camera & bullet pass-through): ignores invisible
/// `0x400` ledge barriers, `0x800` jump-edge barriers, `0x400000`, and `0x2000000` so bullets
/// and line-of-sight cross subway platform ledges cleanly.
pub const BULLET_FILTER: u32 = 0x3dbf_f3ff;

/// Native `uEm1000` traversal mask (`cEm1000ActUp1m` `FUN_0065c3f0` / `Up2m` `FUN_0065c8b0`
/// `*(this + 0x2fac) = 0x3da7f3ff`): clears `0x400`/`0x800`/`0x80000`/`0x100000`/`0x400000`/`0x2000000`.
pub const EM1000_TRAV_FILTER: u32 = 0x3da7_f3ff;

/// `FUN_00504d60`: bit 30 inverts the test; the low 30 bits are matched against the attr flags.
/// Unflagged triangles (synthetic worlds, props) always block — no `.sbc` tri has flags 0.
pub fn filter_blocks(mask: u32, flags: u32) -> bool {
    if flags == 0 { return true; }
    let m = mask & 0x3fff_ffff;
    if mask & 0x4000_0000 != 0 { flags & m == 0 } else { flags & m != 0 }
}

fn closest_on_tri(p: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    // Ericson, Real-Time Collision Detection 5.1.5.
    let at = |u: f32, v: f32, w: f32| [a[0] * u + b[0] * v + c[0] * w, a[1] * u + b[1] * v + c[1] * w, a[2] * u + b[2] * v + c[2] * w];
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { let v = d1 / (d1 - d3); return at(1.0 - v, v, 0.0); }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { let w = d2 / (d2 - d6); return at(1.0 - w, 0.0, w); }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return at(0.0, 1.0 - w, w);
    }
    let den = 1.0 / (va + vb + vc);
    let (v, w) = (vb * den, vc * den);
    at(1.0 - v - w, v, w)
}

/// Result of [`CollisionWorld::slide_sphere`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphereMove {
    pub center: [f32; 3],
    /// Touched a floor-class contact (n.y ≥ [`FLOOR_MIN_NY`]).
    pub ground: bool,
    /// Touched a ceiling-class contact (n.y ≤ −[`FLOOR_MIN_NY`]).
    pub ceiling: bool,
    /// Touched a wall/steep contact.
    pub wall: bool,
}

pub struct CollisionWorld {
    tris: Vec<[[f32; 3]; 3]>,
    /// Unit geometric normal per triangle (recomputed from corners).
    normals: Vec<[f32; 3]>,
    /// `.sbc` surface flags per triangle (0 for `from_tris`).
    surface: Vec<u32>,
    /// Second `.sbc` attribute word per triangle (native wall-probe `+0x45c8`); 0 unless
    /// [`Self::with_flags2`] supplied it.
    surface2: Vec<u32>,
    /// Input entry index per kept triangle (degenerate inputs are skipped).
    src: Vec<u32>,
    /// Separates static stage geometry from scenery-prop walls for overlap recovery.
    kind: Vec<CollisionKind>,
    min: [f32; 2],
    nx: usize,
    nz: usize,
    cells: Vec<Vec<u32>>,
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl CollisionWorld {
    pub fn from_sbc(s: &Sbc) -> Self {
        Self::from_flagged(s.tris.iter().map(|t| (s.corners(t), s.surface_flags(t))).collect())
    }

    pub fn from_tris(tris: Vec<[[f32; 3]; 3]>) -> Self {
        Self::from_flagged(tris.into_iter().map(|t| (t, 0)).collect())
    }

    pub fn from_flagged(tris: Vec<([[f32; 3]; 3], u32)>) -> Self {
        Self::from_entries(tris.into_iter().map(|(t, flags)| (t, flags, CollisionKind::World)))
    }

    pub fn from_tagged(entries: Vec<([[f32; 3]; 3], u32, CollisionKind)>) -> Self {
        Self::from_entries(entries)
    }

    fn from_entries(entries: impl IntoIterator<Item = ([[f32; 3]; 3], u32, CollisionKind)>) -> Self {
        let entries = entries.into_iter();
        let capacity = entries.size_hint().0;
        let mut tris = Vec::with_capacity(capacity);
        let mut surface = Vec::with_capacity(capacity);
        let mut kind = Vec::with_capacity(capacity);
        let mut normals = Vec::with_capacity(capacity);
        let mut src = Vec::with_capacity(capacity);
        for (j, (tri, flags, collision_kind)) in entries.enumerate() {
            let c = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
            let len = dot(c, c).sqrt();
            if len <= 1e-8 { continue; }
            tris.push(tri);
            surface.push(flags);
            src.push(j as u32);
            kind.push(collision_kind);
            normals.push([c[0] / len, c[1] / len, c[2] / len]);
        }
        let (mut mn, mut mx) = ([f32::MAX; 2], [f32::MIN; 2]);
        for v in tris.iter().flatten() {
            mn = [mn[0].min(v[0]), mn[1].min(v[2])];
            mx = [mx[0].max(v[0]), mx[1].max(v[2])];
        }
        if tris.is_empty() { (mn, mx) = ([0.0; 2], [0.0; 2]); }
        let nx = ((mx[0] - mn[0]) / CELL) as usize + 1;
        let nz = ((mx[1] - mn[1]) / CELL) as usize + 1;
        let mut w = CollisionWorld { surface2: vec![0; tris.len()], tris, normals, surface, src, kind, min: mn, nx, nz, cells: vec![Vec::new(); nx * nz] };
        for (i, t) in w.tris.iter().enumerate() {
            let lo = [t[0][0].min(t[1][0]).min(t[2][0]), t[0][2].min(t[1][2]).min(t[2][2])];
            let hi = [t[0][0].max(t[1][0]).max(t[2][0]), t[0][2].max(t[1][2]).max(t[2][2])];
            let (x0, z0, x1, z1) = w.range(lo, hi);
            for z in z0..=z1 { for x in x0..=x1 { w.cells[z * w.nx + x].push(i as u32); } }
        }
        w
    }

    pub fn triangle_count(&self) -> usize { self.tris.len() }

    /// Attach second attribute words, indexed like the constructor's input entries.
    pub fn with_flags2(mut self, flags2: &[u32]) -> Self {
        for (w, &j) in self.surface2.iter_mut().zip(&self.src) { *w = flags2.get(j as usize).copied().unwrap_or(0); }
        self
    }

    fn range(&self, lo: [f32; 2], hi: [f32; 2]) -> (usize, usize, usize, usize) {
        let c = |v: f32, o: f32, n: usize| (((v - o) / CELL).max(0.0) as usize).min(n - 1);
        (c(lo[0], self.min[0], self.nx), c(lo[1], self.min[1], self.nz), c(hi[0], self.min[0], self.nx), c(hi[1], self.min[1], self.nz))
    }

    fn candidates(&self, lo: [f32; 2], hi: [f32; 2]) -> impl Iterator<Item = usize> + '_ {
        let (x0, z0, x1, z1) = self.range(lo, hi);
        let mut seen = std::collections::HashSet::new();
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| z * self.nx + x))
            .flat_map(|c| self.cells[c].iter().map(|&i| i as usize))
            .filter(move |i| seen.insert(*i))
    }

    /// Highest floor surface y at (x, z) with `y_min <= y <= y_max`, if any.
    /// Highest floor at `(x, z)` within `[y_min, y_max]`, together with its upward unit normal.
    pub fn ground_with_normal(&self, x: f32, z: f32, y_min: f32, y_max: f32) -> Option<(f32, [f32; 3])> {
        let mut best: Option<(f32, [f32; 3])> = None;
        for i in self.candidates([x, z], [x, z]) {
            let n = self.normals[i];
            if n[1].abs() < FLOOR_MIN_NY { continue; }
            let [a, b, c] = self.tris[i];
            let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
            let l1 = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
            let l2 = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
            let l3 = 1.0 - l1 - l2;
            const E: f32 = -1e-4;
            if l1 < E || l2 < E || l3 < E { continue; }
            let y = l1 * a[1] + l2 * b[1] + l3 * c[1];
            if y >= y_min && y <= y_max && best.is_none_or(|(by, _)| y > by) {
                let up_n = if n[1] < 0.0 { [-n[0], -n[1], -n[2]] } else { n };
                best = Some((y, up_n));
            }
        }
        best
    }

    /// Averaged upward floor normal across a lying body's footprint (center, ±`half_len` along
    /// `fwd_xz`, and ±20 cm laterally) so stair steps and ramp seams yield a smooth incline normal.
    pub fn ground_normal_footprint(
        &self,
        x: f32,
        z: f32,
        y_min: f32,
        y_max: f32,
        fwd_xz: [f32; 2],
        half_len: f32,
    ) -> [f32; 3] {
        let fl = (fwd_xz[0] * fwd_xz[0] + fwd_xz[1] * fwd_xz[1]).sqrt();
        let (fx, fz) = if fl > 1e-4 { (fwd_xz[0] / fl, fwd_xz[1] / fl) } else { (0.0, 1.0) };
        let (rx, rz) = (-fz, fx);
        let samples = [
            (0.0, 0.0),
            (fx * half_len, fz * half_len),
            (-fx * half_len, -fz * half_len),
            (rx * 20.0, rz * 20.0),
            (-rx * 20.0, -rz * 20.0),
        ];
        let mut sum = [0.0f32; 3];
        let mut count = 0u32;
        for (ox, oz) in samples {
            if let Some((_, n)) = self.ground_with_normal(x + ox, z + oz, y_min, y_max) {
                sum[0] += n[0];
                sum[1] += n[1];
                sum[2] += n[2];
                count += 1;
            }
        }
        if count == 0 {
            return [0.0, 1.0, 0.0];
        }
        let len = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
        if len > 1e-5 { [sum[0] / len, sum[1] / len, sum[2] / len] } else { [0.0, 1.0, 0.0] }
    }

    pub fn ground(&self, x: f32, z: f32, y_min: f32, y_max: f32) -> Option<f32> {
        self.ground_with_normal(x, z, y_min, y_max).map(|(y, _)| y)
    }

    /// Ground under a circular character footprint. The point query alone lets the player fall
    /// through narrow collision gaps (e.g. track seams) even while the capsule still overlaps a
    /// walkable surface.
    pub fn ground_within(
        &self,
        x: f32,
        z: f32,
        y_min: f32,
        y_max: f32,
        radius: f32,
    ) -> Option<f32> {
        let r = radius.max(0.0);
        let d = r * std::f32::consts::FRAC_1_SQRT_2;
        let offsets = [
            (0.0, 0.0),
            (r, 0.0),
            (-r, 0.0),
            (0.0, r),
            (0.0, -r),
            (d, d),
            (d, -d),
            (-d, d),
            (-d, -d),
        ];
        offsets
            .into_iter()
            .filter_map(|(dx, dz)| {
                let y = self.ground(x + dx, z + dz, y_min, y_max)?;
                // A footprint sample behind a wall (stair stringer, railing) is not under the
                // body: without this the player rides stairs from outside their side walls.
                let h = y + 10.0;
                let blocked = (dx, dz) != (0.0, 0.0)
                    && self.wall([x, h, z], [x + dx, h, z + dz]).is_some();
                (!blocked).then_some(y)
            })
            .max_by(f32::total_cmp)
    }

    /// Native-style body move (`cPosAdjust` / `FUN_01259dc0`, see COLLISION_FORMAT.md): sweep a
    /// sphere centre `from → to` and push it out of every blocking triangle it overlaps.
    /// Floor contacts push straight up (no sliding down slopes), walls/steep push horizontally
    /// (no creeping up them), ceilings push along the contact normal.
    /// ponytail: substepped discrete depenetration, not a continuous TOI solver; substep r/4 keeps
    /// thin double-sided walls from tunnelling.
    pub fn slide_sphere(&self, from: [f32; 3], to: [f32; 3], r: f32, mask: u32) -> SphereMove {
        let d = sub(to, from);
        let steps = (dot(d, d).sqrt() / (r * 0.25)).ceil().max(1.0) as usize;
        let step = [d[0] / steps as f32, d[1] / steps as f32, d[2] / steps as f32];
        let mut out = SphereMove { center: from, ground: false, ceiling: false, wall: false };
        let c = &mut out.center;
        for _ in 0..steps {
            *c = [c[0] + step[0], c[1] + step[1], c[2] + step[2]];
            for _ in 0..4 {
                let mut pushed = false;
                let near: Vec<usize> = self.candidates([c[0] - r, c[2] - r], [c[0] + r, c[2] + r]).collect();
                for i in near {
                    if self.kind[i] == CollisionKind::World && !filter_blocks(mask, self.surface[i]) { continue; }
                    let p = closest_on_tri(*c, self.tris[i]);
                    let v = sub(*c, p);
                    let dist = dot(v, v).sqrt();
                    if dist >= r - 1e-3 { continue; }
                    let n = if dist > 1e-4 {
                        [v[0] / dist, v[1] / dist, v[2] / dist]
                    } else {
                        let n = self.normals[i];
                        let s = if dot(n, step) > 0.0 { -1.0 } else { 1.0 };
                        [n[0] * s, n[1] * s, n[2] * s]
                    };
                    let depth = r - dist;
                    if n[1] >= FLOOR_MIN_NY {
                        out.ground = true;
                        c[1] += depth / n[1];
                    } else if n[1] <= -FLOOR_MIN_NY {
                        out.ceiling = true;
                        *c = [c[0] + n[0] * depth, c[1] + n[1] * depth, c[2] + n[2] * depth];
                    } else {
                        out.wall = true;
                        let h = (n[0] * n[0] + n[2] * n[2]).sqrt().max(1e-3);
                        let k = depth / h / h;
                        c[0] += n[0] * k;
                        c[2] += n[2] * k;
                    }
                    pushed = true;
                }
                if !pushed { break; }
            }
        }
        out
    }

    /// First wall (|n.y| < [`FLOOR_MIN_NY`]) crossed by segment `from → to`. Returns
    /// `(t in 0..1, horizontal unit normal facing back toward `from`)`.
    pub fn wall(&self, from: [f32; 3], to: [f32; 3]) -> Option<(f32, [f32; 3])> {
        self.cast(from, to, true, None).map(|(t, n, _)| (t, n))
    }

    pub fn wall_kind(
        &self,
        from: [f32; 3],
        to: [f32; 3],
        kind: CollisionKind,
    ) -> Option<(f32, [f32; 3])> {
        self.cast(from, to, true, Some((kind, true))).map(|(t, n, _)| (t, n))
    }

    pub fn wall_without_kind(
        &self,
        from: [f32; 3],
        to: [f32; 3],
        kind: CollisionKind,
    ) -> Option<(f32, [f32; 3])> {
        self.cast(from, to, true, Some((kind, false))).map(|(t, n, _)| (t, n))
    }

    /// [`Self::wall`] plus the hit wall's surface flags.
    pub fn wall_flags(&self, from: [f32; 3], to: [f32; 3]) -> Option<(f32, [f32; 3], u32)> {
        self.cast(from, to, true, None)
    }

    /// First wall crossed by `from → to` whose surface flags block `mask` ([`filter_blocks`]).
    pub fn wall_masked(&self, from: [f32; 3], to: [f32; 3], mask: u32) -> Option<(f32, [f32; 3])> {
        self.cast_i(from, to, true, None, Some(mask)).map(|(t, n, _)| (t, n))
    }

    /// Like [`Self::wall`] but any triangle, also returning the hit triangle's surface flags.
    pub fn ray_flags(&self, from: [f32; 3], to: [f32; 3]) -> Option<(f32, [f32; 3], u32)> {
        self.cast(from, to, false, None)
    }

    /// Like [`Self::ray_flags`], ignoring triangles that pass `mask` ([`filter_blocks`]).
    /// Use with [`BULLET_FILTER`] so gunfire & LOS pass through invisible `0x400` ledge barriers.
    pub fn ray_flags_masked(&self, from: [f32; 3], to: [f32; 3], mask: u32) -> Option<(f32, [f32; 3], u32)> {
        self.cast_i(from, to, false, None, Some(mask)).map(|(t, n, i)| (t, n, self.surface[i]))
    }

    /// First hit of segment `from→to` against ANY triangle (floors and ceilings included) —
    /// camera line-of-sight. Returns the parametric `t` in `[0,1]`.
    pub fn ray(&self, from: [f32; 3], to: [f32; 3]) -> Option<f32> {
        self.cast(from, to, false, None).map(|(t, _, _)| t)
    }

    /// First wall crossed by `from → to` whose flags block `mask` ([`filter_blocks`]), with both
    /// attribute words: `(t, horizontal normal facing from, word0, word1)`.
    pub fn wall_attr(&self, from: [f32; 3], to: [f32; 3], mask: u32) -> Option<(f32, [f32; 3], u32, u32)> {
        self.cast_i(from, to, true, None, Some(mask)).map(|(t, n, i)| (t, n, self.surface[i], self.surface2[i]))
    }

    fn cast(
        &self,
        from: [f32; 3],
        to: [f32; 3],
        walls_only: bool,
        kind_filter: Option<(CollisionKind, bool)>,
    ) -> Option<(f32, [f32; 3], u32)> {
        self.cast_i(from, to, walls_only, kind_filter, None).map(|(t, n, i)| (t, n, self.surface[i]))
    }

    fn cast_i(
        &self,
        from: [f32; 3],
        to: [f32; 3],
        walls_only: bool,
        kind_filter: Option<(CollisionKind, bool)>,
        mask: Option<u32>,
    ) -> Option<(f32, [f32; 3], usize)> {
        let dir = sub(to, from);
        let lo = [from[0].min(to[0]), from[2].min(to[2])];
        let hi = [from[0].max(to[0]), from[2].max(to[2])];
        let mut best: Option<(f32, [f32; 3], usize)> = None;
        for i in self.candidates(lo, hi) {
            if mask.is_some_and(|m| !filter_blocks(m, self.surface[i])) { continue; }
            if kind_filter.is_some_and(|(kind, include)| (self.kind[i] == kind) != include) { continue; }
            let n = self.normals[i];
            if walls_only && n[1].abs() >= FLOOR_MIN_NY { continue; }
            let [a, b, c] = self.tris[i];
            // Möller–Trumbore, double-sided.
            let (e1, e2) = (sub(b, a), sub(c, a));
            let p = cross(dir, e2);
            let det = dot(e1, p);
            if det.abs() < 1e-8 { continue; }
            let s = sub(from, a);
            let u = dot(s, p) / det;
            if !(0.0..=1.0).contains(&u) { continue; }
            let q = cross(s, e1);
            let v = dot(dir, q) / det;
            if v < 0.0 || u + v > 1.0 { continue; }
            let t = dot(e2, q) / det;
            if !(0.0..=1.0).contains(&t) || best.is_some_and(|(bt, _, _)| t >= bt) { continue; }
            let mut h = [n[0], 0.0, n[2]];
            let l = dot(h, h).sqrt().max(1e-6);
            h = [h[0] / l, 0.0, h[2] / l];
            if dot(h, dir) > 0.0 { h = [-h[0], 0.0, -h[2]]; }
            best = Some((t, h, i));
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 10 m floor quad at y=0 plus a wall at x=100 facing -x.
    fn room() -> CollisionWorld {
        CollisionWorld::from_tris(vec![
            [[-500.0, 0.0, -500.0], [500.0, 0.0, -500.0], [500.0, 0.0, 500.0]],
            [[-500.0, 0.0, -500.0], [500.0, 0.0, 500.0], [-500.0, 0.0, 500.0]],
            [[100.0, 0.0, -500.0], [100.0, 300.0, -500.0], [100.0, 0.0, 500.0]],
            [[100.0, 300.0, -500.0], [100.0, 300.0, 500.0], [100.0, 0.0, 500.0]],
        ])
    }

    #[test]
    fn footprint_ground_bridges_a_narrow_floor_gap() {
        let w = CollisionWorld::from_tris(vec![
            [[-100.0, -100.0, -100.0], [100.0, -100.0, -100.0], [100.0, -100.0, 100.0]],
            [[-100.0, -100.0, -100.0], [100.0, -100.0, 100.0], [-100.0, -100.0, 100.0]],
            [[-100.0, 0.0, -100.0], [-10.0, 0.0, -100.0], [-10.0, 0.0, 100.0]],
            [[-100.0, 0.0, -100.0], [-10.0, 0.0, 100.0], [-100.0, 0.0, 100.0]],
            [[10.0, 0.0, -100.0], [100.0, 0.0, -100.0], [100.0, 0.0, 100.0]],
            [[10.0, 0.0, -100.0], [100.0, 0.0, 100.0], [10.0, 0.0, 100.0]],
        ]);
        assert_eq!(w.ground(0.0, 0.0, -150.0, 10.0), Some(-100.0));
        assert_eq!(w.ground_within(0.0, 0.0, -150.0, 10.0, 20.0), Some(0.0));
        assert_eq!(w.ground_within(0.0, 0.0, -150.0, 10.0, 5.0), Some(-100.0));
    }

    #[test]
    fn ground_and_wall() {
        let w = room();
        assert_eq!(w.ground(0.0, 0.0, -50.0, 50.0), Some(0.0));
        assert_eq!(w.ground(0.0, 0.0, 10.0, 50.0), None);
        assert_eq!(w.ground(900.0, 0.0, -50.0, 50.0), None);
        let (t, n) = w.wall([0.0, 50.0, 0.0], [200.0, 50.0, 0.0]).unwrap();
        assert!((t - 0.5).abs() < 1e-4 && n == [-1.0, 0.0, 0.0]);
        assert!(w.wall([0.0, 50.0, 0.0], [90.0, 50.0, 0.0]).is_none());
    }

    #[test]
    fn sphere_slides_rests_and_filters() {
        let w = room();
        // Rests on the floor, stopped 50 cm short of the x=100 wall, slides along it in z.
        let m = w.slide_sphere([0.0, 50.0, 0.0], [200.0, 40.0, 100.0], 50.0, PLAYER_FILTER);
        assert!(m.ground && m.wall);
        assert!((m.center[0] - 50.0).abs() < 0.5 && (m.center[1] - 50.0).abs() < 0.5 && (m.center[2] - 100.0).abs() < 0.5, "{m:?}");
        // 0x400000 tris never block the default player mask; 0x400 blocks unless masked out.
        assert!(!filter_blocks(PLAYER_FILTER, 0x40_0000));
        assert!(filter_blocks(PLAYER_FILTER, 0x400) && !filter_blocks(0x3dbf_f3ff, 0x400));
        assert!(!filter_blocks(0x4000_1000, 0x1000) && filter_blocks(0x4000_1000, 0x20000));
        // A 20 cm ledge is ridden over; a 45 cm one is a wall.
        let step = |h: f32| {
            let mut t = room().tris;
            t.truncate(2);
            t.push([[60.0, h, -500.0], [400.0, h, -500.0], [400.0, h, 500.0]]);
            t.push([[60.0, h, -500.0], [400.0, h, 500.0], [60.0, h, 500.0]]);
            t.push([[60.0, 0.0, -500.0], [60.0, h, -500.0], [60.0, 0.0, 500.0]]);
            t.push([[60.0, h, -500.0], [60.0, h, 500.0], [60.0, 0.0, 500.0]]);
            let w = CollisionWorld::from_tris(t);
            let mut c = [0.0, 50.0, 0.0];
            for _ in 0..60 { c = w.slide_sphere(c, [c[0] + 5.0, c[1] - 10.0, c[2]], 50.0, PLAYER_FILTER).center; }
            c
        };
        assert!(step(20.0)[0] > 250.0 && (step(20.0)[1] - 70.0).abs() < 0.5);
        assert!(step(45.0)[0] < 15.0);
    }
}

//! MT Framework `NAV\0` (v33) navigation mesh parser and A* polygon pathfinder.
//!
//! Layout verified against `s1200Soft/soft/stage/s1200/s1200.nav` (2015 vertices, 3274 triangles,
//! 9114 adjacency links):
//! - `0x00`: `"NAV\0"` (4B), `version: u32` (33), `unk: u32`, `data_size: u32`, `name_len: u32`
//! - `0x14`: null-terminated ASCII name (`name_len + 1` bytes)
//! - `vertex_count: u32`, `poly_count: u32`, `unk: u32`, `flag: u8`
//! - `vertex_count` vertices, 15 bytes each (`[f32; 3]` position in cm + 3 trailing bytes)
//! - `poly_count` polygons:
//!   - 30-byte header (`id: u32`, `flags: u32`, normal/plane/meta)
//!   - `nv: u32`, `nv` vertex indices (`u32`)
//!   - `nl: u32`, `nl` 24-byte edge links (`neighbor: u32`, `flags: u32`, `edge_idx: u32`, `cost: f32`, `pad: u64`)

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// One navigable polygon (triangle) in a [`NavMesh`].
#[derive(Clone, Debug)]
pub struct NavPoly {
    pub id: u32,
    pub flags: u32,
    pub verts: [u32; 3],
    pub center: [f32; 3],
    pub links: Vec<NavLink>,
}

/// Directed adjacency edge from one [`NavPoly`] to a neighbor.
#[derive(Clone, Debug)]
pub struct NavLink {
    pub neighbor: u32,
    pub flags: u32,
    pub edge_idx: u32,
    pub cost: f32,
}

/// Parsed stage navigation mesh with polygon-graph A* pathfinding.
#[derive(Clone, Debug)]
pub struct NavMesh {
    pub name: String,
    pub vertices: Vec<[f32; 3]>,
    pub polys: Vec<NavPoly>,
}

#[derive(Clone, Copy, Debug)]
struct AStarNode {
    poly: usize,
    f: f32,
}

impl PartialEq for AStarNode {
    fn eq(&self, other: &Self) -> bool {
        self.poly == other.poly && self.f.to_bits() == other.f.to_bits()
    }
}
impl Eq for AStarNode {}
impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.partial_cmp(&self.f).unwrap_or(Ordering::Equal)
    }
}

fn r_u32(d: &[u8], off: &mut usize) -> Result<u32, String> {
    if *off + 4 > d.len() {
        return Err(format!("nav: unexpected EOF at 0x{:x}", *off));
    }
    let v = u32::from_le_bytes(d[*off..*off + 4].try_into().unwrap());
    *off += 4;
    Ok(v)
}

fn r_f32(d: &[u8], off: &mut usize) -> Result<f32, String> {
    Ok(f32::from_bits(r_u32(d, off)?))
}

impl NavMesh {
    /// Parse a binary `.nav` file (`NAV\0` magic, v33).
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        if data.len() < 32 || &data[0..4] != b"NAV\0" {
            return Err("nav: bad magic (expected NAV\\0)".into());
        }
        let mut off = 4usize;
        let _version = r_u32(data, &mut off)?;
        let _unk0 = r_u32(data, &mut off)?;
        let _size_hint = r_u32(data, &mut off)?;
        let name_len = r_u32(data, &mut off)? as usize;
        if off + name_len + 1 > data.len() {
            return Err("nav: truncated name".into());
        }
        let name = String::from_utf8_lossy(&data[off..off + name_len]).into_owned();
        off += name_len + 1;

        let vert_count = r_u32(data, &mut off)? as usize;
        let poly_count = r_u32(data, &mut off)? as usize;
        let _unk1 = r_u32(data, &mut off)?;
        if off >= data.len() {
            return Err("nav: truncated header flag".into());
        }
        off += 1; // leading flag byte (0x01)

        if off + vert_count * 15 > data.len() {
            return Err("nav: truncated vertex array".into());
        }
        let mut vertices = Vec::with_capacity(vert_count);
        for _ in 0..vert_count {
            let x = r_f32(data, &mut off)?;
            let y = r_f32(data, &mut off)?;
            let z = r_f32(data, &mut off)?;
            off += 3; // 3 trailing bytes per vertex
            vertices.push([x, y, z]);
        }

        let mut polys = Vec::with_capacity(poly_count);
        for _ in 0..poly_count {
            if off + 30 > data.len() {
                return Err(format!("nav: truncated poly header at 0x{off:x}"));
            }
            let id = r_u32(data, &mut off)?;
            let flags = r_u32(data, &mut off)?;
            off += 22; // plane/normal/meta fields
            let nv = r_u32(data, &mut off)? as usize;
            if nv < 3 || off + nv * 4 > data.len() {
                return Err(format!("nav: invalid poly vertex count {nv} at poly {id}"));
            }
            let mut vidx = [0u32; 3];
            for k in 0..nv {
                let idx = r_u32(data, &mut off)?;
                if k < 3 {
                    vidx[k] = idx;
                }
            }
            let nl = r_u32(data, &mut off)? as usize;
            if off + nl * 24 > data.len() {
                return Err(format!("nav: truncated links at poly {id}"));
            }
            let mut links = Vec::with_capacity(nl);
            for _ in 0..nl {
                let neighbor = r_u32(data, &mut off)?;
                let lflags = r_u32(data, &mut off)?;
                let edge_idx = r_u32(data, &mut off)?;
                let cost = r_f32(data, &mut off)?;
                off += 8; // 8 bytes padding
                links.push(NavLink { neighbor, flags: lflags, edge_idx, cost });
            }
            let center = poly_center(&vertices, vidx);
            polys.push(NavPoly { id, flags, verts: vidx, center, links });
        }

        Ok(Self { name, vertices, polys })
    }

    /// Find the polygon containing `pos` in XZ (within vertical tolerance `max_dy`), or fall back
    /// to the nearest polygon centroid in 3D (weighting Y 2.5x so upper/lower floors stay distinct).
    pub fn nearest_poly(&self, pos: [f32; 3]) -> Option<usize> {
        let mut best_inside: Option<(usize, f32)> = None;
        let mut best_any: Option<(usize, f32)> = None;
        for (i, p) in self.polys.iter().enumerate() {
            let dy = (p.center[1] - pos[1]).abs();
            let dx = p.center[0] - pos[0];
            let dz = p.center[2] - pos[2];
            let d2 = dx * dx + dz * dz + (dy * 2.5) * (dy * 2.5);
            if best_any.is_none_or(|(_, b)| d2 < b) {
                best_any = Some((i, d2));
            }
            if dy <= 160.0 && point_in_tri_xz(pos, &self.vertices, p.verts) {
                if best_inside.is_none_or(|(_, b)| dy < b) {
                    best_inside = Some((i, dy));
                }
            }
        }
        best_inside.or(best_any).map(|(i, _)| i)
    }

    /// Compute a 3D waypoint path from `start` to `goal` via A* over polygon adjacency, returning
    /// portal midpoints along the corridor ending at `goal`. Returns an empty `Vec` if no path exists.
    pub fn find_path(&self, start: [f32; 3], goal: [f32; 3]) -> Vec<[f32; 3]> {
        self.find_path_checked(start, goal).0
    }

    /// Compute a 3D waypoint path from `start` to `goal` and also report whether the goal polygon
    /// was actually reached (`true`) vs. a partial/disconnected best-effort path (`false`).
    pub fn find_path_checked(&self, start: [f32; 3], goal: [f32; 3]) -> (Vec<[f32; 3]>, bool) {
        let (Some(start_p), Some(goal_p)) = (self.nearest_poly(start), self.nearest_poly(goal)) else {
            return (Vec::new(), false);
        };
        if start_p == goal_p {
            return (vec![goal], true);
        }
        let n = self.polys.len();
        let mut g_score = vec![f32::INFINITY; n];
        let mut came_from = vec![u32::MAX; n];
        let mut open = BinaryHeap::new();
        g_score[start_p] = 0.0;
        open.push(AStarNode { poly: start_p, f: dist3(self.polys[start_p].center, goal) });

        let mut found = false;
        let mut best_partial = start_p;
        let mut best_h = dist3(self.polys[start_p].center, goal);
        let mut expanded = 0usize;
        // Allow exploring the full stage navmesh (s1200.nav has 3274 polys) so multi-floor
        // staircase routes never truncate into a partial path to a railing above the player.
        let max_expand = n.max(4096);

        while let Some(cur) = open.pop() {
            if cur.poly == goal_p {
                found = true;
                break;
            }
            expanded += 1;
            if expanded > max_expand {
                break;
            }
            let cur_g = g_score[cur.poly];
            let cur_c = self.polys[cur.poly].center;
            for link in &self.polys[cur.poly].links {
                let nb = link.neighbor as usize;
                if nb >= n {
                    continue;
                }
                let nb_c = self.polys[nb].center;
                let mut step = dist3(cur_c, nb_c).max(1.0);
                // `s1200.nav` encodes balcony/overpass drop-offs as near-vertical triangles
                // (`|dy| > 100 cm` over small XZ). Penalize climbing *up* vertical walls so A*
                // routes upward via real stairs/ramps, while allowing J'avo to leap *down* ledges.
                let dy = nb_c[1] - cur_c[1];
                let d_xz = ((nb_c[0] - cur_c[0]).powi(2) + (nb_c[2] - cur_c[2]).powi(2)).sqrt();
                if dy > 100.0 && dy > d_xz * 1.1 {
                    step *= 8.0;
                } else if dy < -100.0 && -dy > d_xz * 1.1 {
                    step += 120.0;
                }
                let ng = cur_g + step;
                if ng < g_score[nb] {
                    g_score[nb] = ng;
                    came_from[nb] = cur.poly as u32;
                    let h = dist3(self.polys[nb].center, goal);
                    if h < best_h {
                        best_h = h;
                        best_partial = nb;
                    }
                    open.push(AStarNode { poly: nb, f: ng + h });
                }
            }
        }

        let end_p = if found { goal_p } else { best_partial };
        if end_p == start_p {
            return (Vec::new(), false);
        }
        // Reconstruct polygon chain start_p -> ... -> end_p.
        let mut chain = Vec::new();
        let mut p = end_p;
        while p != start_p && p < n {
            chain.push(p);
            let prev = came_from[p] as usize;
            if prev == u32::MAX as usize || chain.len() > n {
                return (Vec::new(), false);
            }
            p = prev;
        }
        chain.push(start_p);
        chain.reverse();

        // Convert polygon chain to shared-edge portal midpoints (much smoother than centroids).
        let mut waypoints = Vec::with_capacity(chain.len());
        for w in chain.windows(2) {
            let (a, b) = (&self.polys[w[0]], &self.polys[w[1]]);
            let pt = shared_edge_midpoint(&self.vertices, a.verts, b.verts).unwrap_or(b.center);
            if waypoints.last().is_none_or(|prev: &[f32; 3]| dist3(*prev, pt) > 35.0) {
                waypoints.push(pt);
            }
        }
        if found {
            waypoints.push(goal);
        } else if let Some(last) = chain.last() {
            waypoints.push(self.polys[*last].center);
        }
        (waypoints, found)
    }

    /// Return the total 3D navmesh path distance (cm) from `start` to `goal` if a complete
    /// navigable route exists, or `None` if disconnected.
    pub fn path_distance(&self, start: [f32; 3], goal: [f32; 3]) -> Option<f32> {
        let (path, reached) = self.find_path_checked(start, goal);
        if !reached || path.is_empty() {
            return None;
        }
        let mut total = 0.0f32;
        let mut prev = start;
        for pt in path {
            total += dist3(prev, pt);
            prev = pt;
        }
        Some(total)
    }
}

fn poly_center(verts: &[[f32; 3]], idx: [u32; 3]) -> [f32; 3] {
    let mut sum = [0.0f32; 3];
    let mut cnt = 0.0f32;
    for &i in &idx {
        if let Some(v) = verts.get(i as usize) {
            sum[0] += v[0];
            sum[1] += v[1];
            sum[2] += v[2];
            cnt += 1.0;
        }
    }
    if cnt > 0.0 { [sum[0] / cnt, sum[1] / cnt, sum[2] / cnt] } else { [0.0; 3] }
}

fn dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn point_in_tri_xz(p: [f32; 3], verts: &[[f32; 3]], idx: [u32; 3]) -> bool {
    let (Some(a), Some(b), Some(c)) = (
        verts.get(idx[0] as usize),
        verts.get(idx[1] as usize),
        verts.get(idx[2] as usize),
    ) else {
        return false;
    };
    let sign = |p1: [f32; 3], p2: [f32; 3], p3: [f32; 3]| {
        (p1[0] - p3[0]) * (p2[2] - p3[2]) - (p2[0] - p3[0]) * (p1[2] - p3[2])
    };
    let d1 = sign(p, *a, *b);
    let d2 = sign(p, *b, *c);
    let d3 = sign(p, *c, *a);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

fn shared_edge_midpoint(verts: &[[f32; 3]], a: [u32; 3], b: [u32; 3]) -> Option<[f32; 3]> {
    let mut shared = [0usize; 2];
    let mut n = 0usize;
    for &va in &a {
        if b.contains(&va) && n < 2 {
            shared[n] = va as usize;
            n += 1;
        }
    }
    if n == 2 {
        let (p0, p1) = (*verts.get(shared[0])?, *verts.get(shared[1])?);
        Some([(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5, (p0[2] + p1[2]) * 0.5])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn parses_s1200_nav_and_finds_station_path() {
        let p = Path::new("../extracted_assets/s1200Soft/soft/stage/s1200/s1200.nav");
        if !p.exists() {
            return;
        }
        let data = std::fs::read(p).expect("read s1200.nav");
        let nav = NavMesh::parse(&data).expect("parse s1200.nav");
        assert_eq!(nav.vertices.len(), 2015);
        assert_eq!(nav.polys.len(), 3274);
        // Leon start [2222, 100, 895] -> distant platform point
        let start = [2222.0, 100.0, 895.0];
        let goal = [1200.0, 100.0, 600.0];
        let (path, reached) = nav.find_path_checked(start, goal);
        assert!(reached && !path.is_empty(), "expected complete nav path across s1200");
        assert_eq!(path.last().copied(), Some(goal));

        // Multi-floor test: upper street em00 spawn [36.7, 1100.0, 3389.7] -> Helena [-828, 400, 3515]
        let upper = [36.7, 1100.0, 3389.7];
        let helena = [-828.0, 400.0, 3515.0];
        let dist = nav.path_distance(upper, helena);
        assert!(dist.is_some(), "expected multi-floor nav path from upper street to Helena");
    }
}

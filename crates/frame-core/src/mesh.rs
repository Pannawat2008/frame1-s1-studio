use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub indices: Vec<u32>,
}

impl Default for Mesh {
    fn default() -> Self {
        Self::new()
    }
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn push_tri(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], n: [f64; 3]) {
        let base = (self.positions.len() / 3) as u32;
        for p in [a, b, c] {
            self.positions.push(p[0] as f32);
            self.positions.push(p[1] as f32);
            self.positions.push(p[2] as f32);
            self.normals.push(n[0] as f32);
            self.normals.push(n[1] as f32);
            self.normals.push(n[2] as f32);
        }
        self.indices.push(base);
        self.indices.push(base + 1);
        self.indices.push(base + 2);
    }

    pub fn translate(&self, dx: f64, dy: f64, dz: f64) -> Self {
        let mut out = self.clone();
        for chunk in out.positions.chunks_exact_mut(3) {
            chunk[0] += dx as f32;
            chunk[1] += dy as f32;
            chunk[2] += dz as f32;
        }
        out
    }

    /// Rotates mesh by Euler XYZ angles (radians) in order Rx -> Ry -> Rz.
    pub fn rotate_xyz(&self, rx: f64, ry: f64, rz: f64) -> Self {
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        let (sz, cz) = rz.sin_cos();

        let rot = |v: [f64; 3]| -> [f64; 3] {
            // Rx
            let y1 = v[1] * cx - v[2] * sx;
            let z1 = v[1] * sx + v[2] * cx;
            let x1 = v[0];
            // Ry
            let x2 = x1 * cy + z1 * sy;
            let z2 = -x1 * sy + z1 * cy;
            let y2 = y1;
            // Rz
            let x3 = x2 * cz - y2 * sz;
            let y3 = x2 * sz + y2 * cz;
            [x3, y3, z2]
        };

        let mut out = self.clone();
        for chunk in out.positions.chunks_exact_mut(3) {
            let r = rot([chunk[0] as f64, chunk[1] as f64, chunk[2] as f64]);
            chunk[0] = r[0] as f32;
            chunk[1] = r[1] as f32;
            chunk[2] = r[2] as f32;
        }
        for chunk in out.normals.chunks_exact_mut(3) {
            let r = rot([chunk[0] as f64, chunk[1] as f64, chunk[2] as f64]);
            let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt().max(1e-12);
            chunk[0] = (r[0] / len) as f32;
            chunk[1] = (r[1] / len) as f32;
            chunk[2] = (r[2] / len) as f32;
        }
        out
    }

    pub fn merge(&mut self, other: &Mesh) {
        let base = (self.positions.len() / 3) as u32;
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        for &idx in &other.indices {
            self.indices.push(base + idx);
        }
    }

    /// Computes exact signed volume (mm^3) using divergence theorem on triangle soup.
    pub fn signed_volume(&self) -> f64 {
        let mut vol6 = 0.0f64;
        for tri in self.indices.chunks_exact(3) {
            let p = |i: u32| -> [f64; 3] {
                let k = (i as usize) * 3;
                [
                    self.positions[k] as f64,
                    self.positions[k + 1] as f64,
                    self.positions[k + 2] as f64,
                ]
            };
            let a = p(tri[0]);
            let b = p(tri[1]);
            let c = p(tri[2]);
            let cross = [
                b[1] * c[2] - b[2] * c[1],
                b[2] * c[0] - b[0] * c[2],
                b[0] * c[1] - b[1] * c[0],
            ];
            vol6 += a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2];
        }
        vol6 / 6.0
    }

    /// Checks whether every quantized directed edge has an exact opposite twin (watertight closed manifold).
    pub fn is_watertight_manifold(&self) -> bool {
        if self.indices.is_empty() || self.indices.len() % 3 != 0 {
            return false;
        }
        let q = |idx: u32| -> (i64, i64, i64) {
            let k = (idx as usize) * 3;
            (
                (self.positions[k] as f64 * 10_000.0).round() as i64,
                (self.positions[k + 1] as f64 * 10_000.0).round() as i64,
                (self.positions[k + 2] as f64 * 10_000.0).round() as i64,
            )
        };
        let mut edge_counts: HashMap<((i64, i64, i64), (i64, i64, i64)), i32> = HashMap::new();
        for tri in self.indices.chunks_exact(3) {
            let v = [q(tri[0]), q(tri[1]), q(tri[2])];
            if v[0] == v[1] || v[1] == v[2] || v[2] == v[0] {
                continue;
            }
            for (u, w) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
                *edge_counts.entry((u, w)).or_insert(0) += 1;
            }
        }
        if edge_counts.is_empty() {
            return false;
        }
        edge_counts
            .iter()
            .all(|(&(u, w), &cnt)| cnt == 1 && edge_counts.get(&(w, u)) == Some(&1))
    }

    pub fn bounding_box(&self) -> ([f32; 3], [f32; 3]) {
        if self.positions.is_empty() {
            return ([0.0; 3], [0.0; 3]);
        }
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for c in self.positions.chunks_exact(3) {
            for i in 0..3 {
                min[i] = min[i].min(c[i]);
                max[i] = max[i].max(c[i]);
            }
        }
        (min, max)
    }

    pub fn surface_area(&self) -> f64 {
        let mut total = 0.0f64;
        for tri in self.indices.chunks_exact(3) {
            let p = |i: u32| -> [f64; 3] {
                let k = (i as usize) * 3;
                [
                    self.positions[k] as f64,
                    self.positions[k + 1] as f64,
                    self.positions[k + 2] as f64,
                ]
            };
            let a = p(tri[0]);
            let b = p(tri[1]);
            let c = p(tri[2]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cx = u[1] * v[2] - u[2] * v[1];
            let cy = u[2] * v[0] - u[0] * v[2];
            let cz = u[0] * v[1] - u[1] * v[0];
            total += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
        }
        total
    }

    /// Shifts mesh vertically so its lowest vertex rests exactly on Z = 0.0 (FDM build plate).
    pub fn place_on_build_plate(&self) -> Self {
        let (min, _) = self.bounding_box();
        if !min[2].is_finite() {
            return self.clone();
        }
        self.translate(0.0, 0.0, -(min[2] as f64))
    }
}

/// Extrudes a 2D CCW outer polygon with optional CW holes from z0 to z1 with watertight caps & walls.
pub fn extrude_polygon_with_holes(
    outer_ccw: &[[f64; 2]],
    holes_cw: &[Vec<[f64; 2]>],
    z0: f64,
    z1: f64,
) -> Mesh {
    let mut mesh = Mesh::new();
    if outer_ccw.len() < 3 || (z1 - z0).abs() < 1e-9 {
        return mesh;
    }
    let (z_lo, z_hi) = if z0 <= z1 { (z0, z1) } else { (z1, z0) };

    let mut coords = Vec::with_capacity((outer_ccw.len() + holes_cw.iter().map(|h| h.len()).sum::<usize>()) * 2);
    let mut pts_2d = Vec::new();
    for &[x, y] in outer_ccw {
        coords.push(x);
        coords.push(y);
        pts_2d.push([x, y]);
    }
    let mut hole_indices = Vec::with_capacity(holes_cw.len());
    for hole in holes_cw {
        hole_indices.push(pts_2d.len());
        for &[x, y] in hole {
            coords.push(x);
            coords.push(y);
            pts_2d.push([x, y]);
        }
    }

    let tris = earcutr::earcut(&coords, &hole_indices, 2).unwrap_or_default();
    for tri in tris.chunks_exact(3) {
        let a = pts_2d[tri[0]];
        let b = pts_2d[tri[1]];
        let c = pts_2d[tri[2]];
        let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area2.abs() < 1e-12 {
            continue;
        }
        let (p0, p1, p2) = if area2 > 0.0 { (a, b, c) } else { (a, c, b) };
        // Top cap (+Z, CCW)
        mesh.push_tri(
            [p0[0], p0[1], z_hi],
            [p1[0], p1[1], z_hi],
            [p2[0], p2[1], z_hi],
            [0.0, 0.0, 1.0],
        );
        // Bottom cap (-Z, reversed winding)
        mesh.push_tri(
            [p0[0], p0[1], z_lo],
            [p2[0], p2[1], z_lo],
            [p1[0], p1[1], z_lo],
            [0.0, 0.0, -1.0],
        );
    }

    let add_walls = |m: &mut Mesh, loop_pts: &[[f64; 2]]| {
        let n = loop_pts.len();
        for i in 0..n {
            let p0 = loop_pts[i];
            let p1 = loop_pts[(i + 1) % n];
            let dx = p1[0] - p0[0];
            let dy = p1[1] - p0[1];
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-12 {
                continue;
            }
            let normal = [dy / len, -dx / len, 0.0];
            let a = [p0[0], p0[1], z_lo];
            let b = [p1[0], p1[1], z_lo];
            let c = [p1[0], p1[1], z_hi];
            let d = [p0[0], p0[1], z_hi];
            m.push_tri(a, b, c, normal);
            m.push_tri(a, c, d, normal);
        }
    };

    add_walls(&mut mesh, outer_ccw);
    for hole in holes_cw {
        add_walls(&mut mesh, hole);
    }

    mesh
}

pub fn rect_polygon_ccw(cx: f64, cy: f64, w: f64, h: f64) -> Vec<[f64; 2]> {
    let hw = w * 0.5;
    let hh = h * 0.5;
    vec![
        [cx - hw, cy - hh],
        [cx + hw, cy - hh],
        [cx + hw, cy + hh],
        [cx - hw, cy + hh],
    ]
}

pub fn rounded_rect_polygon_ccw(cx: f64, cy: f64, w: f64, h: f64, r: f64, arc_segs: usize) -> Vec<[f64; 2]> {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let r = r.min(hw - 1e-4).min(hh - 1e-4).max(0.0);
    if r <= 1e-5 {
        return rect_polygon_ccw(cx, cy, w, h);
    }
    let corners = [
        (cx + hw - r, cy + hh - r, 0.0, 90.0),
        (cx - hw + r, cy + hh - r, 90.0, 180.0),
        (cx - hw + r, cy - hh + r, 180.0, 270.0),
        (cx + hw - r, cy - hh + r, 270.0, 360.0),
    ];
    let n = arc_segs.max(2);
    let mut pts = Vec::with_capacity(4 * (n + 1));
    for (ccx, ccy, a0, a1) in corners {
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let a = (a0 + (a1 - a0) * t) * PI / 180.0;
            pts.push([ccx + r * a.cos(), ccy + r * a.sin()]);
        }
    }
    pts
}

pub fn circle_polygon(cx: f64, cy: f64, r: f64, segs: usize, cw: bool) -> Vec<[f64; 2]> {
    let n = segs.max(8);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let frac = i as f64 / n as f64;
        let angle = if cw { -2.0 * PI * frac } else { 2.0 * PI * frac };
        pts.push([cx + r * angle.cos(), cy + r * angle.sin()]);
    }
    pts
}

pub fn diamond_polygon(across_flats: f64, cw: bool) -> Vec<[f64; 2]> {
    let v = across_flats / std::f64::consts::SQRT_2;
    if cw {
        vec![[0.0, v], [v, 0.0], [0.0, -v], [-v, 0.0]]
    } else {
        vec![[0.0, v], [-v, 0.0], [0.0, -v], [v, 0.0]]
    }
}

pub fn box_mesh(cx: f64, cy: f64, cz: f64, sx: f64, sy: f64, sz: f64) -> Mesh {
    let poly = rect_polygon_ccw(cx, cy, sx, sy);
    extrude_polygon_with_holes(&poly, &[], cz - sz * 0.5, cz + sz * 0.5)
}

/// Extrudes a stepped two-tier solid (lower flange z0..z1 + upper boss z1..z2) as ONE watertight manifold shell
/// with zero internal horizontal seam faces.
pub fn extrude_two_tier(
    lower_outer_ccw: &[[f64; 2]],
    upper_outer_ccw: &[[f64; 2]],
    through_holes_cw: &[Vec<[f64; 2]>],
    z0: f64,
    z1: f64,
    z2: f64,
) -> Mesh {
    let mut mesh = Mesh::new();

    let triangulate_cap = |m: &mut Mesh, outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>], z: f64, up: bool| {
        let mut coords = Vec::new();
        let mut pts_2d = Vec::new();
        for &[x, y] in outer {
            coords.push(x);
            coords.push(y);
            pts_2d.push([x, y]);
        }
        let mut h_idx = Vec::with_capacity(holes.len());
        for h in holes {
            h_idx.push(pts_2d.len());
            for &[x, y] in h {
                coords.push(x);
                coords.push(y);
                pts_2d.push([x, y]);
            }
        }
        let tris = earcutr::earcut(&coords, &h_idx, 2).unwrap_or_default();
        let nz = if up { 1.0 } else { -1.0 };
        for tri in tris.chunks_exact(3) {
            let a = pts_2d[tri[0]];
            let b = pts_2d[tri[1]];
            let c = pts_2d[tri[2]];
            let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area2.abs() < 1e-12 {
                continue;
            }
            let (p0, p1, p2) = if area2 > 0.0 { (a, b, c) } else { (a, c, b) };
            if up {
                m.push_tri([p0[0], p0[1], z], [p1[0], p1[1], z], [p2[0], p2[1], z], [0.0, 0.0, nz]);
            } else {
                m.push_tri([p0[0], p0[1], z], [p2[0], p2[1], z], [p1[0], p1[1], z], [0.0, 0.0, nz]);
            }
        }
    };

    let add_walls = |m: &mut Mesh, loop_pts: &[[f64; 2]], za: f64, zb: f64| {
        let n = loop_pts.len();
        for i in 0..n {
            let p0 = loop_pts[i];
            let p1 = loop_pts[(i + 1) % n];
            let dx = p1[0] - p0[0];
            let dy = p1[1] - p0[1];
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-12 {
                continue;
            }
            let normal = [dy / len, -dx / len, 0.0];
            m.push_tri([p0[0], p0[1], za], [p1[0], p1[1], za], [p1[0], p1[1], zb], normal);
            m.push_tri([p0[0], p0[1], za], [p1[0], p1[1], zb], [p0[0], p0[1], zb], normal);
        }
    };

    // 1. Bottom cap at z0
    triangulate_cap(&mut mesh, lower_outer_ccw, through_holes_cw, z0, false);
    // 2. Step shelf at z1 (lower_outer minus upper_outer, facing +Z)
    let upper_as_hole: Vec<[f64; 2]> = upper_outer_ccw.iter().copied().rev().collect();
    triangulate_cap(&mut mesh, lower_outer_ccw, &[upper_as_hole], z1, true);
    // 3. Top cap at z2
    triangulate_cap(&mut mesh, upper_outer_ccw, through_holes_cw, z2, true);
    // 4. Side walls
    add_walls(&mut mesh, lower_outer_ccw, z0, z1);
    add_walls(&mut mesh, upper_outer_ccw, z1, z2);
    for h in through_holes_cw {
        add_walls(&mut mesh, h, z0, z2);
    }

    mesh
}

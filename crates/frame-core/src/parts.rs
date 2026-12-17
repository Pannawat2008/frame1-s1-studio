use crate::fdm::{audit_mesh_for_fdm, FdmPrintAudit, FdmSettings};
use crate::mesh::{
    circle_polygon, diamond_polygon, extrude_polygon_with_holes, extrude_two_tier,
    rect_polygon_ccw, rounded_rect_polygon_ccw, Mesh,
};
use crate::profile;
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartId {
    ProfileBeam,
    #[serde(rename = "corner_l_90")]
    CornerL90,
    #[serde(rename = "corner_cube_3way")]
    CornerCube3Way,
    DiamondKeyPin,
    JoinerInlineT,
    TnutNarrow,
    EndCap,
    MountingFoot,
}

impl PartId {
    pub fn as_str(&self) -> &'static str {
        match self {
            PartId::ProfileBeam => "profile_beam",
            PartId::CornerL90 => "corner_l_90",
            PartId::CornerCube3Way => "corner_cube_3way",
            PartId::DiamondKeyPin => "diamond_key_pin",
            PartId::JoinerInlineT => "joiner_inline_t",
            PartId::TnutNarrow => "tnut_narrow",
            PartId::EndCap => "end_cap",
            PartId::MountingFoot => "mounting_foot",
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        match s {
            "profile_beam" => Some(Self::ProfileBeam),
            "corner_l_90" => Some(Self::CornerL90),
            "corner_cube_3way" => Some(Self::CornerCube3Way),
            "diamond_key_pin" => Some(Self::DiamondKeyPin),
            "joiner_inline_t" => Some(Self::JoinerInlineT),
            "tnut_narrow" => Some(Self::TnutNarrow),
            "end_cap" => Some(Self::EndCap),
            "mounting_foot" => Some(Self::MountingFoot),
            _ => None,
        }
    }

    pub fn all() -> [PartId; 8] {
        [
            PartId::ProfileBeam,
            PartId::CornerL90,
            PartId::CornerCube3Way,
            PartId::DiamondKeyPin,
            PartId::JoinerInlineT,
            PartId::TnutNarrow,
            PartId::EndCap,
            PartId::MountingFoot,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PartParams {
    pub length_mm: f64,
    pub clearance_mm: f64,
    pub thread: String,
    pub variant: String,
}

impl Default for PartParams {
    fn default() -> Self {
        Self {
            length_mm: 200.0,
            clearance_mm: 0.20, // FDM-friendly default clearance
            thread: "M3".to_string(),
            variant: "t_3way".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: PartId,
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub step_file: &'static str,
    pub mating_interface: &'static str,
    pub fdm_orientation: &'static str,
    pub fdm_slicer_tip: &'static str,
    pub supports_length: bool,
    pub supports_clearance: bool,
    pub supports_thread: bool,
    pub supports_variant: bool,
    pub default_params: PartParams,
}

pub fn catalog() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            id: PartId::ProfileBeam,
            name: "Frame1-S1 Extruded Profile Beam",
            category: "Structural Extrusion",
            summary: "20x20 mm 4-slot profile with R5.0 outer corners, 4.00 mm T-slots, and keyed 45-deg diamond center bore.",
            step_file: "profile_beam.step",
            mating_interface: "4x 4.00 mm T-slot + 4.002 mm 45-deg diamond bore",
            fdm_orientation: "Vertical on Z=0 end face (0-deg walls, zero supports)",
            fdm_slicer_tip: "Use 4+ wall loops (2.17 mm min web prints solid); zero supports required.",
            supports_length: true,
            supports_clearance: false,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 200.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::CornerL90,
            name: "2-Way 90-deg Lightweight L-Gusset",
            category: "Corner Connector",
            summary: "45-deg-seated pocketed L-gusset with 4.00 mm T-slot ribs, diamond bolt holes, and central weight-relief cutout.",
            step_file: "corner_l_90.step",
            mating_interface: "2x orthogonal 4.00 mm T-slots (M3/M4 bolts)",
            fdm_orientation: "Flat on diagonal hypotenuse base (45-deg self-supporting pocket)",
            fdm_slicer_tip: "Print on diagonal base at 20% gyroid infill, 3 walls, supports OFF.",
            supports_length: false,
            supports_clearance: true,
            supports_thread: true,
            supports_variant: false,
            default_params: PartParams { length_mm: 42.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::CornerCube3Way,
            name: "3-Way XYZ Hollow Diamond Hub",
            category: "Corner Connector",
            summary: "Lightweight 20x20x20 R5 hub with 3 orthogonal 45-deg diamond through-sockets (zero overhangs >45 deg; mates with Key Pins).",
            step_file: "corner_cube_3way.step",
            mating_interface: "3x orthogonal 4.08 mm 45-deg diamond sockets + Key Pins",
            fdm_orientation: "Flat on Z=0 base; horizontal diamond roofs slope at exact 45 deg",
            fdm_slicer_tip: "Zero supports needed. Pair with 3x Diamond Key Pins for maximum layer shear strength.",
            supports_length: false,
            supports_clearance: true,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 20.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::DiamondKeyPin,
            name: "Keyed 4x4 Diamond Coupling Pin",
            category: "Corner Key / Dowel",
            summary: "Low-filament 4x4 mm anti-rotation coupling pin printed flat on the bed so layers run continuously along the load axis.",
            step_file: "diamond_key_pin.step",
            mating_interface: "Frame1-S1 4.002 mm diamond bore <-> 3-Way Cube Socket",
            fdm_orientation: "Flat on build plate (0-deg walls, continuous longitudinal fibers)",
            fdm_slicer_tip: "Print flat with 4 wall loops (100% solid core) for maximum bending strength.",
            supports_length: true,
            supports_clearance: true,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 22.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::JoinerInlineT,
            name: "Inline & 3-Way T-Slot Joiner",
            category: "Splice / Tee Connector",
            summary: "Low-profile internal T-slot tongue coupler (5.80x1.80 mm flange) in straight inline or 3-way T-junction variants.",
            step_file: "joiner_inline_t.step",
            mating_interface: "6.00x2.00 mm T-slot cavity + 4.00 mm mouth",
            fdm_orientation: "Flange flat down on Z=0 (0-deg overhang)",
            fdm_slicer_tip: "Flange-down orientation eliminates all overhangs; use 3 walls & 30% infill.",
            supports_length: true,
            supports_clearance: true,
            supports_thread: true,
            supports_variant: true,
            default_params: PartParams { length_mm: 48.0, variant: "t_3way".to_string(), ..Default::default() },
        },
        CatalogEntry {
            id: PartId::TnutNarrow,
            name: "M3/M4 Narrow Drop-In T-Nut",
            category: "Fastener Hardware",
            summary: "Slimmed narrow T-nut sized for Frame1-S1's 6.00x2.00 mm cavity (prints in ~2 min with ~0.15 g filament).",
            step_file: "tnut_narrow.step",
            mating_interface: "6.00x2.00 mm T-slot undercut cavity (M3/M4 bore)",
            fdm_orientation: "Flange flat down on Z=0 (0-deg overhang)",
            fdm_slicer_tip: "Print at 0.16 mm layer height, 100% infill or 4 walls; tap or thread M3/M4 directly.",
            supports_length: true,
            supports_clearance: true,
            supports_thread: true,
            supports_variant: false,
            default_params: PartParams { length_mm: 10.0, thread: "M3".to_string(), ..Default::default() },
        },
        CatalogEntry {
            id: PartId::EndCap,
            name: "Hollow-Plug Flush End Cap",
            category: "Finishing & Protection",
            summary: "Low-filament 20x20 R5 cap with hollowed 45-deg diamond plug and 4x slot retention tabs pointing upward.",
            step_file: "end_cap.step",
            mating_interface: "4.002 mm diamond bore + 4x 4.00 mm T-slot mouths",
            fdm_orientation: "Cap face flat down on Z=0, hollow plug & tabs pointing +Z (0-deg)",
            fdm_slicer_tip: "Prints cap-down in <8 min with zero supports and ~0.9 g filament.",
            supports_length: false,
            supports_clearance: true,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 10.4, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::MountingFoot,
            name: "Lightweight X-Ear Mounting Foot",
            category: "Base & Anchoring",
            summary: "Scalloped X-ear baseplate (4.0 mm thick, ~38% less filament) with 4x M5 ears, hollow R5 collar, and hollow diamond post.",
            step_file: "mounting_foot.step",
            mating_interface: "4x M5 anchor bolts + Frame1-S1 diamond bore",
            fdm_orientation: "Baseplate flat down on Z=0, hollow collar & post pointing +Z (0-deg)",
            fdm_slicer_tip: "Scalloped X-ears save ~38% filament; print at 3 walls, 20% gyroid, supports OFF.",
            supports_length: false,
            supports_clearance: true,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 20.0, ..Default::default() },
        },
    ]
}

fn thread_hole_radius(thread: &str) -> f64 {
    if thread.eq_ignore_ascii_case("M4") {
        2.1
    } else {
        1.6
    }
}

fn push_arc_xy(pts: &mut Vec<[f64; 2]>, cx: f64, cy: f64, r: f64, a0_deg: f64, a1_deg: f64, segs: usize) {
    let n = segs.max(2);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let a = (a0_deg + (a1_deg - a0_deg) * t) * PI / 180.0;
        pts.push([cx + r * a.cos(), cy + r * a.sin()]);
    }
}

fn build_corner_l90_print_bed(cl: f64, thread: &str) -> Mesh {
    let mut m = Mesh::new();
    // 2D cross-section in (x_bed, z_up) built in XY first, then rotated +90 deg around X
    let outer_2d = vec![[-21.0, 0.0], [21.0, 0.0], [0.0, 21.0]];
    let pocket_cw = vec![[-8.5, 4.0], [0.0, 12.5], [8.5, 4.0]];
    // Diamond bolt holes oriented at 0/90 in (x_bed, z_up) -> 45-deg self-supporting roofs!
    let hr = thread_hole_radius(thread);
    let d_hole = |cx: f64, cz: f64| -> Vec<[f64; 2]> {
        vec![
            [cx, cz + hr],
            [cx + hr, cz],
            [cx, cz - hr],
            [cx - hr, cz],
        ]
    };
    let h_left = d_hole(-13.8, 3.6);
    let h_right = d_hole(13.8, 3.6);

    let body = extrude_polygon_with_holes(&outer_2d, &[pocket_cw, h_left, h_right], -8.0, 8.0)
        .rotate_xyz(FRAC_PI_2, 0.0, 0.0);
    m.merge(&body);

    // 4.00 mm T-slot indexing ribs centered at Y=0 along the two 45-deg faces
    let rib_w = (profile::SLOT_MOUTH_MM - cl).max(2.6);
    let rib_r_2d = vec![[17.0, 4.0], [18.6, 5.6], [6.6, 17.6], [5.0, 16.0]];
    let rib_l_2d = vec![[-5.0, 16.0], [-6.6, 17.6], [-18.6, 5.6], [-17.0, 4.0]];
    let hw = rib_w * 0.5;
    m.merge(&extrude_polygon_with_holes(&rib_r_2d, &[], -hw, hw).rotate_xyz(FRAC_PI_2, 0.0, 0.0));
    m.merge(&extrude_polygon_with_holes(&rib_l_2d, &[], -hw, hw).rotate_xyz(FRAC_PI_2, 0.0, 0.0));
    m.place_on_build_plate()
}

fn build_corner_cube_hollow(cl: f64) -> Mesh {
    let mut m = Mesh::new();
    let outer_r5 = rounded_rect_polygon_ccw(0.0, 0.0, 20.0, 20.0, 5.0, 8);
    let sock_flats = profile::BORE_ACROSS_FLATS_MM + (cl * 0.35).clamp(0.04, 0.14);
    let v = sock_flats / std::f64::consts::SQRT_2; // ~2.88 mm
    let z0 = 10.0;
    let v_bore_cw = diamond_polygon(sock_flats, true);

    let push_cap = |mesh: &mut Mesh, z: f64, up: bool| {
        let mut coords = Vec::new();
        let mut pts = Vec::new();
        for &[x, y] in &outer_r5 {
            coords.push(x);
            coords.push(y);
            pts.push([x, y]);
        }
        let h_idx = vec![pts.len()];
        for &[x, y] in &v_bore_cw {
            coords.push(x);
            coords.push(y);
            pts.push([x, y]);
        }
        let tris = earcutr::earcut(&coords, &h_idx, 2).unwrap_or_default();
        let nz = if up { 1.0 } else { -1.0 };
        for tri in tris.chunks_exact(3) {
            let a = pts[tri[0]];
            let b = pts[tri[1]];
            let c = pts[tri[2]];
            let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area2.abs() < 1e-12 {
                continue;
            }
            let (p0, p1, p2) = if area2 > 0.0 { (a, b, c) } else { (a, c, b) };
            if up {
                mesh.push_tri([p0[0], p0[1], z], [p1[0], p1[1], z], [p2[0], p2[1], z], [0.0, 0.0, nz]);
            } else {
                mesh.push_tri([p0[0], p0[1], z], [p2[0], p2[1], z], [p1[0], p1[1], z], [0.0, 0.0, nz]);
            }
        }
    };

    // Pieces A & B: bottom cap at z=0 and top cap at z=20
    push_cap(&mut m, 0.0, false);
    push_cap(&mut m, 20.0, true);

    let push_quad = |mesh: &mut Mesh, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], n: [f64; 3]| {
        mesh.push_tri(a, b, c, n);
        mesh.push_tri(a, c, d, n);
    };

    // One quadrant/side unit (+X face wall, +X/+Y R5 corner wall, (+X,+Y) diamond bore, +X socket tunnel), rotated 4x
    let mut unit = Mesh::new();

    // Piece C1: R5 corner arc wall from (10, 5) to (5, 10) extruded z=0..20
    let mut arc_pts = Vec::new();
    push_arc_xy(&mut arc_pts, 5.0, 5.0, 5.0, 0.0, 90.0, 8);
    for i in 0..(arc_pts.len() - 1) {
        let p0 = arc_pts[i];
        let p1 = arc_pts[i + 1];
        let dx = p1[0] - p0[0];
        let dy = p1[1] - p0[1];
        let len = (dx * dx + dy * dy).sqrt().max(1e-12);
        let n = [dy / len, -dx / len, 0.0];
        push_quad(&mut unit, [p0[0], p0[1], 0.0], [p1[0], p1[1], 0.0], [p1[0], p1[1], 20.0], [p0[0], p0[1], 20.0], n);
    }

    // Piece C2: +X face flat strips outside +/-v and around the diamond opening
    let nx = [1.0, 0.0, 0.0];
    push_quad(&mut unit, [10.0, -5.0, 0.0], [10.0, -v, 0.0], [10.0, -v, 20.0], [10.0, -5.0, 20.0], nx);
    push_quad(&mut unit, [10.0, v, 0.0], [10.0, 5.0, 0.0], [10.0, 5.0, 20.0], [10.0, v, 20.0], nx);
    // Below diamond on +X face
    unit.push_tri([10.0, -v, 0.0], [10.0, v, 0.0], [10.0, 0.0, z0 - v], nx);
    unit.push_tri([10.0, -v, 0.0], [10.0, 0.0, z0 - v], [10.0, -v, z0], nx);
    unit.push_tri([10.0, v, 0.0], [10.0, v, z0], [10.0, 0.0, z0 - v], nx);
    // Above diamond on +X face
    unit.push_tri([10.0, -v, 20.0], [10.0, 0.0, z0 + v], [10.0, v, 20.0], nx);
    unit.push_tri([10.0, -v, 20.0], [10.0, -v, z0], [10.0, 0.0, z0 + v], nx);
    unit.push_tri([10.0, v, 20.0], [10.0, 0.0, z0 + v], [10.0, v, z0], nx);

    // Piece D: Vertical diamond bore wall on (v,0)->(0,v), trimmed by tunnel intersection z = 10 +- max(x, y)
    let nb = [-std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2, 0.0];
    let vh = v * 0.5;
    push_quad(&mut unit, [v, 0.0, 0.0], [vh, vh, 0.0], [vh, vh, z0 - vh], [v, 0.0, z0 - v], nb);
    push_quad(&mut unit, [vh, vh, 0.0], [0.0, v, 0.0], [0.0, v, z0 - v], [vh, vh, z0 - vh], nb);
    push_quad(&mut unit, [v, 0.0, z0 + v], [vh, vh, z0 + vh], [vh, vh, 20.0], [v, 0.0, 20.0], nb);
    push_quad(&mut unit, [vh, vh, z0 + vh], [0.0, v, z0 + v], [0.0, v, 20.0], [vh, vh, 20.0], nb);

    // Piece E: +X tunnel roof & floor pentagons (exact 45-deg slopes)
    // Upper-right roof (y in [0, v]): normal (0, -1, -1)/sqrt(2)
    let p0 = [v, 0.0, z0 + v];
    let p1 = [vh, vh, z0 + vh];
    let p2 = [v, v, z0];
    let p3 = [10.0, v, z0];
    let p4 = [10.0, 0.0, z0 + v];
    let n_ur = [0.0, -std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
    unit.push_tri(p0, p3, p4, n_ur);
    unit.push_tri(p0, p2, p3, n_ur);
    unit.push_tri(p0, p1, p2, n_ur);

    // Upper-left roof (mirror y -> -y): normal (0, +1, -1)/sqrt(2)
    let n_ul = [0.0, std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
    let my = |p: [f64; 3]| [p[0], -p[1], p[2]];
    unit.push_tri(my(p0), my(p4), my(p3), n_ul);
    unit.push_tri(my(p0), my(p3), my(p2), n_ul);
    unit.push_tri(my(p0), my(p2), my(p1), n_ul);

    // Lower-right floor (mirror z -> 20 - z): normal (0, -1, +1)/sqrt(2)
    let n_lr = [0.0, -std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
    let mz = |p: [f64; 3]| [p[0], p[1], 20.0 - p[2]];
    unit.push_tri(mz(p0), mz(p4), mz(p3), n_lr);
    unit.push_tri(mz(p0), mz(p3), mz(p2), n_lr);
    unit.push_tri(mz(p0), mz(p2), mz(p1), n_lr);

    // Lower-left floor (mirror y and z): normal (0, +1, +1)/sqrt(2)
    let n_ll = [0.0, std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
    let myz = |p: [f64; 3]| [p[0], -p[1], 20.0 - p[2]];
    unit.push_tri(myz(p0), myz(p3), myz(p4), n_ll);
    unit.push_tri(myz(p0), myz(p2), myz(p3), n_ll);
    unit.push_tri(myz(p0), myz(p1), myz(p2), n_ll);

    for q in 0..4 {
        m.merge(&unit.rotate_xyz(0.0, 0.0, (q as f64) * FRAC_PI_2));
    }
    m
}

fn build_diamond_key_pin_print(len: f64, cl: f64) -> Mesh {
    let side = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.1);
    let hl = len.clamp(12.0, 60.0) * 0.5;
    let hs = side * 0.5;
    let ch = 0.55;
    // Flat octagonal-chamfered pin lying in XY on Z=0..side
    let poly = vec![
        [-hl + ch, -hs],
        [hl - ch, -hs],
        [hl, -hs + ch],
        [hl, hs - ch],
        [hl - ch, hs],
        [-hl + ch, hs],
        [-hl, hs - ch],
        [-hl, -hs + ch],
    ];
    extrude_polygon_with_holes(&poly, &[], 0.0, side)
}

fn build_end_cap_print(cl: f64) -> Mesh {
    let mut m = Mesh::new();
    // Single-shell cap + hollow diamond plug (no internal z=2.4 seam!)
    let cap_outer = rounded_rect_polygon_ccw(0.0, 0.0, 20.0, 20.0, 5.0, 8);
    let across_out = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.1);
    let plug_outer_ccw = diamond_polygon(across_out, false);
    let plug_hole_cw = diamond_polygon((across_out - 1.7).max(1.2), true);
    // Note: hole stops at z=2.4 if we want solid cap face, or goes through for minimum filament!
    // Solid cap face on Z=0..2.4 + 4 vertical slot tabs is clean; use two-tier on cap+plug (open center = even less filament + clean vent!)
    m.merge(&extrude_two_tier(&cap_outer, &plug_outer_ccw, &[plug_hole_cw], 0.0, 2.4, 10.4));

    let tab_w = (profile::SLOT_MOUTH_MM - cl).max(2.6);
    for (tx, ty, sx, sy) in [
        (7.4, 0.0, 2.0, tab_w),
        (-7.4, 0.0, 2.0, tab_w),
        (0.0, 7.4, tab_w, 2.0),
        (0.0, -7.4, tab_w, 2.0),
    ] {
        // Tabs sit directly on cap top; omit redundant bottom cap by using open-bottom 5-sided tab or box (wait: box bottom sits at z=2.4 > 0.25! Let's omit bottom face of tab or weld)
        let tab = rect_polygon_ccw(tx, ty, sx, sy);
        // Build 4 walls + top cap only (open bottom rests directly on z=2.4 solid cap!)
        let mut t_mesh = Mesh::new();
        let top_tri = &tab;
        t_mesh.push_tri([top_tri[0][0], top_tri[0][1], 8.4], [top_tri[1][0], top_tri[1][1], 8.4], [top_tri[2][0], top_tri[2][1], 8.4], [0.0, 0.0, 1.0]);
        t_mesh.push_tri([top_tri[0][0], top_tri[0][1], 8.4], [top_tri[2][0], top_tri[2][1], 8.4], [top_tri[3][0], top_tri[3][1], 8.4], [0.0, 0.0, 1.0]);
        for i in 0..4 {
            let p0 = top_tri[i];
            let p1 = top_tri[(i + 1) % 4];
            let dx = p1[0] - p0[0];
            let dy = p1[1] - p0[1];
            let l = (dx * dx + dy * dy).sqrt().max(1e-12);
            let n = [dy / l, -dx / l, 0.0];
            t_mesh.push_tri([p0[0], p0[1], 2.4], [p1[0], p1[1], 2.4], [p1[0], p1[1], 8.4], n);
            t_mesh.push_tri([p0[0], p0[1], 2.4], [p1[0], p1[1], 8.4], [p0[0], p0[1], 8.4], n);
        }
        m.merge(&t_mesh);
    }
    m
}

fn build_mounting_foot_print(cl: f64) -> Mesh {
    // Scalloped X-ear lightweight baseplate + hollow collar + hollow diamond post (single watertight 3-tier shell!)
    let mut q0 = vec![[11.5, 0.0], [11.5, 4.5]];
    push_arc_xy(&mut q0, 15.0, 15.0, 6.5, -45.0, 135.0, 10);
    q0.push([4.5, 11.5]);
    q0.push([0.0, 11.5]);

    let mut base_outer = Vec::with_capacity(q0.len() * 4);
    for q in 0..4 {
        for &[x, y] in &q0 {
            base_outer.push(match q {
                0 => [x, y],
                1 => [-y, x],
                2 => [-x, -y],
                _ => [y, -x],
            });
        }
    }

    let ear_holes = vec![
        circle_polygon(15.0, 15.0, 2.75, 16, true),
        circle_polygon(-15.0, 15.0, 2.75, 16, true),
        circle_polygon(-15.0, -15.0, 2.75, 16, true),
        circle_polygon(15.0, -15.0, 2.75, 16, true),
    ];

    let across_out = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.1);
    let center_hole = diamond_polygon((across_out - 1.7).max(1.2), true);
    let collar_ccw = rounded_rect_polygon_ccw(0.0, 0.0, 20.0, 20.0, 5.0, 8);
    let post_ccw = diamond_polygon(across_out, false);

    let mut all_base_holes = ear_holes;
    all_base_holes.push(center_hole.clone());
    let mut m = Mesh::new();
    let collar_hole_cw: Vec<[f64; 2]> = collar_ccw.iter().copied().rev().collect();
    let mut shelf_holes = all_base_holes.clone();
    let push_earcut = |mesh: &mut Mesh, outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>], z: f64, up: bool| {
        let mut coords = Vec::new();
        let mut pts = Vec::new();
        for &[x, y] in outer { coords.push(x); coords.push(y); pts.push([x, y]); }
        let mut hi = Vec::new();
        for h in holes { hi.push(pts.len()); for &[x, y] in h { coords.push(x); coords.push(y); pts.push([x, y]); } }
        let tris = earcutr::earcut(&coords, &hi, 2).unwrap_or_default();
        let nz = if up { 1.0 } else { -1.0 };
        for t in tris.chunks_exact(3) {
            let (a, b, c) = (pts[t[0]], pts[t[1]], pts[t[2]]);
            let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area2.abs() < 1e-12 { continue; }
            let (p0, p1, p2) = if area2 > 0.0 { (a, b, c) } else { (a, c, b) };
            if up {
                mesh.push_tri([p0[0], p0[1], z], [p1[0], p1[1], z], [p2[0], p2[1], z], [0.0, 0.0, nz]);
            } else {
                mesh.push_tri([p0[0], p0[1], z], [p2[0], p2[1], z], [p1[0], p1[1], z], [0.0, 0.0, nz]);
            }
        }
    };
    let add_w = |mesh: &mut Mesh, lp: &[[f64; 2]], za: f64, zb: f64| {
        for i in 0..lp.len() {
            let (p0, p1) = (lp[i], lp[(i + 1) % lp.len()]);
            let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
            let l = (dx * dx + dy * dy).sqrt();
            if l < 1e-12 { continue; }
            let n = [dy / l, -dx / l, 0.0];
            mesh.push_tri([p0[0], p0[1], za], [p1[0], p1[1], za], [p1[0], p1[1], zb], n);
            mesh.push_tri([p0[0], p0[1], za], [p1[0], p1[1], zb], [p0[0], p0[1], zb], n);
        }
    };
    push_earcut(&mut m, &base_outer, &all_base_holes, 0.0, false);
    shelf_holes.pop(); // remove center_hole, replace with collar_hole_cw
    shelf_holes.push(collar_hole_cw);
    push_earcut(&mut m, &base_outer, &shelf_holes, 4.0, true);
    let post_hole_cw: Vec<[f64; 2]> = post_ccw.iter().copied().rev().collect();
    push_earcut(&mut m, &collar_ccw, &[post_hole_cw], 10.0, true);
    push_earcut(&mut m, &post_ccw, &[center_hole.clone()], 20.0, true);
    add_w(&mut m, &base_outer, 0.0, 4.0);
    for eh in &all_base_holes[..4] { add_w(&mut m, eh, 0.0, 4.0); }
    add_w(&mut m, &collar_ccw, 4.0, 10.0);
    add_w(&mut m, &post_ccw, 10.0, 20.0);
    add_w(&mut m, &center_hole, 0.0, 20.0);
    m
}

/// Generates mesh in **assembly orientation** (used by 3D Frame Builder).
pub fn generate_part_mesh(part_id: PartId, params: &PartParams) -> Mesh {
    let cl = params.clearance_mm.clamp(0.02, 0.50);
    match part_id {
        PartId::ProfileBeam => {
            let len = params.length_mm.clamp(5.0, 3000.0);
            let outer = profile::profile_outer_polygon(8);
            let bore = profile::profile_bore_polygon_cw();
            extrude_polygon_with_holes(&outer, &[bore], -len * 0.5, len * 0.5)
        }
        PartId::CornerL90 => {
            // Rotate 45-deg-seated gusset so the 90-deg corner arms align along +X and +Z
            build_corner_l90_print_bed(cl, &params.thread)
                .rotate_xyz(0.0, FRAC_PI_4, 0.0)
                .translate(15.0, 0.0, 15.0)
        }
        PartId::CornerCube3Way => {
            build_corner_cube_hollow(cl).translate(0.0, 0.0, -10.0)
        }
        PartId::DiamondKeyPin => {
            let side = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.1);
            build_diamond_key_pin_print(params.length_mm, cl)
                .translate(0.0, 0.0, -side * 0.5)
                .rotate_xyz(FRAC_PI_4, 0.0, 0.0)
        }
        PartId::JoinerInlineT => {
            let len = params.length_mm.clamp(24.0, 120.0);
            let fw = (profile::SLOT_CAVITY_W_MM - cl).max(4.8);
            let ft = (profile::SLOT_CAVITY_D_MM - cl).max(1.4);
            let nw = (profile::SLOT_MOUTH_MM - cl).max(2.8);
            let hole_r = thread_hole_radius(&params.thread);

            if params.variant == "t_3way" {
                let hl = len * 0.5;
                let stem_y = hl * 0.95;
                let t_poly = |w: f64| -> Vec<[f64; 2]> {
                    let hw = w * 0.5;
                    vec![
                        [-hl, -hw],
                        [hl, -hw],
                        [hl, hw],
                        [hw, hw],
                        [hw, stem_y],
                        [-hw, stem_y],
                        [-hw, hw],
                        [-hl, hw],
                    ]
                };
                let h1 = circle_polygon(-len * 0.28, 0.0, hole_r, 14, true);
                let h2 = circle_polygon(len * 0.28, 0.0, hole_r, 14, true);
                let h3 = circle_polygon(0.0, stem_y * 0.62, hole_r, 14, true);
                extrude_two_tier(&t_poly(fw), &t_poly(nw), &[h1, h2, h3], 0.0, ft, ft + 2.4)
            } else {
                let bar_poly = rect_polygon_ccw(0.0, 0.0, len, fw);
                let neck_poly = rect_polygon_ccw(0.0, 0.0, len, nw);
                let h1 = circle_polygon(-len * 0.28, 0.0, hole_r, 14, true);
                let h2 = circle_polygon(len * 0.28, 0.0, hole_r, 14, true);
                extrude_two_tier(&bar_poly, &neck_poly, &[h1, h2], 0.0, ft, ft + 2.4)
            }
        }
        PartId::TnutNarrow => {
            let len = params.length_mm.clamp(6.0, 30.0);
            let flange_w = (profile::SLOT_CAVITY_W_MM - cl).max(4.8);
            let flange_t = (profile::SLOT_CAVITY_D_MM - cl).max(1.4);
            let neck_w = (profile::SLOT_MOUTH_MM - cl).max(2.8);
            let neck_len = (len * 0.68).max(4.5);
            let hole_r = thread_hole_radius(&params.thread);

            let flange = rounded_rect_polygon_ccw(0.0, 0.0, len, flange_w, 0.5, 4);
            let neck = rect_polygon_ccw(0.0, 0.0, neck_len, neck_w);
            let hole = circle_polygon(0.0, 0.0, hole_r, 18, true);
            extrude_two_tier(&flange, &neck, &[hole], 0.0, flange_t, flange_t + 2.4)
        }
        PartId::EndCap => {
            // Assembly orientation: cap face at +Z, plug pointing -Z into beam end
            build_end_cap_print(cl)
                .rotate_xyz(PI, 0.0, 0.0)
                .translate(0.0, 0.0, 2.4)
        }
        PartId::MountingFoot => build_mounting_foot_print(cl),
    }
}

/// Generates mesh in **FDM zero-support build-plate orientation (`Z = 0`)**.
pub fn generate_print_ready_mesh(part_id: PartId, params: &PartParams) -> Mesh {
    let cl = params.clearance_mm.clamp(0.02, 0.50);
    match part_id {
        PartId::ProfileBeam => generate_part_mesh(part_id, params).place_on_build_plate(),
        PartId::CornerL90 => build_corner_l90_print_bed(cl, &params.thread),
        PartId::CornerCube3Way => build_corner_cube_hollow(cl),
        PartId::DiamondKeyPin => build_diamond_key_pin_print(params.length_mm, cl),
        PartId::JoinerInlineT => generate_part_mesh(part_id, params).place_on_build_plate(),
        PartId::TnutNarrow => generate_part_mesh(part_id, params).place_on_build_plate(),
        PartId::EndCap => build_end_cap_print(cl),
        PartId::MountingFoot => build_mounting_foot_print(cl),
    }
}

pub fn audit_part_fdm(part_id: PartId, params: &PartParams, settings: &FdmSettings) -> FdmPrintAudit {
    let cat = catalog();
    let entry = cat.into_iter().find(|e| e.id == part_id).unwrap();
    let print_mesh = generate_print_ready_mesh(part_id, params);
    audit_mesh_for_fdm(
        &print_mesh,
        settings,
        entry.fdm_orientation,
        entry.fdm_slicer_tip,
    )
}

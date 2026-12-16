use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Exact OpenCASCADE 8.0.1 verified geometric & sectional constants for Frame1-S1 (`S1`).
pub const PROFILE_NAME: &str = "Frame1-S1";
pub const STEP_PRODUCT_ID: &str = "S1";

pub const WIDTH_MM: f64 = 20.0;
pub const HALF_WIDTH_MM: f64 = 10.0;
pub const OUTER_CORNER_R_MM: f64 = 5.0;

pub const SLOT_MOUTH_MM: f64 = 4.0;
pub const SLOT_LIP_DEPTH_MM: f64 = 3.0;
pub const SLOT_CAVITY_W_MM: f64 = 6.0;
pub const SLOT_CAVITY_D_MM: f64 = 2.0;
pub const SLOT_TOTAL_DEPTH_MM: f64 = 5.0;
pub const SLOT_FILLET_R_MM: f64 = 1.0;

pub const BORE_VERTEX_MM: f64 = 2.83;
pub const BORE_ACROSS_FLATS_MM: f64 = 4.002_224_381_515_859;
pub const BORE_DIAGONAL_MM: f64 = 5.66;
pub const MIN_WEB_MM: f64 = 2.17;

pub const AREA_MM2: f64 = 268.238_831_032_565_2;
pub const OUTER_PERIMETER_MM: f64 = 123.982_297_150_257_1;
pub const INNER_PERIMETER_MM: f64 = 16.008_897_526_063_436;
pub const TOTAL_PERIMETER_MM: f64 = 139.991_194_676_320_53;
pub const IXX_MM4: f64 = 8_901.753_931_743_306;
pub const IYY_MM4: f64 = 8_901.753_931_743_307;
pub const IP_MM4: f64 = 17_803.507_863_486_61;
pub const WXX_MM3: f64 = 890.175_393_174_330_6;
pub const RADIUS_GYRATION_MM: f64 = 5.760_722_676_611_116;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileMetadata {
    pub name: &'static str,
    pub step_product_id: &'static str,
    pub width_mm: f64,
    pub outer_corner_r_mm: f64,
    pub slot_mouth_mm: f64,
    pub slot_lip_depth_mm: f64,
    pub slot_cavity_w_mm: f64,
    pub slot_cavity_d_mm: f64,
    pub slot_total_depth_mm: f64,
    pub slot_fillet_r_mm: f64,
    pub bore_across_flats_mm: f64,
    pub bore_diagonal_mm: f64,
    pub min_web_mm: f64,
    pub area_mm2: f64,
    pub ixx_mm4: f64,
    pub ip_mm4: f64,
    pub wxx_mm3: f64,
    pub radius_gyration_mm: f64,
    pub hardware_note: &'static str,
    pub dfm_note: &'static str,
}

pub fn profile_metadata() -> ProfileMetadata {
    ProfileMetadata {
        name: PROFILE_NAME,
        step_product_id: STEP_PRODUCT_ID,
        width_mm: WIDTH_MM,
        outer_corner_r_mm: OUTER_CORNER_R_MM,
        slot_mouth_mm: SLOT_MOUTH_MM,
        slot_lip_depth_mm: SLOT_LIP_DEPTH_MM,
        slot_cavity_w_mm: SLOT_CAVITY_W_MM,
        slot_cavity_d_mm: SLOT_CAVITY_D_MM,
        slot_total_depth_mm: SLOT_TOTAL_DEPTH_MM,
        slot_fillet_r_mm: SLOT_FILLET_R_MM,
        bore_across_flats_mm: BORE_ACROSS_FLATS_MM,
        bore_diagonal_mm: BORE_DIAGONAL_MM,
        min_web_mm: MIN_WEB_MM,
        area_mm2: AREA_MM2,
        ixx_mm4: IXX_MM4,
        ip_mm4: IP_MM4,
        wxx_mm3: WXX_MM3,
        radius_gyration_mm: RADIUS_GYRATION_MM,
        hardware_note: "Non-standard 4.00 mm T-slot mouth & 6.00x2.00 mm cavity; use M3/M4 narrow drop-in T-nuts (<=5.8 mm wide).",
        dfm_note: "8x sharp 90-deg undercut shoulders at (+-3, +-7) and diamond bore vertices; add R0.3-R0.5 mm relief fillets for production extrusion.",
    }
}

fn push_arc(pts: &mut Vec<[f64; 2]>, cx: f64, cy: f64, r: f64, a0_deg: f64, a1_deg: f64, segs: usize) {
    let n = segs.max(2);
    for i in 1..=n {
        let t = (i as f64) / (n as f64);
        let a = (a0_deg + (a1_deg - a0_deg) * t) * PI / 180.0;
        pts.push([cx + r * a.cos(), cy + r * a.sin()]);
    }
}

/// Generates the exact counter-clockwise outer boundary of Frame1-S1 in mm.
pub fn profile_outer_polygon(arc_segs: usize) -> Vec<[f64; 2]> {
    let mut side = Vec::with_capacity(16 + 3 * arc_segs);
    side.push([2.0, 10.0]);
    side.push([2.0, 7.0]);
    side.push([3.0, 7.0]);
    side.push([3.0, 6.0]);
    push_arc(&mut side, 2.0, 6.0, 1.0, 0.0, -90.0, arc_segs);
    side.push([-2.0, 5.0]);
    push_arc(&mut side, -2.0, 6.0, 1.0, -90.0, -180.0, arc_segs);
    side.push([-3.0, 7.0]);
    side.push([-2.0, 7.0]);
    side.push([-2.0, 10.0]);
    side.push([-5.0, 10.0]);
    push_arc(&mut side, -5.0, 5.0, 5.0, 90.0, 180.0, arc_segs * 2);

    let mut poly = Vec::with_capacity(side.len() * 4);
    for q in 0..4 {
        for &[x, y] in &side {
            let p = match q {
                0 => [x, y],
                1 => [-y, x],
                2 => [-x, -y],
                _ => [y, -x],
            };
            poly.push(p);
        }
    }
    poly
}

/// Generates the clockwise inner 45-deg diamond bore polygon in mm (for hole extrusion).
pub fn profile_bore_polygon_cw() -> Vec<[f64; 2]> {
    vec![
        [0.0, BORE_VERTEX_MM],
        [BORE_VERTEX_MM, 0.0],
        [0.0, -BORE_VERTEX_MM],
        [-BORE_VERTEX_MM, 0.0],
    ]
}

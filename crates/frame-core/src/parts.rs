use crate::mesh::{
    box_mesh, circle_polygon, diamond_polygon, extrude_polygon_with_holes, rect_polygon_ccw,
    rounded_rect_polygon_ccw, Mesh,
};
use crate::profile;
use serde::{Deserialize, Serialize};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartId {
    ProfileBeam,
    #[serde(rename = "corner_l_90")]
    CornerL90,
    #[serde(rename = "corner_cube_3way")]
    CornerCube3Way,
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
            "joiner_inline_t" => Some(Self::JoinerInlineT),
            "tnut_narrow" => Some(Self::TnutNarrow),
            "end_cap" => Some(Self::EndCap),
            "mounting_foot" => Some(Self::MountingFoot),
            _ => None,
        }
    }

    pub fn all() -> [PartId; 7] {
        [
            PartId::ProfileBeam,
            PartId::CornerL90,
            PartId::CornerCube3Way,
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
            clearance_mm: 0.15,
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
            supports_length: true,
            supports_clearance: false,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 200.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::CornerL90,
            name: "2-Way 90-deg L-Corner Gusset",
            category: "Corner Connector",
            summary: "38x38x18 mm 90-deg corner bracket with 4.00 mm T-slot anti-twist ribs and gusset web.",
            step_file: "corner_l_90.step",
            mating_interface: "2x orthogonal 4.00 mm T-slots (M3/M4 bolts)",
            supports_length: false,
            supports_clearance: true,
            supports_thread: true,
            supports_variant: false,
            default_params: PartParams { length_mm: 38.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::CornerCube3Way,
            name: "3-Way XYZ Keyed Cube Corner",
            category: "Corner Connector",
            summary: "20x20x20 mm R5-matched cube hub with 3 orthogonal 45-deg diamond tenons that key into the center bore.",
            step_file: "corner_cube_3way.step",
            mating_interface: "3x orthogonal 4.002 mm 45-deg diamond bores",
            supports_length: false,
            supports_clearance: true,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 20.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::JoinerInlineT,
            name: "Inline & 3-Way T-Slot Joiner",
            category: "Splice / Tee Connector",
            summary: "Internal T-slot tongue coupler (5.85x1.85 mm flange) in straight inline or 3-way T-junction configurations.",
            step_file: "joiner_inline_t.step",
            mating_interface: "6.00x2.00 mm T-slot cavity + 4.00 mm mouth",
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
            summary: "Custom narrow T-nut sized specifically for Frame1-S1's 6.00x2.00 mm cavity (standard 2020 M5 T-nuts do not fit).",
            step_file: "tnut_narrow.step",
            mating_interface: "6.00x2.00 mm T-slot undercut cavity (M3/M4 bore)",
            supports_length: true,
            supports_clearance: true,
            supports_thread: true,
            supports_variant: false,
            default_params: PartParams { length_mm: 10.0, thread: "M3".to_string(), ..Default::default() },
        },
        CatalogEntry {
            id: PartId::EndCap,
            name: "Flush Profile End Cap",
            category: "Finishing & Protection",
            summary: "20x20 mm R5-matched flush cap with keyed 45-deg diamond bore plug and 4x slot retention tabs.",
            step_file: "end_cap.step",
            mating_interface: "4.002 mm diamond bore + 4x 4.00 mm T-slot mouths",
            supports_length: false,
            supports_clearance: true,
            supports_thread: false,
            supports_variant: false,
            default_params: PartParams { length_mm: 11.0, ..Default::default() },
        },
        CatalogEntry {
            id: PartId::MountingFoot,
            name: "44x44 Base Mounting Foot",
            category: "Base & Anchoring",
            summary: "Rounded 44x44x5 mm anchor plate with 4x M5 bolt holes, 20x20 R5 socket collar, and keyed diamond alignment post.",
            step_file: "mounting_foot.step",
            mating_interface: "4x M5 floor/bench bolts + Frame1-S1 diamond bore",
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
        2.1 // M4 close clearance / tap pilot
    } else {
        1.6 // M3 close clearance / tap pilot
    }
}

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
            let arm = 38.0;
            let width = 18.0;
            let thick = 4.5;
            let hole_r = thread_hole_radius(&params.thread);
            let mut m = Mesh::new();
            // Horizontal leg along +X (with hole near x=26)
            let leg_x = rect_polygon_ccw(arm * 0.5, 0.0, arm, width);
            let h_x = circle_polygon(26.0, 0.0, hole_r, 16, true);
            m.merge(&extrude_polygon_with_holes(&leg_x, &[h_x], 0.0, thick));

            // Vertical leg along +Z (built in XY then rotated -90 around Y so +X->+Z)
            let leg_z_2d = rect_polygon_ccw(arm * 0.5, 0.0, arm, width);
            let h_z = circle_polygon(26.0, 0.0, hole_r, 16, true);
            let leg_z = extrude_polygon_with_holes(&leg_z_2d, &[h_z], 0.0, thick)
                .rotate_xyz(0.0, -FRAC_PI_2, 0.0)
                .translate(thick, 0.0, 0.0);
            m.merge(&leg_z);

            // Triangular gusset ribs on +/-Y sides
            let gusset_tri = vec![[thick, thick], [30.0, thick], [thick, 30.0]];
            let gusset_rib = extrude_polygon_with_holes(&gusset_tri, &[], -1.75, 1.75)
                .rotate_xyz(FRAC_PI_2, 0.0, 0.0);
            m.merge(&gusset_rib.translate(0.0, 6.2, 0.0));
            m.merge(&gusset_rib.translate(0.0, -6.2, 0.0));

            // 4.00 mm T-slot indexing tongues on bottom (-Z) and back (-X)
            let rib_w = (profile::SLOT_MOUTH_MM - cl).max(2.8);
            m.merge(&box_mesh(22.0, 0.0, -1.2, 24.0, rib_w, 2.4));
            m.merge(&box_mesh(-1.2, 0.0, 22.0, 2.4, rib_w, 24.0));
            m
        }
        PartId::CornerCube3Way => {
            let mut m = Mesh::new();
            let hub_outer = rounded_rect_polygon_ccw(0.0, 0.0, 20.0, 20.0, 5.0, 8);
            m.merge(&extrude_polygon_with_holes(&hub_outer, &[], -10.0, 10.0));

            let across = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.2);
            let stub_poly = diamond_polygon(across, false);
            let stub_z = extrude_polygon_with_holes(&stub_poly, &[], 10.0, 20.0);
            m.merge(&stub_z); // +Z tenon
            m.merge(&stub_z.rotate_xyz(0.0, FRAC_PI_2, 0.0)); // +X tenon
            m.merge(&stub_z.rotate_xyz(-FRAC_PI_2, 0.0, 0.0)); // +Y tenon
            m
        }
        PartId::JoinerInlineT => {
            let len = params.length_mm.clamp(24.0, 120.0);
            let flange_w = (profile::SLOT_CAVITY_W_MM - cl).max(4.8);
            let flange_t = (profile::SLOT_CAVITY_D_MM - cl).max(1.4);
            let neck_w = (profile::SLOT_MOUTH_MM - cl).max(3.0);
            let hole_r = thread_hole_radius(&params.thread);
            let mut m = Mesh::new();

            // Main inline flange bar along X
            let bar_poly = rect_polygon_ccw(0.0, 0.0, len, flange_w);
            let h1 = circle_polygon(-len * 0.28, 0.0, hole_r, 14, true);
            let h2 = circle_polygon(len * 0.28, 0.0, hole_r, 14, true);
            m.merge(&extrude_polygon_with_holes(&bar_poly, &[h1, h2], 0.0, flange_t));

            // Main neck rail seating in 4.00 mm slot mouth
            let neck_poly = rect_polygon_ccw(0.0, 0.0, len, neck_w);
            let h1n = circle_polygon(-len * 0.28, 0.0, hole_r, 14, true);
            let h2n = circle_polygon(len * 0.28, 0.0, hole_r, 14, true);
            m.merge(&extrude_polygon_with_holes(&neck_poly, &[h1n, h2n], flange_t, flange_t + 2.6));

            if params.variant == "t_3way" {
                let stem_len = len * 0.55;
                let stem_flange = rect_polygon_ccw(0.0, stem_len * 0.5 + flange_w * 0.2, flange_w, stem_len);
                let hs = circle_polygon(0.0, stem_len * 0.65, hole_r, 14, true);
                m.merge(&extrude_polygon_with_holes(&stem_flange, &[hs], 0.0, flange_t));

                let stem_neck = rect_polygon_ccw(0.0, stem_len * 0.5 + flange_w * 0.2, neck_w, stem_len);
                let hsn = circle_polygon(0.0, stem_len * 0.65, hole_r, 14, true);
                m.merge(&extrude_polygon_with_holes(&stem_neck, &[hsn], flange_t, flange_t + 2.6));
            }
            m
        }
        PartId::TnutNarrow => {
            let len = params.length_mm.clamp(6.0, 30.0);
            let flange_w = (profile::SLOT_CAVITY_W_MM - cl).max(4.8);
            let flange_t = (profile::SLOT_CAVITY_D_MM - cl).max(1.4);
            let neck_w = (profile::SLOT_MOUTH_MM - cl).max(3.0);
            let neck_len = (len * 0.68).max(4.5);
            let hole_r = thread_hole_radius(&params.thread);
            let mut m = Mesh::new();

            let flange = rounded_rect_polygon_ccw(0.0, 0.0, len, flange_w, 0.5, 4);
            let hole = circle_polygon(0.0, 0.0, hole_r, 18, true);
            m.merge(&extrude_polygon_with_holes(&flange, &[hole.clone()], 0.0, flange_t));

            let neck = rect_polygon_ccw(0.0, 0.0, neck_len, neck_w);
            m.merge(&extrude_polygon_with_holes(&neck, &[hole], flange_t, flange_t + 2.6));
            m
        }
        PartId::EndCap => {
            let mut m = Mesh::new();
            let cap_outer = rounded_rect_polygon_ccw(0.0, 0.0, 20.0, 20.0, 5.0, 8);
            m.merge(&extrude_polygon_with_holes(&cap_outer, &[], 0.0, 3.0));

            let across = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.2);
            let plug = diamond_polygon(across, false);
            m.merge(&extrude_polygon_with_holes(&plug, &[], -8.0, 0.0));

            let tab_w = (profile::SLOT_MOUTH_MM - cl).max(2.8);
            for (tx, ty, sx, sy) in [
                (7.4, 0.0, 2.2, tab_w),
                (-7.4, 0.0, 2.2, tab_w),
                (0.0, 7.4, tab_w, 2.2),
                (0.0, -7.4, tab_w, 2.2),
            ] {
                m.merge(&box_mesh(tx, ty, -3.0, sx, sy, 6.0));
            }
            m
        }
        PartId::MountingFoot => {
            let mut m = Mesh::new();
            let base = rounded_rect_polygon_ccw(0.0, 0.0, 44.0, 44.0, 6.0, 8);
            let holes = vec![
                circle_polygon(15.0, 15.0, 2.75, 16, true),
                circle_polygon(-15.0, 15.0, 2.75, 16, true),
                circle_polygon(-15.0, -15.0, 2.75, 16, true),
                circle_polygon(15.0, -15.0, 2.75, 16, true),
            ];
            m.merge(&extrude_polygon_with_holes(&base, &holes, 0.0, 5.0));

            let collar = rounded_rect_polygon_ccw(0.0, 0.0, 20.0, 20.0, 5.0, 8);
            m.merge(&extrude_polygon_with_holes(&collar, &[], 5.0, 11.0));

            let across = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.2);
            let post = diamond_polygon(across, false);
            m.merge(&extrude_polygon_with_holes(&post, &[], 11.0, 21.0));
            m
        }
    }
}

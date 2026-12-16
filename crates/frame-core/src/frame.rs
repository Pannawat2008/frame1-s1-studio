use crate::fdm::{audit_mesh_for_fdm, FdmPrintAudit, FdmSettings};
use crate::mechanics::{self, BeamAnalysis, MaterialId, SupportCondition};
use crate::mesh::Mesh;
use crate::parts::{audit_part_fdm, generate_part_mesh, generate_print_ready_mesh, PartId, PartParams};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FramePreset {
    BoxEnclosure,
    OpenWorkbench,
    PortalGantry,
    EquipmentRack,
    LFrame,
    Custom,
}

impl Default for FramePreset {
    fn default() -> Self {
        Self::BoxEnclosure
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CornerStyle {
    Cube3Way,
    BracketL90,
}

impl Default for CornerStyle {
    fn default() -> Self {
        Self::Cube3Way
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SideSpec {
    pub enabled: bool,
    pub intermediate_rails: u8,
    pub gussets: bool,
}

impl Default for SideSpec {
    fn default() -> Self {
        Self {
            enabled: true,
            intermediate_rails: 0,
            gussets: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SixSideConfig {
    pub bottom: SideSpec,
    pub top: SideSpec,
    pub front: SideSpec,
    pub back: SideSpec,
    pub left: SideSpec,
    pub right: SideSpec,
}

impl Default for SixSideConfig {
    fn default() -> Self {
        Self {
            bottom: SideSpec::default(),
            top: SideSpec::default(),
            front: SideSpec::default(),
            back: SideSpec::default(),
            left: SideSpec::default(),
            right: SideSpec::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FrameConfig {
    pub preset: FramePreset,
    pub width_x_mm: f64,
    pub depth_y_mm: f64,
    pub height_z_mm: f64,
    pub corner_style: CornerStyle,
    pub material: MaterialId,
    pub design_load_n: f64,
    pub clearance_mm: f64,
    pub thread: String,
    pub include_feet: bool,
    pub include_end_caps: bool,
    pub sides: SixSideConfig,
}

impl Default for FrameConfig {
    fn default() -> Self {
        Self {
            preset: FramePreset::BoxEnclosure,
            width_x_mm: 400.0,
            depth_y_mm: 320.0,
            height_z_mm: 360.0,
            corner_style: CornerStyle::Cube3Way,
            material: MaterialId::Al6063T5,
            design_load_n: 150.0,
            clearance_mm: 0.20,
            thread: "M3".to_string(),
            include_feet: true,
            include_end_caps: true,
            sides: SixSideConfig::default(),
        }
    }
}

impl FrameConfig {
    pub fn from_preset(preset: FramePreset) -> Self {
        let mut cfg = Self {
            preset,
            ..Default::default()
        };
        match preset {
            FramePreset::BoxEnclosure => {}
            FramePreset::OpenWorkbench => {
                cfg.width_x_mm = 600.0;
                cfg.depth_y_mm = 400.0;
                cfg.height_z_mm = 450.0;
                cfg.sides.top.enabled = false;
                cfg.sides.front.enabled = false;
                cfg.sides.bottom.intermediate_rails = 1;
                cfg.sides.back.gussets = true;
            }
            FramePreset::PortalGantry => {
                cfg.width_x_mm = 520.0;
                cfg.depth_y_mm = 420.0;
                cfg.height_z_mm = 380.0;
                cfg.sides.front.enabled = false;
                cfg.sides.back.enabled = false;
                cfg.sides.top.intermediate_rails = 1;
                cfg.sides.left.gussets = true;
                cfg.sides.right.gussets = true;
            }
            FramePreset::EquipmentRack => {
                cfg.width_x_mm = 340.0;
                cfg.depth_y_mm = 300.0;
                cfg.height_z_mm = 520.0;
                cfg.sides.left.intermediate_rails = 2;
                cfg.sides.right.intermediate_rails = 2;
                cfg.sides.back.intermediate_rails = 1;
            }
            FramePreset::LFrame => {
                cfg.width_x_mm = 360.0;
                cfg.depth_y_mm = 300.0;
                cfg.height_z_mm = 340.0;
                cfg.sides.top.enabled = false;
                cfg.sides.front.enabled = false;
                cfg.sides.left.enabled = false;
                cfg.sides.right.enabled = false;
                cfg.sides.back.gussets = true;
            }
            FramePreset::Custom => {}
        }
        cfg
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartInstance {
    pub id: String,
    pub part_id: PartId,
    pub mesh_key: String,
    pub role: String,
    pub side: String,
    pub length_mm: f64,
    pub position: [f64; 3],
    pub rotation_rad: [f64; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CutListItem {
    pub label: String,
    pub length_mm: f64,
    pub quantity: usize,
    pub total_length_mm: f64,
    pub unit_mass_kg: f64,
    pub subtotal_mass_kg: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomItem {
    pub part_code: String,
    pub name: String,
    pub category: String,
    pub spec: String,
    pub quantity: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameFdmSummary {
    pub connector_parts_count: usize,
    pub connector_filament_g: f64,
    pub connector_filament_m: f64,
    pub connector_print_min: f64,
    pub beams_filament_g: f64,
    pub support_waste_g: f64,
    pub all_connectors_support_free: bool,
    pub slicer_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameAssembly {
    pub config: FrameConfig,
    pub instances: Vec<PartInstance>,
    pub meshes: HashMap<String, Mesh>,
    pub cut_list: Vec<CutListItem>,
    pub bom: Vec<BomItem>,
    pub total_beam_length_m: f64,
    pub total_beam_mass_kg: f64,
    pub estimated_total_mass_kg: f64,
    pub governing_beam_analysis: BeamAnalysis,
    pub fdm_summary: FrameFdmSummary,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct GridPt(u8, u8, u8);

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct EdgeKey(GridPt, GridPt);

fn edge_key(a: GridPt, b: GridPt) -> EdgeKey {
    if a <= b { EdgeKey(a, b) } else { EdgeKey(b, a) }
}

pub fn build_frame(raw_cfg: &FrameConfig) -> FrameAssembly {
    let mut cfg = raw_cfg.clone();
    cfg.width_x_mm = cfg.width_x_mm.clamp(120.0, 2000.0);
    cfg.depth_y_mm = cfg.depth_y_mm.clamp(120.0, 2000.0);
    cfg.height_z_mm = cfg.height_z_mm.clamp(120.0, 2000.0);
    cfg.clearance_mm = cfg.clearance_mm.clamp(0.05, 0.40);

    let x_lo = 10.0;
    let x_hi = cfg.width_x_mm - 10.0;
    let y_lo = 10.0;
    let y_hi = cfg.depth_y_mm - 10.0;
    let z_lo = 10.0;
    let z_hi = cfg.height_z_mm - 10.0;

    let gx = |ix: u8| if ix == 0 { x_lo } else { x_hi };
    let gy = |iy: u8| if iy == 0 { y_lo } else { y_hi };
    let gz = |iz: u8| if iz == 0 { z_lo } else { z_hi };

    let mut edges: BTreeMap<EdgeKey, &'static str> = BTreeMap::new();
    let mut add_edge = |a: GridPt, b: GridPt, side: &'static str| {
        edges.entry(edge_key(a, b)).or_insert(side);
    };

    if cfg.sides.bottom.enabled {
        add_edge(GridPt(0, 0, 0), GridPt(1, 0, 0), "bottom");
        add_edge(GridPt(0, 1, 0), GridPt(1, 1, 0), "bottom");
        add_edge(GridPt(0, 0, 0), GridPt(0, 1, 0), "bottom");
        add_edge(GridPt(1, 0, 0), GridPt(1, 1, 0), "bottom");
    }
    if cfg.sides.top.enabled {
        add_edge(GridPt(0, 0, 1), GridPt(1, 0, 1), "top");
        add_edge(GridPt(0, 1, 1), GridPt(1, 1, 1), "top");
        add_edge(GridPt(0, 0, 1), GridPt(0, 1, 1), "top");
        add_edge(GridPt(1, 0, 1), GridPt(1, 1, 1), "top");
    }
    if cfg.sides.front.enabled {
        add_edge(GridPt(0, 0, 0), GridPt(1, 0, 0), "front");
        add_edge(GridPt(0, 0, 1), GridPt(1, 0, 1), "front");
        add_edge(GridPt(0, 0, 0), GridPt(0, 0, 1), "front");
        add_edge(GridPt(1, 0, 0), GridPt(1, 0, 1), "front");
    }
    if cfg.sides.back.enabled {
        add_edge(GridPt(0, 1, 0), GridPt(1, 1, 0), "back");
        add_edge(GridPt(0, 1, 1), GridPt(1, 1, 1), "back");
        add_edge(GridPt(0, 1, 0), GridPt(0, 1, 1), "back");
        add_edge(GridPt(1, 1, 0), GridPt(1, 1, 1), "back");
    }
    if cfg.sides.left.enabled {
        add_edge(GridPt(0, 0, 0), GridPt(0, 1, 0), "left");
        add_edge(GridPt(0, 0, 1), GridPt(0, 1, 1), "left");
        add_edge(GridPt(0, 0, 0), GridPt(0, 0, 1), "left");
        add_edge(GridPt(0, 1, 0), GridPt(0, 1, 1), "left");
    }
    if cfg.sides.right.enabled {
        add_edge(GridPt(1, 0, 0), GridPt(1, 1, 0), "right");
        add_edge(GridPt(1, 0, 1), GridPt(1, 1, 1), "right");
        add_edge(GridPt(1, 0, 0), GridPt(1, 0, 1), "right");
        add_edge(GridPt(1, 1, 0), GridPt(1, 1, 1), "right");
    }

    let mut instances = Vec::new();
    let mut meshes: HashMap<String, Mesh> = HashMap::new();
    let mut active_corners: HashSet<GridPt> = HashSet::new();
    let mut corner_degree: HashMap<GridPt, usize> = HashMap::new();
    let mut cut_counts: BTreeMap<(&'static str, i64), usize> = BTreeMap::new();
    let mut idx_seq = 0usize;

    let mut ensure_mesh = |key: String, part_id: PartId, params: PartParams| -> String {
        meshes
            .entry(key.clone())
            .or_insert_with(|| generate_part_mesh(part_id, &params));
        key
    };

    // Perimeter beams
    for (EdgeKey(a, b), side) in &edges {
        active_corners.insert(*a);
        active_corners.insert(*b);
        *corner_degree.entry(*a).or_insert(0) += 1;
        *corner_degree.entry(*b).or_insert(0) += 1;

        let pa = [gx(a.0), gy(a.1), gz(a.2)];
        let pb = [gx(b.0), gy(b.1), gz(b.2)];
        let center = [
            0.5 * (pa[0] + pb[0]),
            0.5 * (pa[1] + pb[1]),
            0.5 * (pa[2] + pb[2]),
        ];

        let (axis_label, rot, len_mm) = if a.0 != b.0 {
            ("X-Axis Rail", [0.0, FRAC_PI_2, 0.0], cfg.width_x_mm - 40.0)
        } else if a.1 != b.1 {
            ("Y-Axis Rail", [FRAC_PI_2, 0.0, 0.0], cfg.depth_y_mm - 40.0)
        } else {
            let z_len = if cfg.corner_style == CornerStyle::Cube3Way {
                cfg.height_z_mm - 40.0
            } else {
                cfg.height_z_mm
            };
            ("Z-Axis Post", [0.0, 0.0, 0.0], z_len)
        };

        let key = ensure_mesh(
            format!("profile_beam:{:.1}", len_mm),
            PartId::ProfileBeam,
            PartParams {
                length_mm: len_mm,
                ..Default::default()
            },
        );
        idx_seq += 1;
        instances.push(PartInstance {
            id: format!("beam_{}", idx_seq),
            part_id: PartId::ProfileBeam,
            mesh_key: key,
            role: axis_label.to_string(),
            side: (*side).to_string(),
            length_mm: len_mm,
            position: center,
            rotation_rad: rot,
        });
        *cut_counts
            .entry((axis_label, (len_mm * 10.0).round() as i64))
            .or_insert(0) += 1;
    }

    // Intermediate cross-rails on each enabled side
    let mut joiner_count = 0usize;
    let mut add_cross_rails = |side_name: &str, spec: &SideSpec| {
        if !spec.enabled || spec.intermediate_rails == 0 {
            return;
        }
        let n = spec.intermediate_rails.min(4) as usize;
        for i in 1..=n {
            let frac = i as f64 / (n + 1) as f64;
            let (pos, rot, len_mm) = match side_name {
                "bottom" => (
                    [x_lo + frac * (x_hi - x_lo), 0.5 * (y_lo + y_hi), z_lo],
                    [FRAC_PI_2, 0.0, 0.0],
                    cfg.depth_y_mm - 40.0,
                ),
                "top" => (
                    [x_lo + frac * (x_hi - x_lo), 0.5 * (y_lo + y_hi), z_hi],
                    [FRAC_PI_2, 0.0, 0.0],
                    cfg.depth_y_mm - 40.0,
                ),
                "front" => (
                    [0.5 * (x_lo + x_hi), y_lo, z_lo + frac * (z_hi - z_lo)],
                    [0.0, FRAC_PI_2, 0.0],
                    cfg.width_x_mm - 40.0,
                ),
                "back" => (
                    [0.5 * (x_lo + x_hi), y_hi, z_lo + frac * (z_hi - z_lo)],
                    [0.0, FRAC_PI_2, 0.0],
                    cfg.width_x_mm - 40.0,
                ),
                "left" => (
                    [x_lo, 0.5 * (y_lo + y_hi), z_lo + frac * (z_hi - z_lo)],
                    [FRAC_PI_2, 0.0, 0.0],
                    cfg.depth_y_mm - 40.0,
                ),
                _ => (
                    [x_hi, 0.5 * (y_lo + y_hi), z_lo + frac * (z_hi - z_lo)],
                    [FRAC_PI_2, 0.0, 0.0],
                    cfg.depth_y_mm - 40.0,
                ),
            };
            let key = ensure_mesh(
                format!("profile_beam:{:.1}", len_mm),
                PartId::ProfileBeam,
                PartParams {
                    length_mm: len_mm,
                    ..Default::default()
                },
            );
            idx_seq += 1;
            instances.push(PartInstance {
                id: format!("cross_{}", idx_seq),
                part_id: PartId::ProfileBeam,
                mesh_key: key,
                role: "Cross-Brace Rail".to_string(),
                side: side_name.to_string(),
                length_mm: len_mm,
                position: pos,
                rotation_rad: rot,
            });
            *cut_counts
                .entry(("Cross-Brace Rail", (len_mm * 10.0).round() as i64))
                .or_insert(0) += 1;
            joiner_count += 2;
        }
    };

    add_cross_rails("bottom", &cfg.sides.bottom);
    add_cross_rails("top", &cfg.sides.top);
    add_cross_rails("front", &cfg.sides.front);
    add_cross_rails("back", &cfg.sides.back);
    add_cross_rails("left", &cfg.sides.left);
    add_cross_rails("right", &cfg.sides.right);

    // Corner connectors (3-Way Keyed Cubes or 2-Way L-Brackets)
    let mut cube_count = 0usize;
    let mut bracket_count = 0usize;

    if cfg.corner_style == CornerStyle::Cube3Way {
        let cube_key = ensure_mesh(
            "corner_cube_3way".to_string(),
            PartId::CornerCube3Way,
            PartParams {
                clearance_mm: cfg.clearance_mm,
                ..Default::default()
            },
        );
        for c in &active_corners {
            let rx = 0.0;
            let ry = if c.0 == 1 { FRAC_PI_2 } else { 0.0 };
            let rz = match (c.0, c.1, c.2) {
                (0, 0, 0) => 0.0,
                (1, 0, 0) => FRAC_PI_2,
                (1, 1, 0) => std::f64::consts::PI,
                (0, 1, 0) => -FRAC_PI_2,
                (0, 0, 1) => 0.0,
                (1, 0, 1) => FRAC_PI_2,
                (1, 1, 1) => std::f64::consts::PI,
                _ => -FRAC_PI_2,
            };
            let _ = ry;
            let flip_x = if c.2 == 1 { std::f64::consts::PI } else { 0.0 };
            idx_seq += 1;
            instances.push(PartInstance {
                id: format!("cube_{}", idx_seq),
                part_id: PartId::CornerCube3Way,
                mesh_key: cube_key.clone(),
                role: "3-Way Cube Corner".to_string(),
                side: if c.2 == 0 { "bottom" } else { "top" }.to_string(),
                length_mm: 20.0,
                position: [gx(c.0), gy(c.1), gz(c.2)],
                rotation_rad: [rx + flip_x, 0.0, rz],
            });
            cube_count += 1;
        }
    } else {
        let br_key = ensure_mesh(
            "corner_l_90".to_string(),
            PartId::CornerL90,
            PartParams {
                clearance_mm: cfg.clearance_mm,
                thread: cfg.thread.clone(),
                ..Default::default()
            },
        );
        for c in &active_corners {
            let deg = corner_degree.get(c).copied().unwrap_or(1);
            let n_brackets = deg.saturating_sub(1).max(1);
            for b_i in 0..n_brackets {
                let off_x = if c.0 == 0 { 10.0 } else { -10.0 };
                let off_y = if c.1 == 0 { 10.0 } else { -10.0 };
                let off_z = if c.2 == 0 { 10.0 } else { -10.0 };
                let rot = if b_i == 0 {
                    [0.0, if c.0 == 1 { std::f64::consts::PI } else { 0.0 }, if c.1 == 1 { FRAC_PI_2 } else { 0.0 }]
                } else {
                    [FRAC_PI_2, 0.0, if c.0 == 1 { std::f64::consts::PI } else { 0.0 }]
                };
                idx_seq += 1;
                instances.push(PartInstance {
                    id: format!("bracket_{}", idx_seq),
                    part_id: PartId::CornerL90,
                    mesh_key: br_key.clone(),
                    role: "90-deg L-Bracket".to_string(),
                    side: if c.2 == 0 { "bottom" } else { "top" }.to_string(),
                    length_mm: 38.0,
                    position: [gx(c.0) + off_x * 0.5, gy(c.1) + off_y * 0.5, gz(c.2) + off_z * 0.5],
                    rotation_rad: rot,
                });
                bracket_count += 1;
            }
        }
    }

    // Extra gusset brackets on sides where gussets = true
    let gusset_sides = [
        ("bottom", &cfg.sides.bottom),
        ("top", &cfg.sides.top),
        ("front", &cfg.sides.front),
        ("back", &cfg.sides.back),
        ("left", &cfg.sides.left),
        ("right", &cfg.sides.right),
    ];
    for (sname, spec) in gusset_sides {
        if spec.enabled && spec.gussets {
            let br_key = ensure_mesh(
                "corner_l_90".to_string(),
                PartId::CornerL90,
                PartParams {
                    clearance_mm: cfg.clearance_mm,
                    thread: cfg.thread.clone(),
                    ..Default::default()
                },
            );
            let pos = match sname {
                "bottom" => [x_lo + 10.0, y_lo + 10.0, z_lo + 10.0],
                "top" => [x_lo + 10.0, y_lo + 10.0, z_hi - 10.0],
                "front" => [x_lo + 10.0, y_lo + 10.0, z_lo + 20.0],
                "back" => [x_lo + 10.0, y_hi - 10.0, z_lo + 20.0],
                "left" => [x_lo + 10.0, y_lo + 10.0, z_hi - 20.0],
                _ => [x_hi - 10.0, y_lo + 10.0, z_hi - 20.0],
            };
            idx_seq += 1;
            instances.push(PartInstance {
                id: format!("gusset_{}", idx_seq),
                part_id: PartId::CornerL90,
                mesh_key: br_key,
                role: "Side Gusset Bracket".to_string(),
                side: sname.to_string(),
                length_mm: 38.0,
                position: pos,
                rotation_rad: [0.0, 0.0, 0.0],
            });
            bracket_count += 4;
        }
    }

    // Mounting feet on active bottom corners
    let mut foot_count = 0usize;
    if cfg.include_feet {
        let foot_key = ensure_mesh(
            "mounting_foot".to_string(),
            PartId::MountingFoot,
            PartParams {
                clearance_mm: cfg.clearance_mm,
                ..Default::default()
            },
        );
        for c in active_corners.iter().filter(|c| c.2 == 0) {
            idx_seq += 1;
            instances.push(PartInstance {
                id: format!("foot_{}", idx_seq),
                part_id: PartId::MountingFoot,
                mesh_key: foot_key.clone(),
                role: "Base Mounting Foot".to_string(),
                side: "bottom".to_string(),
                length_mm: 20.0,
                position: [gx(c.0), gy(c.1), -5.0],
                rotation_rad: [0.0, 0.0, 0.0],
            });
            foot_count += 1;
        }
    }

    // Flush end caps on exposed top beam ends when top rails are omitted
    let mut cap_count = 0usize;
    if cfg.include_end_caps && cfg.corner_style == CornerStyle::BracketL90 {
        let cap_key = ensure_mesh(
            "end_cap".to_string(),
            PartId::EndCap,
            PartParams {
                clearance_mm: cfg.clearance_mm,
                ..Default::default()
            },
        );
        for c in active_corners.iter().filter(|c| c.2 == 1 && corner_degree.get(c).copied().unwrap_or(0) == 1) {
            idx_seq += 1;
            instances.push(PartInstance {
                id: format!("cap_{}", idx_seq),
                part_id: PartId::EndCap,
                mesh_key: cap_key.clone(),
                role: "Flush End Cap".to_string(),
                side: "top".to_string(),
                length_mm: 11.0,
                position: [gx(c.0), gy(c.1), cfg.height_z_mm],
                rotation_rad: [0.0, 0.0, 0.0],
            });
            cap_count += 1;
        }
    }

    // Build Cut-List & BOM
    let linear_mass_kg_m = mechanics::material_spec(cfg.material).density_kg_m3
        * (crate::profile::AREA_MM2 * 1e-6);

    let mut cut_list = Vec::new();
    let mut total_beam_length_mm = 0.0;
    for ((label, len_tenths), qty) in cut_counts {
        let len_mm = len_tenths as f64 / 10.0;
        let tot_mm = len_mm * qty as f64;
        let unit_mass = linear_mass_kg_m * (len_mm * 1e-3);
        let sub_mass = unit_mass * qty as f64;
        total_beam_length_mm += tot_mm;
        cut_list.push(CutListItem {
            label: label.to_string(),
            length_mm: len_mm,
            quantity: qty,
            total_length_mm: tot_mm,
            unit_mass_kg: unit_mass,
            subtotal_mass_kg: sub_mass,
        });
    }

    let total_beam_length_m = total_beam_length_mm * 1e-3;
    let total_beam_mass_kg = total_beam_length_m * linear_mass_kg_m;

    let tnut_qty = bracket_count * 2 + joiner_count * 2;
    let mut bom = Vec::new();
    for c in &cut_list {
        bom.push(BomItem {
            part_code: "FS1-BEAM".to_string(),
            name: format!("Frame1-S1 Profile ({})", c.label),
            category: "Extrusion".to_string(),
            spec: format!("{:.1} mm cut ({})", c.length_mm, mechanics::material_spec(cfg.material).label),
            quantity: c.quantity,
        });
    }
    if cube_count > 0 {
        bom.push(BomItem {
            part_code: "FS1-CUBE-3W".to_string(),
            name: "3-Way XYZ Hollow Diamond Hub".to_string(),
            category: "Connector".to_string(),
            spec: format!("20x20x20 R5 hollow sockets (zero-support, cl={:.2}mm)", cfg.clearance_mm),
            quantity: cube_count,
        });
        bom.push(BomItem {
            part_code: "FS1-PIN-4X4".to_string(),
            name: "Keyed 4x4 Diamond Coupling Pin".to_string(),
            category: "Connector".to_string(),
            spec: format!("22.0 mm flat-printed key pin (3 per corner hub, cl={:.2}mm)", cfg.clearance_mm),
            quantity: cube_count * 3,
        });
    }
    if bracket_count > 0 {
        bom.push(BomItem {
            part_code: "FS1-L90".to_string(),
            name: "2-Way 90-deg L-Corner Gusset".to_string(),
            category: "Connector".to_string(),
            spec: format!("38x38x18 mm, {} clearance", cfg.thread),
            quantity: bracket_count,
        });
    }
    if joiner_count > 0 {
        bom.push(BomItem {
            part_code: "FS1-TEE-3W".to_string(),
            name: "3-Way / Inline T-Slot Joiner".to_string(),
            category: "Connector".to_string(),
            spec: format!("Narrow 5.85x1.85 mm tongue ({})", cfg.thread),
            quantity: joiner_count,
        });
    }
    if tnut_qty > 0 {
        bom.push(BomItem {
            part_code: format!("FS1-TNUT-{}", cfg.thread),
            name: format!("{} Narrow Drop-In T-Nut", cfg.thread),
            category: "Fastener".to_string(),
            spec: "5.85x1.85 mm flange for Frame1-S1 4mm slot".to_string(),
            quantity: tnut_qty,
        });
        bom.push(BomItem {
            part_code: format!("ISO4762-{}x8", cfg.thread),
            name: format!("{} x 8 mm Socket Head Cap Screw", cfg.thread),
            category: "Fastener".to_string(),
            spec: "Stainless A2-70 / Grade 12.9".to_string(),
            quantity: tnut_qty,
        });
    }
    if foot_count > 0 {
        bom.push(BomItem {
            part_code: "FS1-FOOT-44".to_string(),
            name: "44x44 Base Mounting Foot".to_string(),
            category: "Mounting".to_string(),
            spec: "4x M5 anchor holes + 45-deg diamond boss".to_string(),
            quantity: foot_count,
        });
    }
    if cap_count > 0 {
        bom.push(BomItem {
            part_code: "FS1-CAP-20".to_string(),
            name: "Flush Profile End Cap".to_string(),
            category: "Finishing".to_string(),
            spec: "20x20 R5 + 4x4 diamond plug".to_string(),
            quantity: cap_count,
        });
    }

    let pin_count = cube_count * 3;
    let hardware_mass_kg = (cube_count as f64) * 0.008
        + (pin_count as f64) * 0.0004
        + (bracket_count as f64) * 0.011
        + (joiner_count as f64) * 0.004
        + (tnut_qty as f64) * 0.0005
        + (foot_count as f64) * 0.014
        + (cap_count as f64) * 0.002;

    // Zero-support FDM filament summary (PETG 20% infill, 3 walls, 0.4 mm nozzle)
    let fdm_cfg = FdmSettings::default();
    let cl_params = PartParams {
        clearance_mm: cfg.clearance_mm,
        thread: cfg.thread.clone(),
        ..Default::default()
    };
    let a_cube = audit_part_fdm(PartId::CornerCube3Way, &cl_params, &fdm_cfg);
    let a_pin = audit_part_fdm(PartId::DiamondKeyPin, &cl_params, &fdm_cfg);
    let a_br = audit_part_fdm(PartId::CornerL90, &cl_params, &fdm_cfg);
    let a_join = audit_part_fdm(PartId::JoinerInlineT, &cl_params, &fdm_cfg);
    let a_tnut = audit_part_fdm(PartId::TnutNarrow, &cl_params, &fdm_cfg);
    let a_foot = audit_part_fdm(PartId::MountingFoot, &cl_params, &fdm_cfg);
    let a_cap = audit_part_fdm(PartId::EndCap, &cl_params, &fdm_cfg);

    let connector_parts_count =
        cube_count + pin_count + bracket_count + joiner_count + tnut_qty + foot_count + cap_count;
    let connector_filament_g = (cube_count as f64) * a_cube.filament_mass_g
        + (pin_count as f64) * a_pin.filament_mass_g
        + (bracket_count as f64) * a_br.filament_mass_g
        + (joiner_count as f64) * a_join.filament_mass_g
        + (tnut_qty as f64) * a_tnut.filament_mass_g
        + (foot_count as f64) * a_foot.filament_mass_g
        + (cap_count as f64) * a_cap.filament_mass_g;
    let connector_filament_m = (cube_count as f64) * a_cube.filament_length_m
        + (pin_count as f64) * a_pin.filament_length_m
        + (bracket_count as f64) * a_br.filament_length_m
        + (joiner_count as f64) * a_join.filament_length_m
        + (tnut_qty as f64) * a_tnut.filament_length_m
        + (foot_count as f64) * a_foot.filament_length_m
        + (cap_count as f64) * a_cap.filament_length_m;
    let connector_print_min = (cube_count as f64) * a_cube.estimated_print_min
        + (pin_count as f64) * a_pin.estimated_print_min
        + (bracket_count as f64) * a_br.estimated_print_min
        + (joiner_count as f64) * a_join.estimated_print_min
        + (tnut_qty as f64) * a_tnut.estimated_print_min
        + (foot_count as f64) * a_foot.estimated_print_min
        + (cap_count as f64) * a_cap.estimated_print_min;

    // If beams themselves are also 3D printed (20% infill + 4 walls PETG)
    let beam_ref_100 = audit_part_fdm(
        PartId::ProfileBeam,
        &PartParams {
            length_mm: 100.0,
            ..Default::default()
        },
        &fdm_cfg,
    );
    let beams_filament_g = beam_ref_100.filament_mass_g * (total_beam_length_m * 10.0);

    let all_connectors_support_free = a_cube.support_free
        && a_pin.support_free
        && a_br.support_free
        && a_join.support_free
        && a_tnut.support_free
        && a_foot.support_free
        && a_cap.support_free;

    let fdm_summary = FrameFdmSummary {
        connector_parts_count,
        connector_filament_g,
        connector_filament_m,
        connector_print_min,
        beams_filament_g,
        support_waste_g: 0.0,
        all_connectors_support_free,
        slicer_note: "All connectors sit flat on Z=0 with max overhang <= 45 deg (Supports: OFF, 0.4 mm nozzle, 3 walls, 20% gyroid).".to_string(),
    };

    let max_span_mm = (cfg.width_x_mm - 40.0)
        .max(cfg.depth_y_mm - 40.0)
        .max(100.0);
    let governing_beam_analysis = mechanics::analyze_beam(
        max_span_mm,
        cfg.design_load_n,
        cfg.material,
        SupportCondition::SimplySupported,
    );

    FrameAssembly {
        config: cfg,
        instances,
        meshes,
        cut_list,
        bom,
        total_beam_length_m,
        total_beam_mass_kg,
        estimated_total_mass_kg: total_beam_mass_kg + hardware_mass_kg,
        governing_beam_analysis,
        fdm_summary,
    }
}

/// Packs every connector, diamond key pin, T-nut, foot, and end cap needed by `config` flat on Z=0.
pub fn build_connector_print_plate_mesh(config: &FrameConfig) -> (Mesh, FdmPrintAudit) {
    let asm = build_frame(config);
    let cl_params = PartParams {
        clearance_mm: asm.config.clearance_mm,
        thread: asm.config.thread.clone(),
        ..Default::default()
    };

    let mut queue: Vec<Mesh> = Vec::new();
    for item in &asm.bom {
        let maybe_mesh = match item.part_code.as_str() {
            "FS1-CUBE-3W" => Some(generate_print_ready_mesh(PartId::CornerCube3Way, &cl_params)),
            "FS1-PIN-4X4" => Some(generate_print_ready_mesh(
                PartId::DiamondKeyPin,
                &PartParams {
                    length_mm: 22.0,
                    ..cl_params.clone()
                },
            )),
            "FS1-L90" => Some(generate_print_ready_mesh(PartId::CornerL90, &cl_params)),
            "FS1-TEE-3W" => Some(generate_print_ready_mesh(
                PartId::JoinerInlineT,
                &PartParams {
                    length_mm: 48.0,
                    variant: "t_3way".to_string(),
                    ..cl_params.clone()
                },
            )),
            c if c.starts_with("FS1-TNUT-") => Some(generate_print_ready_mesh(
                PartId::TnutNarrow,
                &PartParams {
                    length_mm: 10.0,
                    ..cl_params.clone()
                },
            )),
            "FS1-FOOT-44" => Some(generate_print_ready_mesh(PartId::MountingFoot, &cl_params)),
            "FS1-CAP-20" => Some(generate_print_ready_mesh(PartId::EndCap, &cl_params)),
            _ => None,
        };
        if let Some(m) = maybe_mesh {
            let base = m.place_on_build_plate();
            for _ in 0..item.quantity {
                queue.push(base.clone());
            }
        }
    }

    let mut plate = Mesh::new();
    let max_row_w = 210.0f64;
    let gap = 5.0f64;
    let mut cursor_x = 0.0f64;
    let mut cursor_y = 0.0f64;
    let mut row_h = 0.0f64;

    for m in queue {
        let (bb_min, bb_max) = m.bounding_box();
        let sx = (bb_max[0] - bb_min[0]) as f64;
        let sy = (bb_max[1] - bb_min[1]) as f64;
        if cursor_x > 0.0 && cursor_x + sx > max_row_w {
            cursor_x = 0.0;
            cursor_y += row_h + gap;
            row_h = 0.0;
        }
        let placed = m.translate(
            cursor_x - bb_min[0] as f64,
            cursor_y - bb_min[1] as f64,
            -(bb_min[2] as f64),
        );
        plate.merge(&placed);
        cursor_x += sx + gap;
        row_h = row_h.max(sy);
    }

    let audit = audit_mesh_for_fdm(
        &plate,
        &FdmSettings::default(),
        "Auto-packed build plate at Z=0 (supports OFF)",
        "Slice entire connector plate with Supports OFF, 0.4 mm nozzle, 3 walls, 20% gyroid infill.",
    );
    (plate, audit)
}

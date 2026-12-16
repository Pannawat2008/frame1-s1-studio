use crate::mesh::Mesh;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FdmSettings {
    pub nozzle_mm: f64,
    pub layer_height_mm: f64,
    pub wall_loops: u8,
    pub infill_pct: f64,
    pub material_density_g_cm3: f64,
    pub filament_dia_mm: f64,
    pub cost_per_kg_usd: f64,
}

impl Default for FdmSettings {
    fn default() -> Self {
        Self {
            nozzle_mm: 0.4,
            layer_height_mm: 0.2,
            wall_loops: 3,
            infill_pct: 20.0,
            material_density_g_cm3: 1.27, // PETG default
            filament_dia_mm: 1.75,
            cost_per_kg_usd: 22.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdmPrintAudit {
    pub support_free: bool,
    pub max_overhang_deg: f64,
    pub unsupported_overhang_area_mm2: f64,
    pub bed_contact_area_mm2: f64,
    pub solid_volume_mm3: f64,
    pub surface_area_mm2: f64,
    pub effective_filament_volume_mm3: f64,
    pub filament_mass_g: f64,
    pub filament_length_m: f64,
    pub estimated_print_min: f64,
    pub support_waste_g: f64,
    pub estimated_cost_usd: f64,
    pub orientation_note: String,
    pub slicer_tip: String,
}

/// Audits a build-plate-placed mesh (`z_min = 0`) for zero-support FDM overhang compliance and filament usage.
pub fn audit_mesh_for_fdm(
    raw_mesh: &Mesh,
    settings: &FdmSettings,
    orientation_note: &str,
    slicer_tip: &str,
) -> FdmPrintAudit {
    let mesh = raw_mesh.place_on_build_plate();
    let solid_volume_mm3 = mesh.signed_volume().abs();
    let surface_area_mm2 = mesh.surface_area();

    let mut max_overhang_deg = 0.0f64;
    let mut unsupported_overhang_area_mm2 = 0.0f64;
    let mut bed_contact_area_mm2 = 0.0f64;

    let get_v = |idx: u32| -> [f64; 3] {
        let k = (idx as usize) * 3;
        [
            mesh.positions[k] as f64,
            mesh.positions[k + 1] as f64,
            mesh.positions[k + 2] as f64,
        ]
    };

    for tri in mesh.indices.chunks_exact(3) {
        let a = get_v(tri[0]);
        let b = get_v(tri[1]);
        let c = get_v(tri[2]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cx = u[1] * v[2] - u[2] * v[1];
        let cy = u[2] * v[0] - u[0] * v[2];
        let cz = u[0] * v[1] - u[1] * v[0];
        let area2 = (cx * cx + cy * cy + cz * cz).sqrt();
        if area2 < 1e-10 {
            continue;
        }
        let area = 0.5 * area2;
        let nz = cz / area2;
        let min_z = a[2].min(b[2]).min(c[2]);
        let max_z = a[2].max(b[2]).max(c[2]);

        if max_z <= 0.25 && nz < -0.95 {
            bed_contact_area_mm2 += area;
        } else if min_z > 0.25 && nz < -0.005 {
            // Overhang angle measured from vertical: 0 deg = vertical wall, 45 deg = 45-deg slope, 90 deg = horizontal ceiling
            let deg = (-nz).clamp(0.0, 1.0).asin().to_degrees();
            if deg > max_overhang_deg {
                max_overhang_deg = deg;
            }
            if deg > 46.0 {
                unsupported_overhang_area_mm2 += area;
            }
        }
    }

    let shell_thickness_mm = (settings.wall_loops.max(1) as f64) * settings.nozzle_mm.clamp(0.2, 1.0);
    let infill_frac = (settings.infill_pct.clamp(5.0, 100.0)) / 100.0;
    let shell_vol = (surface_area_mm2 * shell_thickness_mm * 0.85).min(solid_volume_mm3);
    let core_vol = (solid_volume_mm3 - shell_vol).max(0.0);
    let effective_filament_volume_mm3 = shell_vol + core_vol * infill_frac;

    let filament_mass_g = (effective_filament_volume_mm3 * 1e-3) * settings.material_density_g_cm3;
    let fil_r = settings.filament_dia_mm.max(1.0) * 0.5;
    let fil_area_mm2 = PI * fil_r * fil_r;
    let filament_length_m = (effective_filament_volume_mm3 / fil_area_mm2) * 1e-3;

    // Conservative 7.5 cm^3/hr (125 mm^3/min -> ~2.5 g/hr? Wait: 6 mm^3/s volumetric flow at ~50% duty = 180 mm^3/s? No, ~3.5 mm^3/s effective = 210 mm^3/min? Wait: 1000 mm^3 = 1 cm^3 takes ~1.8 min at 0.2 mm layer)
    let estimated_print_min = (effective_filament_volume_mm3 / 520.0).max(1.5);
    let support_free = unsupported_overhang_area_mm2 <= 0.5;
    let support_waste_g = if support_free { 0.0 } else { filament_mass_g * 0.25 };
    let estimated_cost_usd = ((filament_mass_g + support_waste_g) / 1000.0) * settings.cost_per_kg_usd;

    FdmPrintAudit {
        support_free,
        max_overhang_deg,
        unsupported_overhang_area_mm2,
        bed_contact_area_mm2,
        solid_volume_mm3,
        surface_area_mm2,
        effective_filament_volume_mm3,
        filament_mass_g,
        filament_length_m,
        estimated_print_min,
        support_waste_g,
        estimated_cost_usd,
        orientation_note: orientation_note.to_string(),
        slicer_tip: slicer_tip.to_string(),
    }
}

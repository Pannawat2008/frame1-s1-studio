pub mod export;
pub mod frame;
pub mod mechanics;
pub mod mesh;
pub mod parts;
pub mod profile;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{build_frame, FrameConfig, FramePreset};
    use crate::mechanics::{analyze_beam, MaterialId, SupportCondition};
    use crate::parts::{catalog, generate_part_mesh, PartId, PartParams};

    #[test]
    fn profile_polygon_is_closed_and_matches_occt_area() {
        let outer = profile::profile_outer_polygon(24);
        let bore = profile::profile_bore_polygon_cw();
        let mesh = mesh::extrude_polygon_with_holes(&outer, &[bore], 0.0, 10.0);
        assert!(mesh.triangle_count() > 200);
        assert!(mesh.is_watertight_manifold(), "Profile beam mesh must be watertight manifold");
        let vol = mesh.signed_volume();
        assert!(
            (vol - 2682.388).abs() < 8.0,
            "10mm slice volume {vol} should closely match OCCT 2682.388 mm^3"
        );
    }

    #[test]
    fn all_seven_parts_generate_nonempty_positive_volume_stls() {
        let cat = catalog();
        assert_eq!(cat.len(), 7);
        for id in PartId::all() {
            let serialized = serde_json::to_string(&id).unwrap();
            assert_eq!(serialized, format!("\"{}\"", id.as_str()));
            assert_eq!(PartId::from_str_id(id.as_str()), Some(id));
            let params = PartParams::default();
            let m = generate_part_mesh(id, &params);
            assert!(m.triangle_count() > 10, "{:?} has too few triangles", id);
            assert!(m.signed_volume() > 50.0, "{:?} volume must be positive", id);
            let stl = export::mesh_to_binary_stl(&m);
            assert_eq!(stl.len(), 84 + m.triangle_count() * 50);
            let svg = export::part_to_blueprint_svg(id, &params);
            assert!(svg.contains("<svg") && svg.contains("</svg>"));
        }
    }

    #[test]
    fn dxf_export_matches_exact_entity_counts() {
        let dxf = export::profile_to_dxf_r12();
        let line_count = dxf.lines().filter(|&l| l == "LINE").count();
        let arc_count = dxf.lines().filter(|&l| l == "ARC").count();
        assert_eq!(line_count, 42, "Expected 40 profile lines + 2 centerlines");
        assert_eq!(arc_count, 12, "Expected 4 R5 arcs + 8 R1 arcs");
        assert!(dxf.trim_end().ends_with("EOF"));
    }

    #[test]
    fn mechanics_matches_spec_sheet_cantilever_baseline() {
        let res = analyze_beam(500.0, 100.0, MaterialId::Al6063T5, SupportCondition::Cantilever);
        assert!((res.max_deflection_mm - 6.794).abs() < 0.01);
        assert!((res.max_bending_stress_mpa - 56.17).abs() < 0.05);
        assert!((res.linear_mass_kg_m - 0.7242).abs() < 0.001);
    }

    #[test]
    fn all_frame_presets_produce_valid_bom_and_stl() {
        for preset in [
            FramePreset::BoxEnclosure,
            FramePreset::OpenWorkbench,
            FramePreset::PortalGantry,
            FramePreset::EquipmentRack,
            FramePreset::LFrame,
        ] {
            let cfg = FrameConfig::from_preset(preset);
            let asm = build_frame(&cfg);
            assert!(!asm.instances.is_empty());
            assert!(!asm.cut_list.is_empty());
            assert!(!asm.bom.is_empty());
            assert!(asm.total_beam_length_m > 0.5);
            let csv = export::bom_to_csv(&asm);
            assert!(csv.contains("Part Code,Name,Category"));
            let stl = export::frame_to_binary_stl(&cfg);
            assert!(stl.len() > 84);
        }
    }
}

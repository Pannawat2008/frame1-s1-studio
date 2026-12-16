use crate::frame::{build_connector_print_plate_mesh, build_frame, FrameAssembly, FrameConfig};
use crate::mesh::Mesh;
use crate::parts::{PartId, PartParams};
use crate::profile;

/// Serializes any triangle Mesh into a standard little-endian binary STL buffer.
pub fn mesh_to_binary_stl(mesh: &Mesh) -> Vec<u8> {
    let tri_count = mesh.triangle_count() as u32;
    let mut buf = Vec::with_capacity(84 + (tri_count as usize) * 50);
    let mut header = [0u8; 80];
    let title = b"Frame1-S1 Studio Binary STL (units: mm, Rust frame-core)";
    let n = title.len().min(80);
    header[..n].copy_from_slice(&title[..n]);
    buf.extend_from_slice(&header);
    buf.extend_from_slice(&tri_count.to_le_bytes());

    let get_v = |idx: u32| -> [f32; 3] {
        let k = (idx as usize) * 3;
        [mesh.positions[k], mesh.positions[k + 1], mesh.positions[k + 2]]
    };

    for tri in mesh.indices.chunks_exact(3) {
        let a = get_v(tri[0]);
        let b = get_v(tri[1]);
        let c = get_v(tri[2]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let nx = u[1] * v[2] - u[2] * v[1];
        let ny = u[2] * v[0] - u[0] * v[2];
        let nz = u[0] * v[1] - u[1] * v[0];
        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-12);
        for val in [nx / len, ny / len, nz / len] {
            buf.extend_from_slice(&val.to_le_bytes());
        }
        for pt in [a, b, c] {
            for coord in pt {
                buf.extend_from_slice(&coord.to_le_bytes());
            }
        }
        buf.extend_from_slice(&0u16.to_le_bytes());
    }
    buf
}

/// Merges every positioned beam & connector in a FrameConfig into one binary STL assembly.
pub fn frame_to_binary_stl(config: &FrameConfig) -> Vec<u8> {
    let asm = build_frame(config);
    let mut merged = Mesh::new();
    for inst in &asm.instances {
        if let Some(m) = asm.meshes.get(&inst.mesh_key) {
            let transformed = m
                .rotate_xyz(inst.rotation_rad[0], inst.rotation_rad[1], inst.rotation_rad[2])
                .translate(inst.position[0], inst.position[1], inst.position[2]);
            merged.merge(&transformed);
        }
    }
    mesh_to_binary_stl(&merged)
}

/// Packs all connectors, key pins, T-nuts, feet, and caps for `config` flat on Z=0 into one print-plate binary STL.
pub fn frame_connector_plate_stl(config: &FrameConfig) -> Vec<u8> {
    let (plate, _) = build_connector_print_plate_mesh(config);
    mesh_to_binary_stl(&plate)
}

/// Exports 1:1 CAD-ready ASCII R12 DXF of the exact Frame1-S1 cross-section (40 lines + 12 arcs + 2 centerlines).
pub fn profile_to_dxf_r12() -> String {
    let mut d = String::from(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n2\n\
         0\nLTYPE\n2\nCONTINUOUS\n70\n0\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n\
         0\nLTYPE\n2\nCENTER\n70\n0\n3\nCenter\n72\n65\n73\n4\n40\n10.0\n49\n5.0\n49\n-1.5\n49\n2.0\n49\n-1.5\n\
         0\nENDTAB\n0\nTABLE\n2\nLAYER\n70\n2\n\
         0\nLAYER\n2\nPROFILE\n70\n0\n62\n7\n6\nCONTINUOUS\n\
         0\nLAYER\n2\nCENTER\n70\n0\n62\n1\n6\nCENTER\n\
         0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n",
    );

    let rot_pt = |x: f64, y: f64, q: usize| -> (f64, f64) {
        match q {
            0 => (x, y),
            1 => (-y, x),
            2 => (-x, -y),
            _ => (y, -x),
        }
    };

    // 9 straight segments per side * 4 sides = 36 outer lines + 4 bore lines = 40 PROFILE lines
    let side_lines = [
        ((5.0, 10.0), (2.0, 10.0)),
        ((2.0, 10.0), (2.0, 7.0)),
        ((2.0, 7.0), (3.0, 7.0)),
        ((3.0, 7.0), (3.0, 6.0)),
        ((2.0, 5.0), (-2.0, 5.0)),
        ((-3.0, 6.0), (-3.0, 7.0)),
        ((-3.0, 7.0), (-2.0, 7.0)),
        ((-2.0, 7.0), (-2.0, 10.0)),
        ((-2.0, 10.0), (-5.0, 10.0)),
    ];

    for q in 0..4 {
        for &((x1, y1), (x2, y2)) in &side_lines {
            let (rx1, ry1) = rot_pt(x1, y1, q);
            let (rx2, ry2) = rot_pt(x2, y2, q);
            d.push_str(&format!(
                "0\nLINE\n8\nPROFILE\n10\n{rx1:.6}\n20\n{ry1:.6}\n30\n0.0\n11\n{rx2:.6}\n21\n{ry2:.6}\n31\n0.0\n"
            ));
        }
        // 3 CCW arcs per quadrant * 4 = 12 arcs
        let q_deg = (q as f64) * 90.0;
        let arcs = [
            (2.0, 6.0, 1.0, (270.0 + q_deg) % 360.0, (360.0 + q_deg) % 360.0),
            (-2.0, 6.0, 1.0, (180.0 + q_deg) % 360.0, (270.0 + q_deg) % 360.0),
            (-5.0, 5.0, 5.0, (90.0 + q_deg) % 360.0, (180.0 + q_deg) % 360.0),
        ];
        for (cx, cy, r, a0, a1) in arcs {
            let (rcx, rcy) = rot_pt(cx, cy, q);
            let ea = if a1 == 0.0 { 360.0 } else { a1 };
            d.push_str(&format!(
                "0\nARC\n8\nPROFILE\n10\n{rcx:.6}\n20\n{rcy:.6}\n30\n0.0\n40\n{r:.6}\n50\n{a0:.6}\n51\n{ea:.6}\n"
            ));
        }
    }

    // 4 inner diamond bore lines
    let bv = profile::BORE_VERTEX_MM;
    let bore_edges = [
        ((0.0, bv), (bv, 0.0)),
        ((bv, 0.0), (0.0, -bv)),
        ((0.0, -bv), (-bv, 0.0)),
        ((-bv, 0.0), (0.0, bv)),
    ];
    for ((x1, y1), (x2, y2)) in bore_edges {
        d.push_str(&format!(
            "0\nLINE\n8\nPROFILE\n10\n{x1:.6}\n20\n{y1:.6}\n30\n0.0\n11\n{x2:.6}\n21\n{y2:.6}\n31\n0.0\n"
        ));
    }

    // 2 orthogonal centerlines
    for (x1, y1, x2, y2) in [(-12.0, 0.0, 12.0, 0.0), (0.0, -12.0, 0.0, 12.0)] {
        d.push_str(&format!(
            "0\nLINE\n8\nCENTER\n10\n{x1:.6}\n20\n{y1:.6}\n30\n0.0\n11\n{x2:.6}\n21\n{y2:.6}\n31\n0.0\n"
        ));
    }

    d.push_str("0\nENDSEC\n0\nEOF\n");
    d
}

/// Generates a clean parametric 2D engineering SVG drawing for any configured Frame1-S1 modular part.
pub fn part_to_blueprint_svg(part_id: PartId, params: &PartParams) -> String {
    let cl = params.clearance_mm;
    let (title, dim_rows, geom_svg) = match part_id {
        PartId::ProfileBeam => {
            let len = params.length_mm.clamp(5.0, 3000.0);
            let outer = profile::profile_outer_polygon(6);
            let bore = profile::profile_bore_polygon_cw();
            let scale = 9.0;
            let cx = 220.0;
            let cy = 220.0;
            let mut path = String::new();
            for (i, &[x, y]) in outer.iter().enumerate() {
                path.push_str(&format!(
                    "{} {:.2} {:.2} ",
                    if i == 0 { "M" } else { "L" },
                    cx + x * scale,
                    cy - y * scale
                ));
            }
            path.push_str("Z ");
            for (i, &[x, y]) in bore.iter().enumerate() {
                path.push_str(&format!(
                    "{} {:.2} {:.2} ",
                    if i == 0 { "M" } else { "L" },
                    cx + x * scale,
                    cy - y * scale
                ));
            }
            path.push('Z');
            let g = format!(
                r##"<path d="{path}" fill="#E6F2F8" fill-rule="evenodd" stroke="#0F172A" stroke-width="2"/>
                   <rect x="440" y="130" width="220" height="180" fill="#E6F2F8" stroke="#0F172A" stroke-width="2"/>
                   <line x1="440" y1="175" x2="660" y2="175" stroke="#0F172A" stroke-width="1.3"/>
                   <line x1="440" y1="202" x2="660" y2="202" stroke="#0F172A" stroke-width="1.3"/>
                   <line x1="440" y1="238" x2="660" y2="238" stroke="#0F172A" stroke-width="1.3"/>
                   <line x1="440" y1="265" x2="660" y2="265" stroke="#0F172A" stroke-width="1.3"/>
                   <text x="550" y="112" text-anchor="middle" font-size="14" font-weight="700" fill="#1D4ED8">L = {len:.1} mm</text>
                   <text x="220" y="96" text-anchor="middle" font-size="14" font-weight="700" fill="#1D4ED8">20.00 x 20.00 mm (R5.0)</text>
                   <text x="220" y="346" text-anchor="middle" font-size="12" fill="#1D4ED8">SLOT: 4.00 MOUTH / 6.00x2.00 CAVITY | BORE: 4.002 SQ</text>"##
            );
            (
                format!("FRAME1-S1 PROFILE BEAM (L = {:.1} mm)", len),
                vec![
                    format!("Envelope: 20.00 x 20.00 x {:.1} mm", len),
                    "Section: A = 268.24 mm^2 | Ixx = 8,901.75 mm^4".to_string(),
                    "Mating: 4x 4.00 mm T-Slots + 4.002 mm 45-deg Bore".to_string(),
                ],
                g,
            )
        }
        PartId::CornerCube3Way => {
            let sock = profile::BORE_ACROSS_FLATS_MM + (cl * 0.35).clamp(0.04, 0.14);
            let g = format!(
                r##"<rect x="170" y="150" width="140" height="140" rx="35" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <polygon points="240,192 268,220 240,248 212,220" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.8"/>
                   <polygon points="310,192 310,248 282,220" fill="#DCEAF5" stroke="#0F172A" stroke-width="1.5" stroke-dasharray="5,3"/>
                   <text x="240" y="328" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">20.00 x 20.00 x 20.00 mm HOLLOW HUB (R5.0)</text>
                   <text x="360" y="224" text-anchor="start" font-size="13" font-weight="700" fill="#1D4ED8">3x 45-DEG DIAMOND SOCKETS: {sock:.2} mm (ZERO SUPPORTS)</text>"##
            );
            (
                "3-WAY XYZ HOLLOW DIAMOND HUB (ZERO-SUPPORT FDM)".to_string(),
                vec![
                    "Hub: 20.00 x 20.00 x 20.00 mm (R5.00), flat on Z=0".to_string(),
                    format!("3x Orthogonal 45-deg Diamond Sockets: {sock:.2} mm (max overhang 45 deg)"),
                    "Mates with 3x Keyed 4x4 Diamond Coupling Pins (~38% less filament)".to_string(),
                ],
                g,
            )
        }
        PartId::DiamondKeyPin => {
            let side = (profile::BORE_ACROSS_FLATS_MM - cl).max(3.1);
            let len = params.length_mm.clamp(12.0, 60.0);
            let g = format!(
                r##"<polygon points="150,200 164,186 436,186 450,200 450,240 436,254 164,254 150,240" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <rect x="520" y="186" width="68" height="68" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <text x="300" y="298" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">FLAT ON BED: {len:.1} mm LENGTH | {side:.2} x {side:.2} mm SECTION</text>"##
            );
            (
                format!("KEYED 4x4 DIAMOND COUPLING PIN (L = {len:.1} mm)"),
                vec![
                    format!("Cross-Section: {side:.2} x {side:.2} mm (0.55 mm lead-in chamfers)"),
                    format!("Length: {len:.1} mm | Print flat on Z=0 for longitudinal strength"),
                    "Zero supports (0-deg walls), ~0.4 g PETG/PLA filament".to_string(),
                ],
                g,
            )
        }
        PartId::TnutNarrow => {
            let len = params.length_mm.clamp(6.0, 30.0);
            let fw = profile::SLOT_CAVITY_W_MM - cl;
            let ft = profile::SLOT_CAVITY_D_MM - cl;
            let nw = profile::SLOT_MOUTH_MM - cl;
            let g = format!(
                r##"<rect x="180" y="210" width="180" height="50" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <rect x="220" y="140" width="100" height="70" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <line x1="255" y1="140" x2="255" y2="260" stroke="#475569" stroke-dasharray="5,4" stroke-width="1.4"/>
                   <line x1="285" y1="140" x2="285" y2="260" stroke="#475569" stroke-dasharray="5,4" stroke-width="1.4"/>
                   <text x="270" y="122" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">NECK: {nw:.2} mm | THREAD: {}</text>
                   <text x="270" y="295" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">FLANGE: {fw:.2} x {ft:.2} mm | LENGTH: {len:.1} mm</text>"##,
                params.thread
            );
            (
                format!("{} NARROW DROP-IN T-NUT", params.thread),
                vec![
                    format!("Flange: {fw:.2} x {ft:.2} mm (fits 6.00 x 2.00 mm cavity)"),
                    format!("Neck: {nw:.2} mm (fits 4.00 mm slot mouth)"),
                    format!("Bore: {} centered | Length: {len:.1} mm", params.thread),
                ],
                g,
            )
        }
        PartId::CornerL90 => {
            let rib = profile::SLOT_MOUTH_MM - cl;
            let g = format!(
                r##"<polygon points="180,100 225,100 225,245 380,245 380,290 180,290" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <polygon points="225,130 340,245 225,245" fill="#DCEAF5" stroke="#0F172A" stroke-width="1.6"/>
                   <text x="280" y="330" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">38.0 x 38.0 x 18.0 mm | {rib:.2} mm T-SLOT RIBS | {}</text>"##,
                params.thread
            );
            (
                "2-WAY 90-DEG L-CORNER GUSSET".to_string(),
                vec![
                    "Arms: 38.0 x 38.0 x 18.0 mm".to_string(),
                    format!("Anti-Twist Slot Rib: {rib:.2} mm"),
                    format!("Fastener Holes: {} clearance", params.thread),
                ],
                g,
            )
        }
        PartId::JoinerInlineT => {
            let len = params.length_mm.clamp(24.0, 120.0);
            let fw = profile::SLOT_CAVITY_W_MM - cl;
            let nw = profile::SLOT_MOUTH_MM - cl;
            let g = format!(
                r##"<rect x="140" y="170" width="320" height="80" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <circle cx="210" cy="210" r="14" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.6"/>
                   <circle cx="390" cy="210" r="14" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.6"/>
                   <text x="300" y="300" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">VARIANT: {} | L = {len:.1} mm | FLANGE {fw:.2} / NECK {nw:.2} mm</text>"##,
                params.variant.to_uppercase()
            );
            (
                format!("INLINE / 3-WAY T-JOINER ({})", params.variant),
                vec![
                    format!("Overall Length: {len:.1} mm"),
                    format!("Tongue Flange: {fw:.2} mm | Neck: {nw:.2} mm"),
                    format!("Set Screw Holes: {}", params.thread),
                ],
                g,
            )
        }
        PartId::EndCap => {
            let across = profile::BORE_ACROSS_FLATS_MM - cl;
            let g = format!(
                r##"<rect x="190" y="130" width="160" height="160" rx="40" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <polygon points="270,175 305,210 270,245 235,210" fill="#CBD5E1" stroke="#0F172A" stroke-width="1.8" stroke-dasharray="6,4"/>
                   <text x="270" y="330" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">20.00 x 20.00 mm (R5.0) | PLUG: {across:.2} mm SQ</text>"##
            );
            (
                "FLUSH PROFILE END CAP".to_string(),
                vec![
                    "Cap Face: 20.00 x 20.00 x 3.00 mm (R5.0)".to_string(),
                    format!("Keyed Diamond Plug: {across:.2} mm x 8.0 mm"),
                    "4x T-Slot Alignment Tabs".to_string(),
                ],
                g,
            )
        }
        PartId::MountingFoot => {
            let across = profile::BORE_ACROSS_FLATS_MM - cl;
            let g = format!(
                r##"<rect x="170" y="110" width="220" height="220" rx="30" fill="#E6F2F8" stroke="#0F172A" stroke-width="2.2"/>
                   <rect x="230" y="170" width="100" height="100" rx="25" fill="#DCEAF5" stroke="#0F172A" stroke-width="1.8"/>
                   <polygon points="280,196 304,220 280,244 256,220" fill="#CBD5E1" stroke="#0F172A" stroke-width="1.6"/>
                   <circle cx="205" cy="145" r="12" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.6"/>
                   <circle cx="355" cy="145" r="12" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.6"/>
                   <circle cx="205" cy="295" r="12" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.6"/>
                   <circle cx="355" cy="295" r="12" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.6"/>
                   <text x="280" y="362" text-anchor="middle" font-size="13" font-weight="700" fill="#1D4ED8">44.0 x 44.0 x 5.0 mm BASE | 4x M5 HOLES | {across:.2} mm BOSS</text>"##
            );
            (
                "44x44 BASE MOUNTING FOOT".to_string(),
                vec![
                    "Base Flange: 44.0 x 44.0 x 5.0 mm (4x M5 on 30x30 mm pattern)".to_string(),
                    "Socket Collar: 20.0 x 20.0 x 6.0 mm (R5.0)".to_string(),
                    format!("Diamond Alignment Post: {across:.2} mm x 10.0 mm"),
                ],
                g,
            )
        }
    };

    let notes_svg = dim_rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            format!(
                r##"<text x="48" y="{}" font-size="11.5" fill="#0F172A">{}</text>"##,
                404 + i * 18,
                row
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="840" height="480" viewBox="0 0 840 480" font-family="Arial, Helvetica, sans-serif">
  <rect x="0" y="0" width="840" height="480" fill="#FAFCFF"/>
  <rect x="14" y="14" width="812" height="452" fill="none" stroke="#0F172A" stroke-width="2"/>
  <text x="36" y="46" font-size="16" font-weight="700" fill="#0F172A">{title}</text>
  <text x="804" y="46" text-anchor="end" font-size="11" fill="#64748B">UNITS: mm | TOL: ISO 2768-mK | FRAME1-S1 SYSTEM</text>
  <line x1="14" y1="60" x2="826" y2="60" stroke="#CBD5E1" stroke-width="1"/>
  {geom_svg}
  <rect x="34" y="376" width="772" height="76" fill="#FFFFFF" stroke="#0F172A" stroke-width="1.2"/>
  {notes_svg}
</svg>"##
    )
}

pub fn bom_to_csv(asm: &FrameAssembly) -> String {
    let mut csv = String::from("Part Code,Name,Category,Specification,Quantity\n");
    for item in &asm.bom {
        csv.push_str(&format!(
            "\"{}\",\"{}\",\"{}\",\"{}\",{}\n",
            item.part_code.replace('"', "\"\""),
            item.name.replace('"', "\"\""),
            item.category.replace('"', "\"\""),
            item.spec.replace('"', "\"\""),
            item.quantity
        ));
    }
    csv
}

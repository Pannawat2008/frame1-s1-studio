import React from "react";
import { AlertTriangle, Download, FileCode2, Server } from "lucide-react";
import { CatalogBundle, exportProfileDxfText, triggerDownload } from "../engine/cadEngine";

interface BlueprintDocsProps {
  catalog: CatalogBundle;
  axumConnected: boolean;
}

export const BlueprintDocs: React.FC<BlueprintDocsProps> = ({ catalog, axumConnected }) => {
  const p = catalog.profile;
  const blueprintSvgUrl = `${import.meta.env.BASE_URL}docs/Frame1-S1_blueprint.svg`;
  const masterStepUrl = `${import.meta.env.BASE_URL}cad/step/Frame1-S1.step`;

  const handleDxf = async () => {
    const dxf = await exportProfileDxfText();
    triggerDownload(dxf, "Frame1-S1_flat.dxf", "application/dxf");
  };

  return (
    <div className="docs-scroll">
      <div className="warning-banner">
        <AlertTriangle size={15} style={{ verticalAlign: "-3px", marginRight: 6 }} />
        <strong>Engineering Compatibility & DFM Notes:</strong> {p.hardware_note} {p.dfm_note}
      </div>

      <div className="section-card">
        <div className="section-title">
          <span>Frame1-S1 2D Flat Dimensioned Blueprint (Third-Angle, Scale 5:1, ISO A4)</span>
          <div style={{ display: "flex", gap: 8 }}>
            <a className="btn btn-chip" href={blueprintSvgUrl} download="Frame1-S1_blueprint.svg">
              <Download size={13} /> SVG
            </a>
            <button className="btn btn-chip" onClick={handleDxf}>
              <Download size={13} /> DXF (1:1)
            </button>
            <a className="btn btn-chip" href={masterStepUrl} download="Frame1-S1.step">
              <FileCode2 size={13} /> Master STEP
            </a>
          </div>
        </div>
        <div className="blueprint-frame">
          <img src={blueprintSvgUrl} alt="Frame1-S1 2D Flat Dimensioned Blueprint" />
        </div>
      </div>

      <div className="btn-grid">
        <div className="section-card">
          <div className="section-title">
            <span>OCCT 8.0.1 Verified Profile Metrology</span>
          </div>
          <table className="data-table">
            <tbody>
              <tr>
                <td>Outer Envelope / Corner Radius</td>
                <td style={{ fontWeight: 700 }}>
                  {p.width_mm.toFixed(2)} × {p.width_mm.toFixed(2)} mm (R{p.outer_corner_r_mm.toFixed(2)})
                </td>
              </tr>
              <tr>
                <td>T-Slot Mouth / Lip Depth</td>
                <td style={{ fontWeight: 700 }}>
                  {p.slot_mouth_mm.toFixed(2)} mm / {p.slot_lip_depth_mm.toFixed(2)} mm
                </td>
              </tr>
              <tr>
                <td>T-Slot Cavity / Root Fillet</td>
                <td style={{ fontWeight: 700 }}>
                  {p.slot_cavity_w_mm.toFixed(2)} × {p.slot_cavity_d_mm.toFixed(2)} mm (R
                  {p.slot_fillet_r_mm.toFixed(2)})
                </td>
              </tr>
              <tr>
                <td>45° Diamond Bore / Min Web</td>
                <td style={{ fontWeight: 700 }}>
                  {p.bore_across_flats_mm.toFixed(3)} mm flats / {p.min_web_mm.toFixed(3)} mm web
                </td>
              </tr>
              <tr>
                <td>Cross-Section Area / Ixx = Iyy</td>
                <td style={{ fontWeight: 700 }}>
                  {p.area_mm2.toFixed(2)} mm² / {p.ixx_mm4.toFixed(2)} mm⁴
                </td>
              </tr>
              <tr>
                <td>Section Modulus / Radius of Gyration</td>
                <td style={{ fontWeight: 700 }}>
                  {p.wxx_mm3.toFixed(2)} mm³ / {p.radius_gyration_mm.toFixed(3)} mm
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>
              <Server size={13} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              Rust Hybrid Architecture (WASM + Axum REST API)
            </span>
          </div>
          <div style={{ fontSize: 12, color: "#cbd5e1", lineHeight: 1.5 }}>
            Active Web Mode: <strong>Rust WebAssembly (`frame-wasm`)</strong> running locally in
            your browser. Native Axum API (`http://127.0.0.1:3001`):{" "}
            <strong style={{ color: axumConnected ? "#34d399" : "#94a3b8" }}>
              {axumConnected ? "CONNECTED" : "OFFLINE (Optional for GitHub Pages)"}
            </strong>
          </div>
          <table className="data-table">
            <thead>
              <tr>
                <th>Endpoint</th>
                <th>Description</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>
                  <code>GET /api/health</code>
                </td>
                <td>Rust backend health, OCCT constants & STEP count</td>
              </tr>
              <tr>
                <td>
                  <code>GET /api/catalog</code>
                </td>
                <td>All 7 modular parts & material catalog</td>
              </tr>
              <tr>
                <td>
                  <code>POST /api/frame/build</code>
                </td>
                <td>6-side frame instances, cut-list, BOM & mechanics</td>
              </tr>
              <tr>
                <td>
                  <code>POST /api/frame/export.stl</code>
                </td>
                <td>Merged binary STL of full 3D frame assembly</td>
              </tr>
              <tr>
                <td>
                  <code>POST /api/frame/print-plate.stl</code>
                </td>
                <td>Auto-packed zero-support FDM connector plate STL</td>
              </tr>
              <tr>
                <td>
                  <code>GET /api/parts/{"{id}"}/{"{stl|print.stl|fdm|dxf|step|blueprint.svg}"}</code>
                </td>
                <td>Parametric CAD, FDM audit &amp; blueprint stream per part</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};

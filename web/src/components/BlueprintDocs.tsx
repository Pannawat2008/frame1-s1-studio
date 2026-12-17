import React from "react";
import { AlertTriangle, Download, FileCode2 } from "lucide-react";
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
        <AlertTriangle size={16} strokeWidth={1.5} style={{ flexShrink: 0, marginTop: 2, color: "var(--warning)" }} />
        <div>
          Compatibility and DFM notes: {p.hardware_note} {p.dfm_note}
        </div>
      </div>

      <div className="section-card">
        <div className="section-title">
          <span>Frame1-S1 2D flat dimensioned blueprint (Third-Angle, 5:1, ISO A4)</span>
          <div style={{ display: "flex", gap: 8 }}>
            <a className="btn btn-chip" href={blueprintSvgUrl} download="Frame1-S1_blueprint.svg">
              <Download size={16} strokeWidth={1.5} />
              SVG
            </a>
            <button className="btn btn-chip" onClick={handleDxf}>
              <Download size={16} strokeWidth={1.5} />
              DXF (1:1)
            </button>
            <a className="btn btn-chip" href={masterStepUrl} download="Frame1-S1.step">
              <FileCode2 size={16} strokeWidth={1.5} />
              Master STEP
            </a>
          </div>
        </div>
        <div className="blueprint-frame">
          <img src={blueprintSvgUrl} alt="Frame1-S1 2D Flat Dimensioned Blueprint" />
        </div>
      </div>

      <div className="docs-grid">
        <div className="section-card">
          <div className="section-title">
            <span>OCCT 8.0.1 verified profile metrology</span>
          </div>
          <table className="data-table">
            <tbody>
              <tr>
                <td>Outer envelope / corner radius</td>
                <td className="num">
                  {p.width_mm.toFixed(2)} × {p.width_mm.toFixed(2)} mm (R{p.outer_corner_r_mm.toFixed(2)})
                </td>
              </tr>
              <tr>
                <td>T-slot mouth / lip depth</td>
                <td className="num">
                  {p.slot_mouth_mm.toFixed(2)} mm / {p.slot_lip_depth_mm.toFixed(2)} mm
                </td>
              </tr>
              <tr>
                <td>T-slot cavity / root fillet</td>
                <td className="num">
                  {p.slot_cavity_w_mm.toFixed(2)} × {p.slot_cavity_d_mm.toFixed(2)} mm (R
                  {p.slot_fillet_r_mm.toFixed(2)})
                </td>
              </tr>
              <tr>
                <td>45° diamond bore / min web</td>
                <td className="num">
                  {p.bore_across_flats_mm.toFixed(3)} mm / {p.min_web_mm.toFixed(3)} mm
                </td>
              </tr>
              <tr>
                <td>Cross-section area / Ixx = Iyy</td>
                <td className="num">
                  {p.area_mm2.toFixed(2)} mm² / {p.ixx_mm4.toFixed(2)} mm⁴
                </td>
              </tr>
              <tr>
                <td>Section modulus / radius of gyration</td>
                <td className="num">
                  {p.wxx_mm3.toFixed(2)} mm³ / {p.radius_gyration_mm.toFixed(3)} mm
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Rust hybrid architecture (WASM + Axum REST API)</span>
          </div>
          <div className="note-copy">
            Web engine: <span className="mono">frame-wasm</span> running locally in browser. Native
            Axum server (<span className="mono">127.0.0.1:3001</span>):{" "}
            <span
              className="mono"
              style={{ color: axumConnected ? "var(--positive)" : "var(--text-muted)" }}
            >
              {axumConnected ? "connected" : "offline"}
            </span>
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
                  <code className="mono">GET /api/health</code>
                </td>
                <td>Rust backend health, OCCT constants and STEP count</td>
              </tr>
              <tr>
                <td>
                  <code className="mono">GET /api/catalog</code>
                </td>
                <td>All {catalog.parts.length} modular parts and material catalog</td>
              </tr>
              <tr>
                <td>
                  <code className="mono">POST /api/frame/build</code>
                </td>
                <td>6-side frame instances, cut-list, BOM and mechanics</td>
              </tr>
              <tr>
                <td>
                  <code className="mono">POST /api/frame/export.stl</code>
                </td>
                <td>Merged binary STL of full 3D frame assembly</td>
              </tr>
              <tr>
                <td>
                  <code className="mono">POST /api/frame/print-plate.stl</code>
                </td>
                <td>Auto-packed zero-support FDM connector plate STL</td>
              </tr>
              <tr>
                <td>
                  <code className="mono">
                    GET /api/parts/{"{id}"}/{"{stl|print.stl|fdm|dxf|step|blueprint.svg}"}
                  </code>
                </td>
                <td>Parametric CAD, FDM audit and blueprint stream per part</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};

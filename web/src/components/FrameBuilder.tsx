import React, { useEffect, useState } from "react";
import { Download, Layers, Printer, Sliders, Wrench } from "lucide-react";
import {
  buildFrame,
  CatalogBundle,
  CornerStyle,
  exportBomCsvText,
  exportConnectorPlateStlBytes,
  exportFrameStlBytes,
  FrameAssembly,
  FrameConfig,
  FramePreset,
  getPresetConfig,
  MaterialId,
  SideSpec,
  SixSideConfig,
  triggerDownload,
} from "../engine/cadEngine";
import { Viewport3D } from "./Viewport3D";

interface FrameBuilderProps {
  catalog: CatalogBundle;
}

const PRESETS: { id: FramePreset; label: string }[] = [
  { id: "box_enclosure", label: "Box Enclosure" },
  { id: "open_workbench", label: "Open Workbench" },
  { id: "portal_gantry", label: "Portal Gantry" },
  { id: "equipment_rack", label: "Equipment Rack" },
  { id: "l_frame", label: "L-Frame" },
];

const SIDE_KEYS: (keyof SixSideConfig)[] = [
  "bottom",
  "top",
  "front",
  "back",
  "left",
  "right",
];

export const FrameBuilder: React.FC<FrameBuilderProps> = ({ catalog }) => {
  const [config, setConfig] = useState<FrameConfig | null>(null);
  const [assembly, setAssembly] = useState<FrameAssembly | null>(null);
  const [explodePct, setExplodePct] = useState<number>(0);
  const [showEdges, setShowEdges] = useState<boolean>(true);
  const [busyExport, setBusyExport] = useState<boolean>(false);

  useEffect(() => {
    getPresetConfig("box_enclosure").then(setConfig);
  }, []);

  useEffect(() => {
    if (!config) return;
    let cancelled = false;
    buildFrame(config).then((res) => {
      if (!cancelled) setAssembly(res);
    });
    return () => {
      cancelled = true;
    };
  }, [config]);

  if (!config || !assembly) {
    return (
      <div style={{ padding: 32, color: "#94a3b8" }}>
        Initializing Rust WASM Frame1-S1 CAD Engine...
      </div>
    );
  }

  const updateSide = (key: keyof SixSideConfig, patch: Partial<SideSpec>) => {
    setConfig((prev) =>
      prev
        ? {
            ...prev,
            preset: "custom",
            sides: {
              ...prev.sides,
              [key]: { ...prev.sides[key], ...patch },
            },
          }
        : prev
    );
  };

  const handlePreset = async (preset: FramePreset) => {
    const next = await getPresetConfig(preset);
    setConfig(next);
  };

  const handleDownloadStl = async () => {
    setBusyExport(true);
    try {
      const bytes = await exportFrameStlBytes(config);
      triggerDownload(bytes as unknown as BlobPart, `frame1-s1-${config.preset}.stl`, "model/stl");
    } finally {
      setBusyExport(false);
    }
  };

  const handleDownloadConnectorPlate = async () => {
    setBusyExport(true);
    try {
      const bytes = await exportConnectorPlateStlBytes(config);
      triggerDownload(
        bytes as unknown as BlobPart,
        `frame1-s1-${config.preset}-fdm-connector-plate.stl`,
        "model/stl"
      );
    } finally {
      setBusyExport(false);
    }
  };

  const handleDownloadCsv = async () => {
    const csv = await exportBomCsvText(config);
    triggerDownload(csv, `frame1-s1-${config.preset}-bom.csv`, "text/csv;charset=utf-8");
  };

  const handleDownloadJson = () => {
    triggerDownload(
      JSON.stringify(assembly.config, null, 2),
      `frame1-s1-${config.preset}-config.json`,
      "application/json"
    );
  };

  const mech = assembly.governing_beam_analysis;

  return (
    <div className="workspace">
      {/* LEFT CONTROLS */}
      <aside className="sidebar">
        <div className="section-card">
          <div className="section-title">
            <span>
              <Layers size={13} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              Frame Presets
            </span>
          </div>
          <div className="btn-grid">
            {PRESETS.map((p) => (
              <button
                key={p.id}
                className={`btn btn-chip ${config.preset === p.id ? "active" : ""}`}
                onClick={() => handlePreset(p.id)}
              >
                {p.label}
              </button>
            ))}
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>
              <Sliders size={13} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              Envelope & Connectors (mm)
            </span>
          </div>
          <div className="field-row">
            <div className="field-header">
              <span>Width (X)</span>
              <span className="field-val">{config.width_x_mm} mm</span>
            </div>
            <input
              type="range"
              min={140}
              max={1500}
              step={10}
              value={config.width_x_mm}
              onChange={(e) =>
                setConfig({ ...config, width_x_mm: Number(e.target.value) })
              }
            />
          </div>
          <div className="field-row">
            <div className="field-header">
              <span>Depth (Y)</span>
              <span className="field-val">{config.depth_y_mm} mm</span>
            </div>
            <input
              type="range"
              min={140}
              max={1500}
              step={10}
              value={config.depth_y_mm}
              onChange={(e) =>
                setConfig({ ...config, depth_y_mm: Number(e.target.value) })
              }
            />
          </div>
          <div className="field-row">
            <div className="field-header">
              <span>Height (Z)</span>
              <span className="field-val">{config.height_z_mm} mm</span>
            </div>
            <input
              type="range"
              min={140}
              max={1500}
              step={10}
              value={config.height_z_mm}
              onChange={(e) =>
                setConfig({ ...config, height_z_mm: Number(e.target.value) })
              }
            />
          </div>

          <div className="field-row">
            <div className="field-header">
              <span>Corner Connector Style</span>
            </div>
            <select
              value={config.corner_style}
              onChange={(e) =>
                setConfig({ ...config, corner_style: e.target.value as CornerStyle })
              }
            >
              <option value="cube3_way">3-Way Keyed Cube Corner (Diamond Tenons)</option>
              <option value="bracket_l90">2-Way 90° L-Corner Gusset + Full Z Posts</option>
            </select>
          </div>

          <div className="btn-grid">
            <label className="toggle-label" style={{ fontSize: 12 }}>
              <input
                type="checkbox"
                checked={config.include_feet}
                onChange={(e) => setConfig({ ...config, include_feet: e.target.checked })}
              />
              Base Mounting Feet
            </label>
            <label className="toggle-label" style={{ fontSize: 12 }}>
              <input
                type="checkbox"
                checked={config.include_end_caps}
                onChange={(e) => setConfig({ ...config, include_end_caps: e.target.checked })}
              />
              Flush End Caps
            </label>
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>All 6 Sides Configuration</span>
          </div>
          {SIDE_KEYS.map((sKey) => {
            const side = config.sides[sKey];
            return (
              <div className="side-row" key={sKey}>
                <span className="side-name">{sKey}</span>
                <label className="toggle-label">
                  <input
                    type="checkbox"
                    checked={side.enabled}
                    onChange={(e) => updateSide(sKey, { enabled: e.target.checked })}
                  />
                  Rails
                </label>
                <label className="toggle-label">
                  <span>Cross:</span>
                  <select
                    style={{ padding: "2px 4px", width: 44 }}
                    disabled={!side.enabled}
                    value={side.intermediate_rails}
                    onChange={(e) =>
                      updateSide(sKey, { intermediate_rails: Number(e.target.value) })
                    }
                  >
                    {[0, 1, 2, 3, 4].map((n) => (
                      <option key={n} value={n}>
                        {n}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="toggle-label">
                  <input
                    type="checkbox"
                    disabled={!side.enabled}
                    checked={side.gussets}
                    onChange={(e) => updateSide(sKey, { gussets: e.target.checked })}
                  />
                  Gusset
                </label>
              </div>
            );
          })}
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>
              <Wrench size={13} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              Material, Load & Viewport
            </span>
          </div>
          <div className="field-row">
            <div className="field-header">
              <span>Material</span>
            </div>
            <select
              value={config.material}
              onChange={(e) =>
                setConfig({ ...config, material: e.target.value as MaterialId })
              }
            >
              {catalog.materials.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.label}
                </option>
              ))}
            </select>
          </div>

          <div className="field-row">
            <div className="field-header">
              <span>Design Mid-Span Load</span>
              <span className="field-val">{config.design_load_n} N</span>
            </div>
            <input
              type="range"
              min={20}
              max={1000}
              step={10}
              value={config.design_load_n}
              onChange={(e) =>
                setConfig({ ...config, design_load_n: Number(e.target.value) })
              }
            />
          </div>

          <div className="field-row">
            <div className="field-header">
              <span>Exploded Assembly View</span>
              <span className="field-val">{explodePct}%</span>
            </div>
            <input
              type="range"
              min={0}
              max={100}
              step={2}
              value={explodePct}
              onChange={(e) => setExplodePct(Number(e.target.value))}
            />
          </div>

          <label className="toggle-label" style={{ fontSize: 12 }}>
            <input
              type="checkbox"
              checked={showEdges}
              onChange={(e) => setShowEdges(e.target.checked)}
            />
            Show CAD Edge Wireframe
          </label>
        </div>
      </aside>

      {/* CENTER 3D VIEWPORT */}
      <main style={{ minHeight: 0, position: "relative" }}>
        <Viewport3D
          instances={assembly.instances}
          meshes={assembly.meshes}
          explodePct={explodePct}
          showEdges={showEdges}
        />
      </main>

      {/* RIGHT STRUCTURAL + CUT LIST + BOM */}
      <aside className="sidebar-right">
        <div className="section-card">
          <div className="section-title">
            <span>Export Assembly & BOM</span>
          </div>
          <button
            className="btn btn-primary"
            disabled={busyExport}
            onClick={handleDownloadConnectorPlate}
          >
            <Printer size={15} />
            {busyExport ? "Packing Print Plate..." : "Download Connector Print Plate (.STL)"}
          </button>
          <button
            className="btn"
            disabled={busyExport}
            onClick={handleDownloadStl}
          >
            <Download size={15} />
            Full 3D Frame Assembly (.STL)
          </button>
          <div className="btn-grid">
            <button className="btn" onClick={handleDownloadCsv}>
              <Download size={14} />
              BOM Cut-List (.CSV)
            </button>
            <button className="btn" onClick={handleDownloadJson}>
              <Download size={14} />
              Config (.JSON)
            </button>
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>FDM Print Budget (Zero Supports)</span>
          </div>
          <div className="kpi-grid">
            <div className="kpi-box">
              <div className="kpi-label">Connector Filament</div>
              <div className="kpi-val">{assembly.fdm_summary.connector_filament_g.toFixed(1)} g</div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Support Waste</div>
              <div className="kpi-val" style={{ color: "#34d399" }}>
                {assembly.fdm_summary.support_waste_g.toFixed(1)} g
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Printed Parts</div>
              <div className="kpi-val">{assembly.fdm_summary.connector_parts_count} pcs</div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Est. Plate Time</div>
              <div className="kpi-val">{assembly.fdm_summary.connector_print_min.toFixed(0)} min</div>
            </div>
          </div>
          <div style={{ fontSize: 11, color: "#94a3b8", lineHeight: 1.4 }}>
            {assembly.fdm_summary.slicer_note} (Optional printed beams:{" "}
            {assembly.fdm_summary.beams_filament_g.toFixed(0)} g PETG.)
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Structural Baseline ({mech.span_mm.toFixed(0)} mm Span)</span>
          </div>
          <div className="kpi-grid">
            <div className="kpi-box">
              <div className="kpi-label">Total Mass</div>
              <div className="kpi-val">{assembly.estimated_total_mass_kg.toFixed(2)} kg</div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Beam Stock</div>
              <div className="kpi-val">{assembly.total_beam_length_m.toFixed(2)} m</div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Max Deflection</div>
              <div className="kpi-val">{mech.max_deflection_mm.toFixed(2)} mm</div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Yield Safety Factor</div>
              <div
                className="kpi-val"
                style={{
                  color:
                    mech.safety_factor >= 2.0
                      ? "#34d399"
                      : mech.safety_factor >= 1.2
                      ? "#fbbf24"
                      : "#fb7185",
                }}
              >
                {mech.safety_factor.toFixed(2)}x
              </div>
            </div>
          </div>
          <div style={{ fontSize: 11, color: "#94a3b8", lineHeight: 1.4 }}>
            {mech.method_note} Flexural Rigidity: {mech.flexural_rigidity_ei_nm2.toFixed(1)} N·m² ·
            Bending Stress: {mech.max_bending_stress_mpa.toFixed(1)} MPa · Buckling Limit:{" "}
            {(mech.euler_buckling_pinned_n / 1000).toFixed(2)} kN.
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Beam Cut-List</span>
          </div>
          <table className="data-table">
            <thead>
              <tr>
                <th>Role</th>
                <th>Cut (mm)</th>
                <th>Qty</th>
                <th>Mass</th>
              </tr>
            </thead>
            <tbody>
              {assembly.cut_list.map((c, idx) => (
                <tr key={idx}>
                  <td>{c.label}</td>
                  <td>{c.length_mm.toFixed(1)}</td>
                  <td>{c.quantity}</td>
                  <td>{c.subtotal_mass_kg.toFixed(2)} kg</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Bill of Materials ({assembly.bom.length} Lines)</span>
          </div>
          <table className="data-table">
            <thead>
              <tr>
                <th>Part</th>
                <th>Specification</th>
                <th>Qty</th>
              </tr>
            </thead>
            <tbody>
              {assembly.bom.map((b, idx) => (
                <tr key={idx}>
                  <td>
                    <div style={{ fontWeight: 700 }}>{b.part_code}</div>
                    <div style={{ color: "#94a3b8", fontSize: 10.5 }}>{b.name}</div>
                  </td>
                  <td style={{ color: "#cbd5e1", fontSize: 10.5 }}>{b.spec}</td>
                  <td style={{ fontWeight: 700 }}>{b.quantity}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </aside>
    </div>
  );
};

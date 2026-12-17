import React, { useEffect, useState } from "react";
import { Download, Printer } from "lucide-react";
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
  { id: "box_enclosure", label: "Box enclosure" },
  { id: "open_workbench", label: "Open workbench" },
  { id: "portal_gantry", label: "Portal gantry" },
  { id: "equipment_rack", label: "Equipment rack" },
  { id: "l_frame", label: "L-frame" },
];

const SIDE_KEYS: (keyof SixSideConfig)[] = [
  "bottom",
  "top",
  "front",
  "back",
  "left",
  "right",
];

const SIDE_LABELS: Record<keyof SixSideConfig, string> = {
  bottom: "Bottom",
  top: "Top",
  front: "Front",
  back: "Back",
  left: "Left",
  right: "Right",
};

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
      <div style={{ padding: 32, color: "var(--text-secondary)" }}>
        Initializing Frame1-S1 assembly engine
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
  const sfClass =
    mech.safety_factor >= 2.0
      ? "positive"
      : mech.safety_factor >= 1.2
      ? "warning"
      : "danger";

  return (
    <div className="workspace">
      <aside className="sidebar">
        <div className="section-card">
          <div className="section-title">
            <span>Frame presets</span>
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
            <span>Envelope and connectors</span>
            <span className="section-meta">mm</span>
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
              <span>Corner connector style</span>
            </div>
            <select
              value={config.corner_style}
              onChange={(e) =>
                setConfig({ ...config, corner_style: e.target.value as CornerStyle })
              }
            >
              <option value="cube3_way">3-way keyed cube corner (diamond tenons)</option>
              <option value="bracket_l90">2-way 90° L-corner gusset + full Z posts</option>
            </select>
          </div>

          <div className="btn-grid">
            <label className="toggle-label">
              <input
                type="checkbox"
                checked={config.include_feet}
                onChange={(e) => setConfig({ ...config, include_feet: e.target.checked })}
              />
              Base mounting feet
            </label>
            <label className="toggle-label">
              <input
                type="checkbox"
                checked={config.include_end_caps}
                onChange={(e) => setConfig({ ...config, include_end_caps: e.target.checked })}
              />
              Flush end caps
            </label>
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>All 6 sides</span>
          </div>
          {SIDE_KEYS.map((sKey) => {
            const side = config.sides[sKey];
            return (
              <div className="side-row" key={sKey}>
                <span className="side-name">{SIDE_LABELS[sKey]}</span>
                <label className="toggle-label">
                  <input
                    type="checkbox"
                    checked={side.enabled}
                    onChange={(e) => updateSide(sKey, { enabled: e.target.checked })}
                  />
                  Rails
                </label>
                <label className="toggle-label">
                  <span>Cross</span>
                  <select
                    className="side-select"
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
            <span>Material, load and viewport</span>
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
              <span>Design mid-span load</span>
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
              <span>Exploded assembly view</span>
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

          <label className="toggle-label">
            <input
              type="checkbox"
              checked={showEdges}
              onChange={(e) => setShowEdges(e.target.checked)}
            />
            Show CAD edge wireframe
          </label>
        </div>
      </aside>

      <main style={{ minHeight: 0, position: "relative" }}>
        <Viewport3D
          instances={assembly.instances}
          meshes={assembly.meshes}
          explodePct={explodePct}
          showEdges={showEdges}
        />
      </main>

      <aside className="sidebar-right">
        <div className="section-card">
          <div className="section-title">
            <span>Export assembly and BOM</span>
          </div>
          <div className="btn-stack">
            <button
              className="btn btn-primary"
              disabled={busyExport}
              onClick={handleDownloadConnectorPlate}
            >
              <Printer size={16} strokeWidth={1.5} />
              {busyExport
                ? "Packing print plate..."
                : "Download connector print plate (.STL)"}
            </button>
            <button
              className="btn"
              disabled={busyExport}
              onClick={handleDownloadStl}
            >
              <Download size={16} strokeWidth={1.5} />
              Full 3D frame assembly (.STL)
            </button>
            <div className="btn-grid">
              <button className="btn" onClick={handleDownloadCsv}>
                <Download size={16} strokeWidth={1.5} />
                Cut-list (.CSV)
              </button>
              <button className="btn" onClick={handleDownloadJson}>
                <Download size={16} strokeWidth={1.5} />
                Config (.JSON)
              </button>
            </div>
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>FDM print budget</span>
            <span className="section-meta">Zero supports</span>
          </div>
          <div className="kpi-grid">
            <div className="kpi-box">
              <div className="kpi-label">Connector filament</div>
              <div className="kpi-val">
                {assembly.fdm_summary.connector_filament_g.toFixed(1)} g
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Support waste</div>
              <div className="kpi-val positive">
                {assembly.fdm_summary.support_waste_g.toFixed(1)} g
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Printed parts</div>
              <div className="kpi-val">
                {assembly.fdm_summary.connector_parts_count} pcs
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Est. plate time</div>
              <div className="kpi-val">
                {assembly.fdm_summary.connector_print_min.toFixed(0)} min
              </div>
            </div>
          </div>
          <div className="note-copy">
            {assembly.fdm_summary.slicer_note} (Optional printed beams:{" "}
            {assembly.fdm_summary.beams_filament_g.toFixed(0)} g PETG)
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Structural baseline</span>
            <span className="section-meta">{mech.span_mm.toFixed(0)} mm span</span>
          </div>
          <div className="kpi-grid">
            <div className="kpi-box">
              <div className="kpi-label">Total mass</div>
              <div className="kpi-val">
                {assembly.estimated_total_mass_kg.toFixed(2)} kg
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Beam stock</div>
              <div className="kpi-val">
                {assembly.total_beam_length_m.toFixed(2)} m
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Max deflection</div>
              <div className="kpi-val">
                {mech.max_deflection_mm.toFixed(2)} mm
              </div>
            </div>
            <div className="kpi-box">
              <div className="kpi-label">Yield safety factor</div>
              <div className={`kpi-val ${sfClass}`}>
                {mech.safety_factor.toFixed(2)}x
              </div>
            </div>
          </div>
          <div className="note-copy">
            {mech.method_note} Flexural rigidity: {mech.flexural_rigidity_ei_nm2.toFixed(1)} N·m² ·
            Bending stress: {mech.max_bending_stress_mpa.toFixed(1)} MPa · Buckling limit:{" "}
            {(mech.euler_buckling_pinned_n / 1000).toFixed(2)} kN
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Beam cut-list</span>
          </div>
          <table className="data-table">
            <thead>
              <tr>
                <th>Role</th>
                <th className="num">Cut (mm)</th>
                <th className="num">Qty</th>
                <th className="num">Mass</th>
              </tr>
            </thead>
            <tbody>
              {assembly.cut_list.map((c, idx) => (
                <tr key={idx}>
                  <td>{c.label}</td>
                  <td className="num">{c.length_mm.toFixed(1)}</td>
                  <td className="num">{c.quantity}</td>
                  <td className="num">{c.subtotal_mass_kg.toFixed(2)} kg</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Bill of materials</span>
            <span className="section-meta">{assembly.bom.length} lines</span>
          </div>
          <table className="data-table">
            <thead>
              <tr>
                <th>Part</th>
                <th>Specification</th>
                <th className="num">Qty</th>
              </tr>
            </thead>
            <tbody>
              {assembly.bom.map((b, idx) => (
                <tr key={idx}>
                  <td>
                    <div className="mono">{b.part_code}</div>
                    <div className="table-sub">{b.name}</div>
                  </td>
                  <td style={{ color: "var(--text-secondary)" }}>{b.spec}</td>
                  <td className="num">{b.quantity}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </aside>
    </div>
  );
};

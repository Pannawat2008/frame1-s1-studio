import React, { useEffect, useState } from "react";
import { CheckCircle2, Download, FileCode2, FileText } from "lucide-react";
import {
  auditPartFdm,
  CatalogBundle,
  CatalogEntry,
  exportPartBlueprintSvg,
  exportPartPrintStlBytes,
  exportPartStlBytes,
  exportProfileDxfText,
  FdmPrintAudit,
  generatePartMesh,
  generatePartPrintMesh,
  MeshData,
  PartId,
  PartInstance,
  PartParams,
  triggerDownload,
} from "../engine/cadEngine";
import { Viewport3D } from "./Viewport3D";

interface PartsWorkshopProps {
  catalog: CatalogBundle;
}

export const PartsWorkshop: React.FC<PartsWorkshopProps> = ({ catalog }) => {
  const [selectedId, setSelectedId] = useState<PartId>("corner_cube_3way");
  const entry: CatalogEntry =
    catalog.parts.find((p) => p.id === selectedId) ?? catalog.parts[0];

  const [params, setParams] = useState<PartParams>(entry.default_params);
  const [printBedView, setPrintBedView] = useState<boolean>(true);
  const [infillPct, setInfillPct] = useState<number>(20);
  const [wallLoops, setWallLoops] = useState<number>(3);
  const [mesh, setMesh] = useState<MeshData | null>(null);
  const [audit, setAudit] = useState<FdmPrintAudit | null>(null);
  const [showEdges, setShowEdges] = useState<boolean>(true);

  useEffect(() => {
    const found = catalog.parts.find((p) => p.id === selectedId);
    if (found) {
      setParams({ ...found.default_params });
    }
  }, [selectedId, catalog.parts]);

  useEffect(() => {
    let cancelled = false;
    const loader = printBedView ? generatePartPrintMesh : generatePartMesh;
    Promise.all([
      loader(selectedId, params),
      auditPartFdm(selectedId, params, { infill_pct: infillPct, wall_loops: wallLoops }),
    ]).then(([m, fdm]) => {
      if (!cancelled) {
        setMesh(m);
        setAudit(fdm);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [selectedId, params, printBedView, infillPct, wallLoops]);

  const instances: PartInstance[] = mesh
    ? [
        {
          id: "preview_part",
          part_id: selectedId,
          mesh_key: "preview",
          role: entry.name,
          side: printBedView ? "build_plate" : "assembly",
          length_mm: params.length_mm,
          position: [0, 0, 0],
          rotation_rad: [0, 0, 0],
        },
      ]
    : [];

  const handleDownloadPrintStl = async () => {
    const bytes = printBedView
      ? await exportPartPrintStlBytes(selectedId, params)
      : await exportPartStlBytes(selectedId, params);
    const suffix = printBedView ? "_fdm_zero_support" : "_assembly";
    triggerDownload(bytes as unknown as BlobPart, `${selectedId}${suffix}.stl`, "model/stl");
  };

  const handleDownloadBlueprintSvg = async () => {
    const svg = await exportPartBlueprintSvg(selectedId, params);
    triggerDownload(svg, `${selectedId}_blueprint.svg`, "image/svg+xml;charset=utf-8");
  };

  const handleDownloadDxf = async () => {
    const dxf = await exportProfileDxfText();
    triggerDownload(dxf, "Frame1-S1_flat.dxf", "application/dxf");
  };

  const stepUrl = `${import.meta.env.BASE_URL}cad/step/${entry.step_file}`;

  return (
    <div className="workspace-2col">
      <aside className="sidebar">
        <div className="section-card">
          <div className="section-title">
            <span>Connector and part family</span>
            <span className="section-meta">{catalog.parts.length} parts</span>
          </div>
          <div className="btn-stack">
            {catalog.parts.map((part) => (
              <button
                key={part.id}
                className={`btn btn-chip part-list-btn ${selectedId === part.id ? "active" : ""}`}
                onClick={() => setSelectedId(part.id)}
              >
                <span>{part.name}</span>
                <span className="part-list-cat">{part.category}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>FDM zero-support audit</span>
          </div>

          <div className="btn-grid">
            <button
              className={`btn btn-chip ${printBedView ? "active" : ""}`}
              onClick={() => setPrintBedView(true)}
            >
              Print-bed view (Z=0)
            </button>
            <button
              className={`btn btn-chip ${!printBedView ? "active" : ""}`}
              onClick={() => setPrintBedView(false)}
            >
              Assembly pose
            </button>
          </div>

          {audit && (
            <>
              <div className={`audit-banner ${audit.support_free ? "" : "warn"}`}>
                <CheckCircle2 size={16} strokeWidth={1.5} />
                {audit.support_free
                  ? `Zero-support verified · ${audit.support_waste_g.toFixed(1)} g supports`
                  : `Supports needed (${audit.unsupported_overhang_area_mm2.toFixed(1)} mm²)`}
              </div>

              <div className="kpi-grid">
                <div className="kpi-box">
                  <div className="kpi-label">Filament mass</div>
                  <div className="kpi-val">{audit.filament_mass_g.toFixed(2)} g</div>
                </div>
                <div className="kpi-box">
                  <div className="kpi-label">1.75 mm length</div>
                  <div className="kpi-val">{audit.filament_length_m.toFixed(2)} m</div>
                </div>
                <div className="kpi-box">
                  <div className="kpi-label">Max overhang</div>
                  <div className="kpi-val">{audit.max_overhang_deg.toFixed(1)}°</div>
                </div>
                <div className="kpi-box">
                  <div className="kpi-label">Est. print time</div>
                  <div className="kpi-val">{audit.estimated_print_min.toFixed(0)} min</div>
                </div>
              </div>

              <div className="note-copy">
                Orientation: {audit.orientation_note}
                <br />
                Slicer tip: {audit.slicer_tip} (Bed contact:{" "}
                {audit.bed_contact_area_mm2.toFixed(0)} mm²)
              </div>
            </>
          )}

          <div className="btn-grid">
            <div className="field-row">
              <div className="field-header">
                <span>Infill</span>
                <span className="field-val">{infillPct}%</span>
              </div>
              <input
                type="range"
                min={10}
                max={100}
                step={5}
                value={infillPct}
                onChange={(e) => setInfillPct(Number(e.target.value))}
              />
            </div>
            <div className="field-row">
              <div className="field-header">
                <span>Walls</span>
                <span className="field-val">{wallLoops} loops</span>
              </div>
              <input
                type="range"
                min={2}
                max={6}
                step={1}
                value={wallLoops}
                onChange={(e) => setWallLoops(Number(e.target.value))}
              />
            </div>
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Parametric dimensions and fit</span>
          </div>
          <div className="note-copy">{entry.summary}</div>
          <div className="note-accent">Mating interface: {entry.mating_interface}</div>

          {entry.supports_length && (
            <div className="field-row">
              <div className="field-header">
                <span>Part length</span>
                <span className="field-val">{params.length_mm.toFixed(0)} mm</span>
              </div>
              <input
                type="range"
                min={
                  selectedId === "profile_beam"
                    ? 20
                    : selectedId === "tnut_narrow"
                    ? 8
                    : selectedId === "diamond_key_pin"
                    ? 14
                    : 24
                }
                max={
                  selectedId === "profile_beam"
                    ? 1000
                    : selectedId === "tnut_narrow"
                    ? 24
                    : selectedId === "diamond_key_pin"
                    ? 48
                    : 100
                }
                step={selectedId === "profile_beam" ? 10 : 1}
                value={params.length_mm}
                onChange={(e) => setParams({ ...params, length_mm: Number(e.target.value) })}
              />
            </div>
          )}

          {entry.supports_clearance && (
            <div className="field-row">
              <div className="field-header">
                <span>FDM fit clearance</span>
                <span className="field-val">{params.clearance_mm.toFixed(2)} mm</span>
              </div>
              <input
                type="range"
                min={0.05}
                max={0.4}
                step={0.05}
                value={params.clearance_mm}
                onChange={(e) =>
                  setParams({ ...params, clearance_mm: Number(e.target.value) })
                }
              />
            </div>
          )}

          {entry.supports_thread && (
            <div className="field-row">
              <div className="field-header">
                <span>Fastener thread size</span>
              </div>
              <select
                value={params.thread}
                onChange={(e) => setParams({ ...params, thread: e.target.value })}
              >
                <option value="M3">M3 (recommended for 4 mm T-slot)</option>
                <option value="M4">M4 (max narrow T-nut bore)</option>
              </select>
            </div>
          )}

          {entry.supports_variant && (
            <div className="field-row">
              <div className="field-header">
                <span>Joiner geometry variant</span>
              </div>
              <select
                value={params.variant}
                onChange={(e) => setParams({ ...params, variant: e.target.value })}
              >
                <option value="t_3way">3-way T-junction joiner</option>
                <option value="inline">2-way straight inline splice</option>
              </select>
            </div>
          )}

          <label className="toggle-label">
            <input
              type="checkbox"
              checked={showEdges}
              onChange={(e) => setShowEdges(e.target.checked)}
            />
            Show CAD edge wireframe
          </label>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>CAD and blueprint downloads</span>
          </div>
          <div className="btn-stack">
            <button className="btn btn-primary" onClick={handleDownloadPrintStl}>
              <Download size={16} strokeWidth={1.5} />
              {printBedView ? "Download print-ready (.STL)" : "Download assembly (.STL)"}
            </button>
            <a className="btn" href={stepUrl} download={entry.step_file}>
              <FileCode2 size={16} strokeWidth={1.5} />
              Download OpenCASCADE B-Rep (.STEP)
            </a>
            <div className="btn-grid">
              <button className="btn" onClick={handleDownloadBlueprintSvg}>
                <FileText size={16} strokeWidth={1.5} />
                Blueprint (.SVG)
              </button>
              <button className="btn" onClick={handleDownloadDxf}>
                <Download size={16} strokeWidth={1.5} />
                Flat profile (.DXF)
              </button>
            </div>
          </div>
          {mesh && (
            <div className="section-meta">
              {(mesh.indices.length / 3).toLocaleString()} triangles ·{" "}
              {(mesh.positions.length / 3).toLocaleString()} vertices
            </div>
          )}
        </div>
      </aside>

      <main style={{ minHeight: 0, position: "relative" }}>
        <Viewport3D
          instances={instances}
          meshes={mesh ? { preview: mesh } : {}}
          showEdges={showEdges}
        />
      </main>
    </div>
  );
};

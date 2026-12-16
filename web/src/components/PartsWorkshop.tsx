import React, { useEffect, useState } from "react";
import { Box, Download, FileCode2, FileText } from "lucide-react";
import {
  CatalogBundle,
  CatalogEntry,
  exportPartBlueprintSvg,
  exportPartStlBytes,
  exportProfileDxfText,
  generatePartMesh,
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
  const [mesh, setMesh] = useState<MeshData | null>(null);
  const [showEdges, setShowEdges] = useState<boolean>(true);

  useEffect(() => {
    const found = catalog.parts.find((p) => p.id === selectedId);
    if (found) {
      setParams({ ...found.default_params });
    }
  }, [selectedId, catalog.parts]);

  useEffect(() => {
    let cancelled = false;
    generatePartMesh(selectedId, params).then((m) => {
      if (!cancelled) setMesh(m);
    });
    return () => {
      cancelled = true;
    };
  }, [selectedId, params]);

  const instances: PartInstance[] = mesh
    ? [
        {
          id: "preview_part",
          part_id: selectedId,
          mesh_key: "preview",
          role: entry.name,
          side: "center",
          length_mm: params.length_mm,
          position: [0, 0, 0],
          rotation_rad: [0, 0, 0],
        },
      ]
    : [];

  const handleDownloadStl = async () => {
    const bytes = await exportPartStlBytes(selectedId, params);
    triggerDownload(bytes as unknown as BlobPart, `${selectedId}.stl`, "model/stl");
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
            <span>
              <Box size={13} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              Modular Connector & Part Family (7 Parts)
            </span>
          </div>
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            {catalog.parts.map((part) => (
              <button
                key={part.id}
                className={`btn btn-chip ${selectedId === part.id ? "active" : ""}`}
                style={{ justifyContent: "space-between", textAlign: "left" }}
                onClick={() => setSelectedId(part.id)}
              >
                <span>{part.name}</span>
                <span style={{ fontSize: 10, color: "#94a3b8" }}>{part.category}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>Parametric Dimensions & Fit</span>
          </div>
          <div style={{ fontSize: 12, color: "#cbd5e1", lineHeight: 1.45 }}>{entry.summary}</div>
          <div style={{ fontSize: 11, color: "#38bdf8" }}>
            <strong>Mating Interface:</strong> {entry.mating_interface}
          </div>

          {entry.supports_length && (
            <div className="field-row">
              <div className="field-header">
                <span>Part Length</span>
                <span className="field-val">{params.length_mm.toFixed(0)} mm</span>
              </div>
              <input
                type="range"
                min={selectedId === "profile_beam" ? 20 : selectedId === "tnut_narrow" ? 8 : 24}
                max={selectedId === "profile_beam" ? 1000 : selectedId === "tnut_narrow" ? 24 : 100}
                step={selectedId === "profile_beam" ? 10 : 1}
                value={params.length_mm}
                onChange={(e) => setParams({ ...params, length_mm: Number(e.target.value) })}
              />
            </div>
          )}

          {entry.supports_clearance && (
            <div className="field-row">
              <div className="field-header">
                <span>Fit Clearance (CNC / 3D Print)</span>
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
                <span>Fastener Thread Size</span>
              </div>
              <select
                value={params.thread}
                onChange={(e) => setParams({ ...params, thread: e.target.value })}
              >
                <option value="M3">M3 (Recommended for 4 mm T-Slot)</option>
                <option value="M4">M4 (Max Narrow T-Nut Bore)</option>
              </select>
            </div>
          )}

          {entry.supports_variant && (
            <div className="field-row">
              <div className="field-header">
                <span>Joiner Geometry Variant</span>
              </div>
              <select
                value={params.variant}
                onChange={(e) => setParams({ ...params, variant: e.target.value })}
              >
                <option value="t_3way">3-Way T-Junction Joiner</option>
                <option value="inline">2-Way Straight Inline Splice</option>
              </select>
            </div>
          )}

          <label className="toggle-label" style={{ fontSize: 12 }}>
            <input
              type="checkbox"
              checked={showEdges}
              onChange={(e) => setShowEdges(e.target.checked)}
            />
            Show CAD Edge Wireframe
          </label>
        </div>

        <div className="section-card">
          <div className="section-title">
            <span>CAD & Blueprint Downloads</span>
          </div>
          <button className="btn btn-primary" onClick={handleDownloadStl}>
            <Download size={15} />
            Download Parametric Mesh (.STL)
          </button>
          <a className="btn" href={stepUrl} download={entry.step_file}>
            <FileCode2 size={15} />
            Download OpenCASCADE B-Rep (.STEP)
          </a>
          <div className="btn-grid">
            <button className="btn" onClick={handleDownloadBlueprintSvg}>
              <FileText size={14} />
              Part Blueprint (.SVG)
            </button>
            <button className="btn" onClick={handleDownloadDxf}>
              <Download size={14} />
              Flat Profile (.DXF)
            </button>
          </div>
          {mesh && (
            <div style={{ fontSize: 11, color: "#94a3b8" }}>
              Live Rust Mesh: {(mesh.indices.length / 3).toLocaleString()} triangles ·{" "}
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

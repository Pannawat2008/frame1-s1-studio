import React, { useEffect, useState } from "react";
import { Box, FileSpreadsheet, Github, Layers } from "lucide-react";
import {
  CatalogBundle,
  getCatalog,
  probeLocalAxumApi,
} from "./engine/cadEngine";
import { BlueprintDocs } from "./components/BlueprintDocs";
import { FrameBuilder } from "./components/FrameBuilder";
import { PartsWorkshop } from "./components/PartsWorkshop";

type TabKey = "builder" | "parts" | "blueprint";

export const App: React.FC = () => {
  const [tab, setTab] = useState<TabKey>("builder");
  const [catalog, setCatalog] = useState<CatalogBundle | null>(null);
  const [axumConnected, setAxumConnected] = useState<boolean>(false);
  const [error, setError] = useState<string>("");

  useEffect(() => {
    getCatalog()
      .then(setCatalog)
      .catch((err) => setError(String(err)));
    probeLocalAxumApi().then(setAxumConnected);
  }, []);

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <div className="brand-badge">S1</div>
          <div>
            <div className="brand-title">Frame1-S1 Modular CAD Studio</div>
            <div className="brand-sub">
              20×20 mm Profile · All-Side Frame Designer · 7-Part Connector Kit
            </div>
          </div>
        </div>

        <nav className="nav-tabs" aria-label="Studio navigation">
          <button
            className={`nav-tab ${tab === "builder" ? "active" : ""}`}
            onClick={() => setTab("builder")}
          >
            <Layers size={15} />
            3D Frame Builder
          </button>
          <button
            className={`nav-tab ${tab === "parts" ? "active" : ""}`}
            onClick={() => setTab("parts")}
          >
            <Box size={15} />
            Parts & Connectors
          </button>
          <button
            className={`nav-tab ${tab === "blueprint" ? "active" : ""}`}
            onClick={() => setTab("blueprint")}
          >
            <FileSpreadsheet size={15} />
            Blueprint & Rust API
          </button>
        </nav>

        <div className="status-group">
          <span className="pill" title="Pure Rust frame-core compiled to WebAssembly">
            <span className="pill-dot" />
            Rust WASM Active
          </span>
          {axumConnected && (
            <span className="pill" title="Native Rust Axum server detected on port 3001">
              <span className="pill-dot amber" />
              Axum :3001
            </span>
          )}
          <a
            className="pill"
            href="https://github.com/Pannawat2008/frame1-s1-studio"
            target="_blank"
            rel="noreferrer"
          >
            <Github size={14} />
            GitHub
          </a>
        </div>
      </header>

      {error ? (
        <div style={{ padding: 32, color: "#fb7185" }}>
          Failed to initialize Rust WASM engine: {error}
        </div>
      ) : !catalog ? (
        <div style={{ padding: 32, color: "#94a3b8" }}>
          Loading Frame1-S1 Rust WebAssembly CAD Engine...
        </div>
      ) : tab === "builder" ? (
        <FrameBuilder catalog={catalog} />
      ) : tab === "parts" ? (
        <PartsWorkshop catalog={catalog} />
      ) : (
        <BlueprintDocs catalog={catalog} axumConnected={axumConnected} />
      )}
    </div>
  );
};

export default App;

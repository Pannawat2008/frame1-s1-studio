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

const FrameProfileMark: React.FC = () => (
  <svg
    width="18"
    height="18"
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
  >
    <path
      fillRule="evenodd"
      clipRule="evenodd"
      d="M5 2H9.6V5H8.4V7.4H15.6V5H14.4V2H19C20.6569 2 22 3.34315 22 5V9.6H19V8.4H16.6V15.6H19V14.4H22V19C22 20.6569 20.6569 22 19 22H14.4V19H15.6V16.6H8.4V19H9.6V22H5C3.34315 22 2 20.6569 2 19V14.4H5V15.6H7.4V8.4H5V9.6H2V5C2 3.34315 3.34315 2 5 2ZM12 8.8L15.2 12L12 15.2L8.8 12L12 8.8Z"
      fill="currentColor"
    />
  </svg>
);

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
          <div className="brand-mark">
            <FrameProfileMark />
          </div>
          <div>
            <div className="brand-title">Frame1-S1 Studio</div>
            <div className="brand-sub">
              20×20 mm profile · 8 zero-support parts
            </div>
          </div>
        </div>

        <nav className="nav-tabs" aria-label="Studio navigation">
          <button
            className={`nav-tab ${tab === "builder" ? "active" : ""}`}
            onClick={() => setTab("builder")}
          >
            <Layers size={16} strokeWidth={1.5} />
            3D Frame Builder
          </button>
          <button
            className={`nav-tab ${tab === "parts" ? "active" : ""}`}
            onClick={() => setTab("parts")}
          >
            <Box size={16} strokeWidth={1.5} />
            Parts &amp; Connectors
          </button>
          <button
            className={`nav-tab ${tab === "blueprint" ? "active" : ""}`}
            onClick={() => setTab("blueprint")}
          >
            <FileSpreadsheet size={16} strokeWidth={1.5} />
            Blueprint &amp; Rust API
          </button>
        </nav>

        <div className="status-group">
          <span
            className="status-readout"
            title="Pure Rust frame-core running in WebAssembly"
          >
            <span className="status-dot" />
            Rust WASM
          </span>
          {axumConnected && (
            <span
              className="status-readout"
              title="Local Axum REST backend detected on port 3001"
            >
              <span className="status-dot amber" />
              Axum :3001
            </span>
          )}
          <a
            className="status-link"
            href="https://github.com/Pannawat2008/frame1-s1-studio"
            target="_blank"
            rel="noreferrer"
          >
            <Github size={16} strokeWidth={1.5} />
            GitHub
          </a>
        </div>
      </header>

      {error ? (
        <div style={{ padding: 32, color: "var(--danger)" }}>
          Failed to initialize Rust WASM engine: {error}
        </div>
      ) : !catalog ? (
        <div style={{ padding: 32, color: "var(--text-secondary)" }}>
          Loading Frame1-S1 WebAssembly engine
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

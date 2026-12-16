# Frame1-S1 Modular CAD Studio

**Live GitHub Pages Web App:** https://pannawat2008.github.io/frame1-s1-studio/

A full-stack Rust + WebAssembly + Three.js modular engineering platform built around the **Frame1-S1 (`S1`)** 20 × 20 mm extruded profile (`R5.00 mm` outer corners, 4× `4.00 mm` T-slots with `6.00 × 2.00 mm` undercut cavities and `R1.00 mm` root fillets, and a keyed `4.002 mm` `45°` diamond center bore).

## Features

- **All-Side 3D Frame Builder (`frame-core` + Three.js):**
  - Presets (`Box Enclosure`, `Open Workbench`, `Portal Gantry`, `Equipment Rack`, `L-Frame`) and custom `X × Y × Z` sizing (`140–1500 mm`).
  - Independent 6-side controls (**Bottom, Top, Front, Back, Left, Right**) for perimeter rails, intermediate cross-braces (`0–4`), corner gussets, mounting feet, and flush end caps.
  - Real-time Euler-Bernoulli structural deflection, bending stress, yield safety factor, and Euler buckling analysis across 5 candidate materials (`Al 6063-T5/T6`, `Al 6061-T6`, `PETG`, `PA12-CF`).
  - Auto-grouped beam cut-list, M3/M4 narrow T-nut & bolt BOM, `.CSV` download, and merged full-frame binary `.STL` export.
- **8-Part Zero-Support FDM Modular Connector Workshop:**
  Every connector is engineered to print **flat on the build plate (`Z = 0`) with zero support structures (`max overhang ≤ 45°`, `0.0 g` support waste)** and minimized filament usage:
  1. `profile_beam` — Custom-length `Frame1-S1` extrusion (prints vertically, `0°` walls)
  2. `corner_l_90` — `45°`-seated lightweight pocketed L-gusset (`-26.5%` filament, `45°` self-supporting ribs & diamond bolt holes)
  3. `corner_cube_3way` — Hollow `20 × 20 × 20 mm` R5 hub with 3 orthogonal `45°` diamond sockets (`0` supports, `-16.2%` filament)
  4. `diamond_key_pin` — Print-flat keyed `4 × 4 mm` coupling pin (`0°` overhang, continuous longitudinal layers, `~0.4 g`)
  5. `joiner_inline_t` — Low-profile flange-down inline & 3-way T-slot joiner (`0°` overhang)
  6. `tnut_narrow` — M3/M4 narrow drop-in T-nut (`5.80 × 1.80 mm` flange, `~0.15 g`)
  7. `end_cap` — Cap-down flush R5 end cap with hollowed diamond plug (`-20.4%` filament, `0°` overhang)
  8. `mounting_foot` — Scalloped X-ear lightweight `4.0 mm` base flange with hollow collar & diamond post (`-42.9%` filament, `0°` overhang)
- **OpenCASCADE B-Rep `.STEP` + 2D Blueprints + 1:1 `.DXF`:**
  - Verified native ISO-10303 `.STEP` files in [`cad/parts/`](cad/parts) generated via FreeCAD OCCT `8.0.1`.
  - Third-Angle 2D blueprint (`docs/Frame1-S1_blueprint.svg`), 1:1 flat `.DXF`, and full engineering spec sheet (`docs/Frame1-S1_spec_sheet.md`).

## Workspace Structure

```text
Frame1-S1-Studio/
├── Cargo.toml                  # Rust workspace (frame-core, frame-wasm, frame-server)
├── crates/
│   ├── frame-core/             # Pure Rust CAD mesh, 6-side frame, mechanics, STL/DXF/SVG/CSV
│   ├── frame-wasm/             # wasm-bindgen bridge powering the live GitHub Pages website
│   └── frame-server/           # Native Axum 0.8 REST API sharing frame-core
├── cad/
│   ├── profile/Frame1-S1.step  # Master STEP AP214 profile
│   ├── generate_connector_steps.py
│   └── parts/*.step            # B-Rep validated .STEP library for all 7 modular parts
├── docs/                       # Spec sheet, 2D blueprints (SVG/PNG), 1:1 DXF
├── web/                        # React + TypeScript + Vite + Three.js WebGL CAD Studio
├── scripts/sync-gdrive.ps1     # Clean robocopy mirror to G:\My Drive\Frame1-S1-Studio
└── .github/workflows/deploy-pages.yml
```

## Quick Commands

### Run Rust Tests & Native Axum Backend
```powershell
cargo test --workspace
cargo run -p frame-server
# API runs on http://127.0.0.1:3001
```

### Build WASM & Frontend Locally
```powershell
wasm-pack build crates/frame-wasm --release --target web --out-dir ../../web/src/wasm
cd web; npm install; npm run build
```

### Mirror Clean Source + CAD Assets to Google Drive
```powershell
.\scripts\sync-gdrive.cmd
```
*(Or run `powershell -ExecutionPolicy Bypass -File .\scripts\sync-gdrive.ps1`.)*

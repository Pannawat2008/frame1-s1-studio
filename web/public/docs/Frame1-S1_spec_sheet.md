# Engineering Specification Sheet: `Frame1-S1` (`S1`)

**Document Type:** CAD Geometry Metrology, DFM Review & CAE Simulation Readiness Specification  
**Part Identifier:** `Frame1-S1` (STEP Product Name: `S1`)  
**Source File:** [Frame1-S1.step](file:///C:/Users/Panna/.gemini/antigravity/brain/a5d23fcf-72a6-44a0-9a57-e7cde219ea12/.user_uploaded/media_1797418937011_7f82df1b.step)  
**Date:** 2026-12-16  

---

## 1. Document & CAD Metadata

| Attribute | Verified Value |
| :--- | :--- |
| **CAD Standard / Schema** | ISO-10303-21 AP214 (`AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }`) |
| **Authoring System** | FreeCAD (`Open CASCADE STEP processor 7.8`) |
| **Model Timestamp (STEP Header)** | `2026-12-16T16:59:59` |
| **Base Units** | Millimetre (`mm`), Radian, Steradian |
| **STEP Geometric Uncertainty** | `1.0 × 10⁻⁵ mm` (`0.01 µm`) |
| **Assigned Material in STEP** | None (STEP AP214 carries presentation RGB only) |
| **Presentation Color (STEP)** | RGB `(0.7255, 0.9725, 0.9843)` / `#B9F8FB` |
| **Metrology Kernel Used** | FreeCAD `26.3.0` / OpenCASCADE `8.0.1` (`STRICT_REAL_SOLVE = True`) |

---

## 2. Visual Inspection

````carousel
![Studio Isometric Render — Frame1-S1](C:/Users/Panna/.gemini/antigravity/brain/a5d23fcf-72a6-44a0-9a57-e7cde219ea12/Frame1-S1_studio_iso.png)
<!-- slide -->
![Studio Top Profile Render — Frame1-S1](C:/Users/Panna/.gemini/antigravity/brain/a5d23fcf-72a6-44a0-9a57-e7cde219ea12/Frame1-S1_studio_top.png)
<!-- slide -->
![4-View Orthographic & Isometric Inspection Sheet — Frame1-S1](C:/Users/Panna/.gemini/antigravity/brain/a5d23fcf-72a6-44a0-9a57-e7cde219ea12/Frame1-S1_views.png)
````

---

## 3. B-Rep Integrity & Topology Summary

All topological and geometric checks were executed directly against the imported STEP solid in OpenCASCADE `8.0.1` (`shape.isValid()`, `shape.isClosed()`, `shape.check(True)`), alongside STL tessellation verification (`LinearDeflection = 0.01 mm`).

| Check / Topological Entity | Result / Count | Notes |
| :--- | :---: | :--- |
| **B-Rep Validity (`isValid`)** | **PASS (`true`)** | Zero errors reported by `BRepCheck` (`check_errors = []`) |
| **Closed Manifold Solid (`isClosed`)** | **PASS (`true`)** | Single `MANIFOLD_SOLID_BREP` / `CLOSED_SHELL` |
| **STL Watertight & Manifold Check** | **PASS (`true`)** | `0` boundary half-edges, `0` non-manifold half-edges (`3,184` tris) |
| **Solids / Shells** | `1` / `1` | Single continuous extruded body |
| **Faces (Total)** | `54` | `42` planar (`GeomPlane`), `12` cylindrical (`GeomCylinder`) |
| **Cylindrical Face Breakdown** | `4 × R5.0 mm`, `8 × R1.0 mm` | `4` outer corner radii + `8` internal T-slot root fillets (`2` per slot) |
| **Wires / Edges / Vertices** | `56` / `156` / `104` | Edge lengths range from `1.000 mm` min to `10.000 mm` max |

---

## 4. Geometric & Dimensional Specification

The geometry is a **4-fold symmetric ($D_4$)** constant-section `20 × 20 mm` extruded T-slot structural profile (`Z = 0` to `10.0 mm` nominal slice) featuring four external T-slots, rounded `R5.0 mm` outer corners, and a central 45°-rotated square ("diamond") through-bore.

| Feature / Dimension | Measured Value | Coordinate / Geometry Reference |
| :--- | :---: | :--- |
| **Envelope ($X \times Y \times Z$)** | `20.000 × 20.000 × 10.000 mm` | `X ∈ [-10, +10]`, `Y ∈ [-10, +10]`, `Z ∈ [0, +10] mm` |
| **Outer Corner Radius** | `R5.000 mm` | `4×` quarter-cylinders centered at `(±5.0, ±5.0) mm` |
| **T-Slot Count & Orientation** | `4×` (at `0°`, `90°`, `180°`, `270°`) | Centered on each `±X` and `±Y` face |
| **T-Slot Mouth (Opening) Width** | `4.000 mm` | `±2.000 mm` about each slot centerline |
| **T-Slot Lip Thickness** | `3.000 mm` | Outer face (`±10.0 mm`) to undercut shoulder (`±7.0 mm`) |
| **T-Slot Inner Cavity Width** | `6.000 mm` | `±3.000 mm` about each slot centerline |
| **T-Slot Inner Cavity Depth** | `2.000 mm` | Undercut shoulder (`±7.0 mm`) to slot floor (`±5.0 mm`) |
| **T-Slot Total Depth** | `5.000 mm` | Outer face (`±10.0 mm`) to slot floor (`±5.0 mm`) |
| **T-Slot Internal Root Fillet** | `R1.000 mm` | `8×` fillets centered at `(±2.0, ±6.0)` and `(±6.0, ±2.0) mm` |
| **Central Bore Shape** | `45°`-rotated square (diamond) | Through-bore spanning `Z = 0..10 mm` |
| **Central Bore Across-Flats** | `4.002 mm` (`4.0022 mm`) | Parallel opposing bore faces (OCCT `distToShape`) |
| **Central Bore Diagonal (Corner-to-Corner)** | `5.660 mm` | Vertices at `(±2.830, 0)` and `(0, ±2.830) mm` |
| **Min. Wall: Bore Vertex to Slot Floor** | `2.170 mm` | `5.000 - 2.830 mm` (governing minimum web thickness) |
| **Min. Wall: Bore Face to Slot R1.0 Fillet** | `2.951 mm` | Normal clearance from diagonal bore wall to `R1.0` root |
| **Min. Wall: Outer R5.0 Corner to Slot Undercut** | `3.606 mm` (`3.6056 mm`) | `(±5, ±10)` / `(±10, ±5)` tangent to `(±3, ±7)` / `(±7, ±3)` undercut |

---

## 5. Exact Sectional & Mass Properties

All 2D cross-sectional and 3D solid inertial properties below are computed directly by OpenCASCADE `8.0.1` (`Area`, `Volume`, `MatrixOfInertia`, `PrincipalProperties`) and cross-checked between the 2D `Z=0` section face and the 3D `10 mm` solid (`ΔI_xx < 6 × 10⁻¹² mm⁴`).

| Property | Symbol | Exact Value | Equivalent Unit |
| :--- | :---: | :---: | :---: |
| **Cross-Sectional Area** | $A$ | `268.2388 mm²` | `2.6824 cm²` |
| **Outer Profile Perimeter** | $P_{\text{outer}}$ | `123.9823 mm` | `12.3982 cm` |
| **Inner Bore Perimeter** | $P_{\text{inner}}$ | `16.0089 mm` | `1.6009 cm` |
| **Total Section Perimeter** | $P$ | `139.9912 mm` | `13.9991 cm` |
| **Volume (10 mm slice)** | $V$ | `2,682.3883 mm³` | `2.6824 cm³` |
| **Surface Area (10 mm slice)** | $S$ | `1,936.3896 mm²` | `19.3639 cm²` |
| **Center of Mass** | $\text{CoM}$ | `(0.000, 0.000, 5.000) mm` | Centroidal |
| **Area Moment of Inertia ($X, Y$)** | $I_{xx} = I_{yy}$ | `8,901.754 mm⁴` | `0.8902 cm⁴` |
| **Polar Area Moment of Inertia** | $I_p = I_{xx} + I_{yy}$ | `17,803.508 mm⁴` | `1.7804 cm⁴` |
| **Elastic Section Modulus ($X, Y$)** | $W_{xx} = W_{yy}$ | `890.175 mm³` | `0.8902 cm³` |
| **2D Radius of Gyration ($X, Y$)** | $r_x = r_y$ | `5.761 mm` | `0.5761 cm` |
| **3D Principal Moments (unit $\rho$)** | $I_{1,2,3}$ | `178,035.079`, `111,370.775`, `111,370.775 mm⁵` | About CoM |
| **3D Principal Radii of Gyration** | $R_{1,2,3}$ | `8.147`, `6.444`, `6.444 mm` | About CoM |

---

## 6. Candidate Reference Materials & Analytical Beam Performance

> [!NOTE]
> **Reference Baselines Only (No Material Assigned in STEP):** Because `Frame1-S1.step` carries no material metadata, the metrics below evaluate five common structural extrusion and additive manufacturing candidate materials using exact OCCT section properties ($A, I_{xx}, W_{xx}$) and **analytical Euler-Bernoulli beam theory**. These are hand-calculation baselines—not FEA results—and neglect transverse shear, local flange bending, and T-slot stress concentrations.

| Candidate Material | $\rho$ ($\text{kg/m}^3$) | $E$ ($\text{GPa}$) | $\sigma_y$ ($\text{MPa}$) | 10 mm Slice Mass ($\text{g}$) | Linear Mass ($\text{kg/m}$) | Axial Rigidity $EA$ ($\text{kN}$) | Flexural Rigidity $EI$ ($\text{N}\cdot\text{m}^2$) | Yield Moment $M_y$ ($\text{N}\cdot\text{m}$) | Cantilever $\delta$ @ `100 N, 0.5 m` ($\text{mm}$) | Cantilever $\sigma_{\max}$ @ `100 N, 0.5 m` ($\text{MPa}$) | Cantilever Yield Load $F_y$ @ `0.5 m` ($\text{N}$) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Aluminum 6063-T5** | `2,700` | `68.9` | `145` | `7.242` | `0.7242` | `18,481.7` | `613.33` | `129.08` | `6.794` | `56.17` | `258.15` |
| **Aluminum 6063-T6** | `2,700` | `68.9` | `214` | `7.242` | `0.7242` | `18,481.7` | `613.33` | `190.50` | `6.794` | `56.17` | `381.00` |
| **Aluminum 6061-T6** | `2,700` | `68.9` | `276` | `7.242` | `0.7242` | `18,481.7` | `613.33` | `245.69` | `6.794` | `56.17` | `491.38` |
| **PETG (100% solid)** | `1,270` | `2.1` | `50` | `3.407` | `0.3407` | `563.3` | `18.69` | `44.51` | `222.892`\* | `56.17`\* | `89.02` |
| **PA12-CF (Carbon-Filled Nylon)** | `1,200` | `6.5` | `75` | `3.219` | `0.3219` | `1,743.6` | `57.86` | `66.76` | `72.011` | `56.17` | `133.53` |

\* *Note for PETG at `100 N` over `0.5 m`: linear bending stress (`56.17 MPa`) exceeds nominal yield (`50 MPa`), and large-deflection nonlinearity applies (`δ = 222.89 mm > L/10`).*

---

## 7. Engineering Findings, Hardware Compatibility & DFM Review

> [!WARNING]
> **Non-Standard 2020 T-Slot & Fastener Compatibility:** Standard commercial `2020` T-slot extrusions (e.g., Bosch/Misumi/80-20 2020 series) typically use a `5.2–6.2 mm` slot opening and `~10–11 mm` inner cavity width sized for M5 T-nuts. **`Frame1-S1` has a `4.00 mm` slot mouth, `6.00 mm` inner cavity width, and `2.00 mm` cavity depth**—closer to miniature `1515` or custom narrow-slot hardware. Standard M5 2020 T-nuts/hammer nuts will **not** fit; use M3/M4 narrow-profile T-nuts (`≤ 5.8 mm` width, `≤ 1.8 mm` flange thickness) or custom printed/machined inserts.

1. **Central Diamond Bore (`4.002 mm` across flats, `5.66 mm` diagonal):**
   - Unlike standard circular center bores (`Ø4.2 mm` or `Ø5.0 mm` for direct M5/M6 end-tapping), the 45°-rotated square passage cannot be directly tapped with standard M5/M6 end-fasteners without pre-drilling.
   - It is well-suited for a keyed `4.0 mm` square shaft/alignment pin, captive square insert, or internal cable routing (`Ø4.0 mm` max inscribed circle).
2. **Sharp Internal Corner Stress Concentrations:**
   - The 8 outer undercut shoulders at `(±3.0, ±7.0)` / `(±7.0, ±3.0)` and the 4 diamond bore vertices at `(±2.83, 0)` / `(0, ±2.83)` have `0 mm` fillets (sharp `90°` internal edges).
   - Under T-nut pull-out loads, torsion, or cyclic vibration, these corners act as stress risers; for aluminum extrusion dies, sharp internal corners also accelerate die tongue wear. Adding `R0.3–R0.5 mm` fillets at the undercut shoulders and bore vertices is recommended for production tooling.
3. **Wall Thickness Uniformity & Manufacturability:**
   - The minimum web thickness of `2.170 mm` (bore vertex to T-slot floor) and `3.000 mm` T-slot lip are well-proportioned for **aluminum hot extrusion** (`> 1.2–1.5 mm` typical minimum wall for 6063) and **FDM/SLS additive manufacturing** (supports `≥ 4–5` perimeters with a `0.4 mm` nozzle).
   - When printing vertically along `Z`, no overhanging bridges exist; however, the `4.00 mm` T-slot cavity and `2.17 mm` webs should be printed with `100%` infill or `≥ 4` walls if clamping T-nuts against the `3.0 mm` lip.
4. **As-Modeled Slice Length & Tolerancing:**
   - The STEP file represents a `10.000 mm` nominal extruded length (`Z = 0..10 mm`). For cut-to-length production bars, specify end-squareness and length tolerance (e.g., `EN 755-9` / `ISO 2768-mK` or `±0.2 mm` precision miter cut) alongside anodizing thickness allowance (`10–15 µm` clear anodize reduces slot clearances by `20–30 µm`).

---

## 8. CAE / Simulation Readiness (`/cad-simulation`)

### Live Solver Availability Audit (`cae_solvers_entitlement_audit`)

| Solver Category | Status on Current Host | Notes |
| :--- | :--- | :--- |
| **Commercial CAE** (Ansys Mechanical/Fluent/AEDT, Abaqus, COMSOL, FloEFD, MATLAB) | **Not installed / Not reachable** | Local probes returned `installed: false`; paired Windows host timed out (`4.0s`) |
| **Open-Source FEA** (Gmsh CLI, CalculiX `ccx`) | **Not installed** | `occt_venv` / `gmsh` / `calculix_ccx` missing; no FEA solve executed (`STRICT_REAL_SOLVE = True`) |
| **Geometry & Visualization** (FreeCAD OCCT 8.0.1, Blender 5.0.1 Cycles) | **Active & Verified** | Used for all B-Rep metrology, STL validation, and studio renders above |

### Recommended FEA Simulation Setup (Ready for CalculiX / Ansys / Abaqus)

Once a target beam length $L$, material, and solver (`calculix_gmsh_run_fea` or commercial MAPDL/Abaqus) are provisioned, use the following mesh and boundary-condition specification:

1. **Discretization & Mesh Controls:**
   - **Element Type:** 10-node quadratic tetrahedra (`C3D10` / `SOLID187`) to capture bending without shear locking and resolve stress gradients around the `R1.0 mm` fillets.
   - **Global Element Size:** `≤ 0.50 mm` across the cross-section (`≤ 1.0–2.0 mm` axial sweep for long beams $L \ge 200\text{ mm}$).
   - **Local Refinement:** `≤ 0.25 mm` around the `R1.0 mm` T-slot root fillets, `(±3, ±7)` undercut shoulders, and central diamond bore vertices (ensuring `≥ 4` quadratic elements across the `2.17 mm` minimum web).
2. **Priority Load Cases:**
   - **LC1 — Cantilever / 3-Point Bending (Global Stiffness & Root Bending):** Fixed `Z = 0` end face; transverse tip load $F_y$ (or $F_{45^\circ}$ diagonal check) at $Z = L$. Verify tip deflection against Euler-Bernoulli baseline and check `fea_trust` reaction-force equilibrium.
   - **LC2 — T-Slot Lip Pull-Out (`*CONTACT PAIR` / Bolt Preload):** Local `100 mm` segment fixed on opposing faces; rigid/steel T-nut bearing on the `(±3, ±7)` undercut shoulders pulled outward along `+X`/`+Y`. Quantifies local lip bending and stress concentration at the `R1.0` root vs sharp `(±3, ±7)` corner.
   - **LC3 — Axial Compression & Buckling (`*BUCKLE`):** Pinned/fixed end conditions under axial load to verify Euler critical load $P_{cr} = \pi^2 E I / (K L)^2$ and check for local flange crippling at high slenderness ratios.
   - **LC4 — Pure Torsion (`*STATIC`):** Fixed $Z = 0$ face; torque $T_z$ applied via rigid spider/RBE2 at $Z = L$ to extract numerical torsional constant $J$ (accounting for warping restraint and open-slot shear flow, where circular-approximation $I_p$ overpredicts torsional stiffness).

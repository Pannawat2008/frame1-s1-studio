import initWasm, {
  analyze_beam_json,
  audit_part_fdm_json,
  build_frame_json,
  export_bom_csv,
  export_connector_plate_stl,
  export_frame_stl,
  export_part_blueprint_svg,
  export_part_print_stl,
  export_part_stl,
  export_profile_dxf,
  generate_part_mesh_json,
  generate_part_print_mesh_json,
  get_catalog_json,
  get_preset_config_json,
} from "../wasm/frame_wasm";

export type PartId =
  | "profile_beam"
  | "corner_l_90"
  | "corner_cube_3way"
  | "diamond_key_pin"
  | "joiner_inline_t"
  | "tnut_narrow"
  | "end_cap"
  | "mounting_foot";

export type FramePreset =
  | "box_enclosure"
  | "open_workbench"
  | "portal_gantry"
  | "equipment_rack"
  | "l_frame"
  | "custom";

export type CornerStyle = "cube3_way" | "bracket_l90";
export type MaterialId = "al6063_t5" | "al6063_t6" | "al6061_t6" | "petg" | "pa12_cf";
export type SupportCondition = "cantilever" | "simply_supported" | "fixed_fixed";

export interface PartParams {
  length_mm: number;
  clearance_mm: number;
  thread: string;
  variant: string;
}

export interface FdmSettings {
  nozzle_mm: number;
  layer_height_mm: number;
  wall_loops: number;
  infill_pct: number;
  material_density_g_cm3: number;
  filament_dia_mm: number;
  cost_per_kg_usd: number;
}

export interface FdmPrintAudit {
  support_free: boolean;
  max_overhang_deg: number;
  unsupported_overhang_area_mm2: number;
  bed_contact_area_mm2: number;
  solid_volume_mm3: number;
  surface_area_mm2: number;
  effective_filament_volume_mm3: number;
  filament_mass_g: number;
  filament_length_m: number;
  estimated_print_min: number;
  support_waste_g: number;
  estimated_cost_usd: number;
  orientation_note: string;
  slicer_tip: string;
}

export interface FrameFdmSummary {
  connector_parts_count: number;
  connector_filament_g: number;
  connector_filament_m: number;
  connector_print_min: number;
  beams_filament_g: number;
  support_waste_g: number;
  all_connectors_support_free: boolean;
  slicer_note: string;
}

export interface ProfileMetadata {
  name: string;
  step_product_id: string;
  width_mm: number;
  outer_corner_r_mm: number;
  slot_mouth_mm: number;
  slot_lip_depth_mm: number;
  slot_cavity_w_mm: number;
  slot_cavity_d_mm: number;
  slot_total_depth_mm: number;
  slot_fillet_r_mm: number;
  bore_across_flats_mm: number;
  bore_diagonal_mm: number;
  min_web_mm: number;
  area_mm2: number;
  ixx_mm4: number;
  ip_mm4: number;
  wxx_mm3: number;
  radius_gyration_mm: number;
  hardware_note: string;
  dfm_note: string;
}

export interface MaterialSpec {
  id: MaterialId;
  label: string;
  density_kg_m3: number;
  youngs_modulus_gpa: number;
  yield_strength_mpa: number;
}

export interface CatalogEntry {
  id: PartId;
  name: string;
  category: string;
  summary: string;
  step_file: string;
  mating_interface: string;
  fdm_orientation: string;
  fdm_slicer_tip: string;
  supports_length: boolean;
  supports_clearance: boolean;
  supports_thread: boolean;
  supports_variant: boolean;
  default_params: PartParams;
}

export interface CatalogBundle {
  profile: ProfileMetadata;
  materials: MaterialSpec[];
  parts: CatalogEntry[];
}

export interface MeshData {
  positions: number[];
  normals: number[];
  indices: number[];
}

export interface SideSpec {
  enabled: boolean;
  intermediate_rails: number;
  gussets: boolean;
}

export interface SixSideConfig {
  bottom: SideSpec;
  top: SideSpec;
  front: SideSpec;
  back: SideSpec;
  left: SideSpec;
  right: SideSpec;
}

export interface FrameConfig {
  preset: FramePreset;
  width_x_mm: number;
  depth_y_mm: number;
  height_z_mm: number;
  corner_style: CornerStyle;
  material: MaterialId;
  design_load_n: number;
  clearance_mm: number;
  thread: string;
  include_feet: boolean;
  include_end_caps: boolean;
  sides: SixSideConfig;
}

export interface PartInstance {
  id: string;
  part_id: PartId;
  mesh_key: string;
  role: string;
  side: string;
  length_mm: number;
  position: [number, number, number];
  rotation_rad: [number, number, number];
}

export interface CutListItem {
  label: string;
  length_mm: number;
  quantity: number;
  total_length_mm: number;
  unit_mass_kg: number;
  subtotal_mass_kg: number;
}

export interface BomItem {
  part_code: string;
  name: string;
  category: string;
  spec: string;
  quantity: number;
}

export interface BeamAnalysis {
  material: MaterialSpec;
  support: SupportCondition;
  span_mm: number;
  load_n: number;
  beam_mass_kg: number;
  linear_mass_kg_m: number;
  axial_rigidity_ea_kn: number;
  flexural_rigidity_ei_nm2: number;
  yield_moment_nm: number;
  max_deflection_mm: number;
  max_bending_stress_mpa: number;
  safety_factor: number;
  yield_load_n: number;
  euler_buckling_pinned_n: number;
  method_note: string;
}

export interface FrameAssembly {
  config: FrameConfig;
  instances: PartInstance[];
  meshes: Record<string, MeshData>;
  cut_list: CutListItem[];
  bom: BomItem[];
  total_beam_length_m: number;
  total_beam_mass_kg: number;
  estimated_total_mass_kg: number;
  governing_beam_analysis: BeamAnalysis;
  fdm_summary: FrameFdmSummary;
}

let wasmReady: Promise<void> | null = null;

export async function ensureWasmReady(): Promise<void> {
  if (!wasmReady) {
    wasmReady = initWasm().then(() => undefined);
  }
  return wasmReady;
}

export async function probeLocalAxumApi(): Promise<boolean> {
  try {
    const controller = new AbortController();
    const timer = window.setTimeout(() => controller.abort(), 900);
    const res = await fetch("http://127.0.0.1:3001/api/health", {
      signal: controller.signal,
    });
    window.clearTimeout(timer);
    return res.ok;
  } catch {
    return false;
  }
}

export async function getCatalog(): Promise<CatalogBundle> {
  await ensureWasmReady();
  return JSON.parse(get_catalog_json()) as CatalogBundle;
}

export async function getPresetConfig(preset: FramePreset): Promise<FrameConfig> {
  await ensureWasmReady();
  return JSON.parse(get_preset_config_json(preset)) as FrameConfig;
}

export async function buildFrame(config: FrameConfig): Promise<FrameAssembly> {
  await ensureWasmReady();
  return JSON.parse(build_frame_json(JSON.stringify(config))) as FrameAssembly;
}

export async function generatePartMesh(partId: PartId, params: PartParams): Promise<MeshData> {
  await ensureWasmReady();
  return JSON.parse(generate_part_mesh_json(partId, JSON.stringify(params))) as MeshData;
}

export async function generatePartPrintMesh(partId: PartId, params: PartParams): Promise<MeshData> {
  await ensureWasmReady();
  return JSON.parse(generate_part_print_mesh_json(partId, JSON.stringify(params))) as MeshData;
}

export async function auditPartFdm(
  partId: PartId,
  params: PartParams,
  settings: Partial<FdmSettings> = {}
): Promise<FdmPrintAudit> {
  await ensureWasmReady();
  const full: FdmSettings = {
    nozzle_mm: 0.4,
    layer_height_mm: 0.2,
    wall_loops: 3,
    infill_pct: 20,
    material_density_g_cm3: 1.27,
    filament_dia_mm: 1.75,
    cost_per_kg_usd: 22.0,
    ...settings,
  };
  return JSON.parse(
    audit_part_fdm_json(partId, JSON.stringify(params), JSON.stringify(full))
  ) as FdmPrintAudit;
}

export async function exportPartStlBytes(partId: PartId, params: PartParams): Promise<Uint8Array> {
  await ensureWasmReady();
  return export_part_stl(partId, JSON.stringify(params));
}

export async function exportPartPrintStlBytes(partId: PartId, params: PartParams): Promise<Uint8Array> {
  await ensureWasmReady();
  return export_part_print_stl(partId, JSON.stringify(params));
}

export async function exportFrameStlBytes(config: FrameConfig): Promise<Uint8Array> {
  await ensureWasmReady();
  return export_frame_stl(JSON.stringify(config));
}

export async function exportConnectorPlateStlBytes(config: FrameConfig): Promise<Uint8Array> {
  await ensureWasmReady();
  return export_connector_plate_stl(JSON.stringify(config));
}

export async function exportProfileDxfText(): Promise<string> {
  await ensureWasmReady();
  return export_profile_dxf();
}

export async function exportPartBlueprintSvg(partId: PartId, params: PartParams): Promise<string> {
  await ensureWasmReady();
  return export_part_blueprint_svg(partId, JSON.stringify(params));
}

export async function exportBomCsvText(config: FrameConfig): Promise<string> {
  await ensureWasmReady();
  return export_bom_csv(JSON.stringify(config));
}

export async function analyzeBeam(
  spanMm: number,
  loadN: number,
  material: MaterialId,
  support: SupportCondition
): Promise<BeamAnalysis> {
  await ensureWasmReady();
  return JSON.parse(analyze_beam_json(spanMm, loadN, material, support)) as BeamAnalysis;
}

export function triggerDownload(data: BlobPart, filename: string, mime: string): void {
  const blob = new Blob([data], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

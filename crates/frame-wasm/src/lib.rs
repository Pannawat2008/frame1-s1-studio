use frame_core::export::{
    bom_to_csv, frame_connector_plate_stl, frame_to_binary_stl, mesh_to_binary_stl,
    part_to_blueprint_svg, profile_to_dxf_r12,
};
use frame_core::fdm::FdmSettings;
use frame_core::frame::{build_frame, FrameConfig, FramePreset};
use frame_core::mechanics::{all_materials, analyze_beam, MaterialId, SupportCondition};
use frame_core::parts::{
    audit_part_fdm, catalog, generate_part_mesh, generate_print_ready_mesh, PartId, PartParams,
};
use frame_core::profile::profile_metadata;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct CatalogBundle {
    profile: frame_core::profile::ProfileMetadata,
    materials: Vec<frame_core::mechanics::MaterialSpec>,
    parts: Vec<frame_core::parts::CatalogEntry>,
}

fn to_js_err<E: std::fmt::Display>(err: E) -> JsValue {
    JsValue::from_str(&err.to_string())
}

fn parse_part_params(params_json: &str) -> Result<PartParams, JsValue> {
    if params_json.trim().is_empty() {
        Ok(PartParams::default())
    } else {
        serde_json::from_str(params_json).map_err(to_js_err)
    }
}

#[wasm_bindgen]
pub fn get_catalog_json() -> Result<String, JsValue> {
    let bundle = CatalogBundle {
        profile: profile_metadata(),
        materials: all_materials(),
        parts: catalog(),
    };
    serde_json::to_string(&bundle).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn get_preset_config_json(preset_name: &str) -> Result<String, JsValue> {
    let preset: FramePreset = serde_json::from_str(&format!("\"{}\"", preset_name))
        .unwrap_or(FramePreset::BoxEnclosure);
    let cfg = FrameConfig::from_preset(preset);
    serde_json::to_string(&cfg).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn build_frame_json(config_json: &str) -> Result<String, JsValue> {
    let cfg: FrameConfig = serde_json::from_str(config_json).map_err(to_js_err)?;
    let asm = build_frame(&cfg);
    serde_json::to_string(&asm).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn generate_part_mesh_json(part_id: &str, params_json: &str) -> Result<String, JsValue> {
    let id = PartId::from_str_id(part_id).ok_or_else(|| JsValue::from_str("Unknown part_id"))?;
    let params = parse_part_params(params_json)?;
    let mesh = generate_part_mesh(id, &params);
    serde_json::to_string(&mesh).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn generate_part_print_mesh_json(part_id: &str, params_json: &str) -> Result<String, JsValue> {
    let id = PartId::from_str_id(part_id).ok_or_else(|| JsValue::from_str("Unknown part_id"))?;
    let params = parse_part_params(params_json)?;
    let mesh = generate_print_ready_mesh(id, &params);
    serde_json::to_string(&mesh).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn audit_part_fdm_json(
    part_id: &str,
    params_json: &str,
    settings_json: &str,
) -> Result<String, JsValue> {
    let id = PartId::from_str_id(part_id).ok_or_else(|| JsValue::from_str("Unknown part_id"))?;
    let params = parse_part_params(params_json)?;
    let settings: FdmSettings = if settings_json.trim().is_empty() {
        FdmSettings::default()
    } else {
        serde_json::from_str(settings_json).map_err(to_js_err)?
    };
    let audit = audit_part_fdm(id, &params, &settings);
    serde_json::to_string(&audit).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn export_part_stl(part_id: &str, params_json: &str) -> Result<Vec<u8>, JsValue> {
    let id = PartId::from_str_id(part_id).ok_or_else(|| JsValue::from_str("Unknown part_id"))?;
    let params = parse_part_params(params_json)?;
    let mesh = generate_part_mesh(id, &params);
    Ok(mesh_to_binary_stl(&mesh))
}

#[wasm_bindgen]
pub fn export_part_print_stl(part_id: &str, params_json: &str) -> Result<Vec<u8>, JsValue> {
    let id = PartId::from_str_id(part_id).ok_or_else(|| JsValue::from_str("Unknown part_id"))?;
    let params = parse_part_params(params_json)?;
    let mesh = generate_print_ready_mesh(id, &params);
    Ok(mesh_to_binary_stl(&mesh))
}

#[wasm_bindgen]
pub fn export_frame_stl(config_json: &str) -> Result<Vec<u8>, JsValue> {
    let cfg: FrameConfig = serde_json::from_str(config_json).map_err(to_js_err)?;
    Ok(frame_to_binary_stl(&cfg))
}

#[wasm_bindgen]
pub fn export_connector_plate_stl(config_json: &str) -> Result<Vec<u8>, JsValue> {
    let cfg: FrameConfig = serde_json::from_str(config_json).map_err(to_js_err)?;
    Ok(frame_connector_plate_stl(&cfg))
}

#[wasm_bindgen]
pub fn export_profile_dxf() -> String {
    profile_to_dxf_r12()
}

#[wasm_bindgen]
pub fn export_part_blueprint_svg(part_id: &str, params_json: &str) -> Result<String, JsValue> {
    let id = PartId::from_str_id(part_id).ok_or_else(|| JsValue::from_str("Unknown part_id"))?;
    let params = parse_part_params(params_json)?;
    Ok(part_to_blueprint_svg(id, &params))
}

#[wasm_bindgen]
pub fn export_bom_csv(config_json: &str) -> Result<String, JsValue> {
    let cfg: FrameConfig = serde_json::from_str(config_json).map_err(to_js_err)?;
    let asm = build_frame(&cfg);
    Ok(bom_to_csv(&asm))
}

#[wasm_bindgen]
pub fn analyze_beam_json(
    span_mm: f64,
    load_n: f64,
    material: &str,
    support: &str,
) -> Result<String, JsValue> {
    let mat: MaterialId = serde_json::from_str(&format!("\"{}\"", material)).map_err(to_js_err)?;
    let sup: SupportCondition =
        serde_json::from_str(&format!("\"{}\"", support)).map_err(to_js_err)?;
    let res = analyze_beam(span_mm, load_n, mat, sup);
    serde_json::to_string(&res).map_err(to_js_err)
}

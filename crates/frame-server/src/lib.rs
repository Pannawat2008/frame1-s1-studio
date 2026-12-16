use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use frame_core::export::{
    bom_to_csv, frame_connector_plate_stl, frame_to_binary_stl, mesh_to_binary_stl,
    part_to_blueprint_svg, profile_to_dxf_r12,
};
use frame_core::fdm::FdmSettings;
use frame_core::frame::{build_frame, FrameConfig};
use frame_core::mechanics::{all_materials, analyze_beam, MaterialId, SupportCondition};
use frame_core::parts::{
    audit_part_fdm, catalog, generate_part_mesh, generate_print_ready_mesh, PartId, PartParams,
};
use frame_core::profile::profile_metadata;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub cad_step_dir: Arc<PathBuf>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    engine: &'static str,
    version: &'static str,
    profile_name: &'static str,
    area_mm2: f64,
    ixx_mm4: f64,
    step_files_count: usize,
}

#[derive(Serialize)]
struct CatalogResponse {
    profile: frame_core::profile::ProfileMetadata,
    materials: Vec<frame_core::mechanics::MaterialSpec>,
    parts: Vec<frame_core::parts::CatalogEntry>,
}

#[derive(Deserialize)]
pub struct BeamQuery {
    pub span_mm: f64,
    pub load_n: f64,
    #[serde(default)]
    pub material: MaterialId,
    #[serde(default)]
    pub support: SupportCondition,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct PartQueryParams {
    pub length_mm: Option<f64>,
    pub clearance_mm: Option<f64>,
    pub thread: Option<String>,
    pub variant: Option<String>,
}

impl PartQueryParams {
    fn into_part_params(self) -> PartParams {
        let mut p = PartParams::default();
        if let Some(v) = self.length_mm {
            p.length_mm = v;
        }
        if let Some(v) = self.clearance_mm {
            p.clearance_mm = v;
        }
        if let Some(v) = self.thread {
            p.thread = v;
        }
        if let Some(v) = self.variant {
            p.variant = v;
        }
        p
    }
}

pub fn create_router(cad_step_dir: PathBuf) -> Router {
    let state = AppState {
        cad_step_dir: Arc::new(cad_step_dir),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/health", get(health))
        .route("/api/catalog", get(get_catalog))
        .route("/api/frame/build", post(post_frame_build))
        .route("/api/frame/bom.csv", post(post_frame_bom_csv))
        .route("/api/frame/export.stl", post(post_frame_stl))
        .route("/api/frame/print-plate.stl", post(post_frame_print_plate_stl))
        .route("/api/analysis/beam", post(post_beam_analysis))
        .route("/api/parts/{id}/stl", get(get_part_stl))
        .route("/api/parts/{id}/print.stl", get(get_part_print_stl))
        .route("/api/parts/{id}/fdm", get(get_part_fdm))
        .route("/api/parts/{id}/dxf", get(get_part_dxf))
        .route("/api/parts/{id}/blueprint.svg", get(get_part_blueprint_svg))
        .route("/api/parts/{id}/step", get(get_part_step))
        .layer(cors)
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let meta = profile_metadata();
    let step_count = std::fs::read_dir(state.cad_step_dir.as_ref())
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("step"))
                .count()
        })
        .unwrap_or(0);

    Json(HealthResponse {
        status: "ok",
        engine: "frame-server-axum",
        version: env!("CARGO_PKG_VERSION"),
        profile_name: meta.name,
        area_mm2: meta.area_mm2,
        ixx_mm4: meta.ixx_mm4,
        step_files_count: step_count,
    })
}

async fn get_catalog() -> impl IntoResponse {
    Json(CatalogResponse {
        profile: profile_metadata(),
        materials: all_materials(),
        parts: catalog(),
    })
}

async fn post_frame_build(Json(cfg): Json<FrameConfig>) -> impl IntoResponse {
    Json(build_frame(&cfg))
}

async fn post_frame_bom_csv(Json(cfg): Json<FrameConfig>) -> impl IntoResponse {
    let asm = build_frame(&cfg);
    let csv = bom_to_csv(&asm);
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"frame1-s1-bom.csv\""),
        ],
        csv,
    )
}

async fn post_frame_stl(Json(cfg): Json<FrameConfig>) -> impl IntoResponse {
    let stl = frame_to_binary_stl(&cfg);
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "model/stl"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"frame1-s1-assembly.stl\""),
        ],
        stl,
    )
}

async fn post_frame_print_plate_stl(Json(cfg): Json<FrameConfig>) -> impl IntoResponse {
    let stl = frame_connector_plate_stl(&cfg);
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "model/stl"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"frame1-s1-connector-plate.stl\""),
        ],
        stl,
    )
}

async fn post_beam_analysis(Json(q): Json<BeamQuery>) -> impl IntoResponse {
    Json(analyze_beam(q.span_mm, q.load_n, q.material, q.support))
}

async fn get_part_stl(
    Path(id): Path<String>,
    Query(q): Query<PartQueryParams>,
) -> impl IntoResponse {
    let Some(part_id) = PartId::from_str_id(&id) else {
        return (StatusCode::NOT_FOUND, "Unknown part id").into_response();
    };
    let mesh = generate_part_mesh(part_id, &q.into_part_params());
    let stl = mesh_to_binary_stl(&mesh);
    let disp = format!("attachment; filename=\"{}.stl\"", id);
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "model/stl".to_string()),
            (header::CONTENT_DISPOSITION, disp),
        ],
        stl,
    )
        .into_response()
}

async fn get_part_print_stl(
    Path(id): Path<String>,
    Query(q): Query<PartQueryParams>,
) -> impl IntoResponse {
    let Some(part_id) = PartId::from_str_id(&id) else {
        return (StatusCode::NOT_FOUND, "Unknown part id").into_response();
    };
    let mesh = generate_print_ready_mesh(part_id, &q.into_part_params());
    let stl = mesh_to_binary_stl(&mesh);
    let disp = format!("attachment; filename=\"{}_print_ready.stl\"", id);
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "model/stl".to_string()),
            (header::CONTENT_DISPOSITION, disp),
        ],
        stl,
    )
        .into_response()
}

async fn get_part_fdm(
    Path(id): Path<String>,
    Query(q): Query<PartQueryParams>,
) -> impl IntoResponse {
    let Some(part_id) = PartId::from_str_id(&id) else {
        return (StatusCode::NOT_FOUND, "Unknown part id").into_response();
    };
    let audit = audit_part_fdm(part_id, &q.into_part_params(), &FdmSettings::default());
    Json(audit).into_response()
}

async fn get_part_dxf(Path(id): Path<String>) -> impl IntoResponse {
    if PartId::from_str_id(&id).is_none() {
        return (StatusCode::NOT_FOUND, "Unknown part id").into_response();
    }
    let dxf = profile_to_dxf_r12();
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/dxf"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"Frame1-S1_flat.dxf\""),
        ],
        dxf,
    )
        .into_response()
}

async fn get_part_blueprint_svg(
    Path(id): Path<String>,
    Query(q): Query<PartQueryParams>,
) -> impl IntoResponse {
    let Some(part_id) = PartId::from_str_id(&id) else {
        return (StatusCode::NOT_FOUND, "Unknown part id").into_response();
    };
    let svg = part_to_blueprint_svg(part_id, &q.into_part_params());
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        svg,
    )
        .into_response()
}

async fn get_part_step(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let Some(part_id) = PartId::from_str_id(&id) else {
        return (StatusCode::NOT_FOUND, "Unknown part id").into_response();
    };
    let filename = format!("{}.step", part_id.as_str());
    let path = state.cad_step_dir.join(&filename);
    match std::fs::read(&path) {
        Ok(bytes) => {
            let disp = format!("attachment; filename=\"{}\"", filename);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/step".to_string()),
                    (header::CONTENT_DISPOSITION, disp),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => (
            StatusCode::NOT_FOUND,
            format!("STEP asset {} not found in {}", filename, state.cad_step_dir.display()),
        )
            .into_response(),
    }
}

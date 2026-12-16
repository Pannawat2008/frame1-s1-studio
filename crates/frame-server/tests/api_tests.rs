use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use frame_core::frame::FrameConfig;
use frame_server::create_router;
use http_body_util::BodyExt;
use std::path::PathBuf;
use tower::ServiceExt;

#[tokio::test]
async fn health_and_catalog_routes_return_200() {
    let app = create_router(PathBuf::from("cad/parts"));

    let res = app
        .clone()
        .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["profile_name"], "Frame1-S1");

    let res_cat = app
        .oneshot(Request::builder().uri("/api/catalog").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res_cat.status(), StatusCode::OK);
    let body_cat = res_cat.into_body().collect().await.unwrap().to_bytes();
    let json_cat: serde_json::Value = serde_json::from_slice(&body_cat).unwrap();
    assert_eq!(json_cat["parts"].as_array().unwrap().len(), 8);
}

#[tokio::test]
async fn frame_build_bom_stl_and_part_routes_work() {
    let app = create_router(PathBuf::from("cad/parts"));
    let cfg_json = serde_json::to_string(&FrameConfig::default()).unwrap();

    let res_build = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/frame/build")
                .header("content-type", "application/json")
                .body(Body::from(cfg_json.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_build.status(), StatusCode::OK);

    let res_csv = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/frame/bom.csv")
                .header("content-type", "application/json")
                .body(Body::from(cfg_json.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_csv.status(), StatusCode::OK);

    let res_stl = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/parts/corner_cube_3way/stl?clearance_mm=0.20")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_stl.status(), StatusCode::OK);
    let stl_bytes = res_stl.into_body().collect().await.unwrap().to_bytes();
    assert!(stl_bytes.len() > 84);

    let res_svg = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/parts/tnut_narrow/blueprint.svg?thread=M4")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_svg.status(), StatusCode::OK);

    let res_dxf = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/parts/profile_beam/dxf")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_dxf.status(), StatusCode::OK);

    let res_fdm = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/parts/corner_cube_3way/fdm")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_fdm.status(), StatusCode::OK);
    let fdm_bytes = res_fdm.into_body().collect().await.unwrap().to_bytes();
    let fdm_json: serde_json::Value = serde_json::from_slice(&fdm_bytes).unwrap();
    assert_eq!(fdm_json["support_free"], true);

    let res_plate = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/frame/print-plate.stl")
                .header("content-type", "application/json")
                .body(Body::from(cfg_json))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_plate.status(), StatusCode::OK);
}

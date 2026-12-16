use frame_server::create_router;
use std::net::SocketAddr;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3001);

    let step_dir = std::env::var("CAD_STEP_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("cad/parts"));

    let app = create_router(step_dir.clone());
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!(
        "Frame1-S1 Rust Axum API listening on http://127.0.0.1:{} (STEP dir: {})",
        port,
        step_dir.display()
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("Axum server exited with error");
}

use axum::{routing::get, Json, Router};
use serde::Serialize;
use crate::config::Config;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

async fn health(_: axum::extract::State<Config>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub fn router() -> Router<Config> {
    Router::new().route("/health", get(health))
}
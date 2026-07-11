use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Router;
use serde_json::json;

use crate::controllers;

async fn fallback() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        [(header::CONTENT_TYPE, "application/json")],
        json!({ "error": "not found" }).to_string(),
    )
}

pub fn router() -> Router {
    let api = Router::new()
        .route("/health", get(controllers::health))
        .route("/files", get(controllers::list))
        .route("/presign", post(controllers::presign))
        .route("/upload", post(controllers::upload))
        .route(
            "/files/{*key}",
            get(controllers::download).delete(controllers::delete),
        );

    Router::new()
        .merge(api.clone())
        .nest("/api", api)
        .fallback(fallback)
}

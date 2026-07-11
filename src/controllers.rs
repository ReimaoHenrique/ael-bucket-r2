use axum::extract::{Json, Multipart, Path};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::r2;

impl IntoResponse for r2::AppError {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            [(header::CONTENT_TYPE, "application/json")],
            json!({ "error": self.to_string() }).to_string(),
        )
            .into_response()
    }
}

fn json_response(status: StatusCode, value: serde_json::Value) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "application/json")],
        value.to_string(),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct PresignBody {
    key: String,
    #[serde(default)]
    content_type: Option<String>,
}

pub async fn health() -> Response {
    json_response(StatusCode::OK, json!({ "ok": true, "bucket": r2::bucket() }))
}

pub async fn list() -> Result<Response, r2::AppError> {
    let files = r2::list_files().await?;
    Ok(json_response(StatusCode::OK, json!({ "files": files })))
}

pub async fn presign(Json(body): Json<PresignBody>) -> Result<Response, r2::AppError> {
    let ct = body
        .content_type
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let url = r2::presign_put(&body.key, &ct).await?;
    Ok(json_response(StatusCode::OK, json!({ "url": url })))
}

pub async fn upload(mut multipart: Multipart) -> Result<Response, r2::AppError> {
    while let Some(field) = multipart.next_field().await? {
        if let Some(filename) = field.file_name().map(|s| s.to_string()) {
            let ct = field
                .content_type()
                .map(|s| s.to_string())
                .unwrap_or_else(|| "application/octet-stream".to_string());

            let data = field.bytes().await?;
            r2::upload(&filename, &ct, data.to_vec()).await?;
            return Ok(json_response(
                StatusCode::OK,
                json!({ "ok": true, "key": filename }),
            ));
        }
    }

    Ok(json_response(
        StatusCode::BAD_REQUEST,
        json!({ "error": "nenhum arquivo enviado" }),
    ))
}

pub async fn download(Path(key): Path<String>) -> Result<Response, r2::AppError> {
    match r2::download(&key).await {
        Ok(obj) => {
            let mut builder = Response::builder().status(StatusCode::OK);
            if let Some(ct) = obj.content_type {
                builder = builder.header(header::CONTENT_TYPE, ct);
            }
            if let Some(len) = obj.content_length {
                builder = builder.header(header::CONTENT_LENGTH, len.to_string());
            }
            Ok(builder.body(axum::body::Body::from(obj.bytes)).unwrap())
        }
        Err(_) => Ok(json_response(
            StatusCode::NOT_FOUND,
            json!({ "error": "nao encontrado" }),
        )),
    }
}

pub async fn delete(Path(key): Path<String>) -> Result<Response, r2::AppError> {
    r2::delete(&key).await?;
    Ok(json_response(StatusCode::OK, json!({ "ok": true })))
}

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    Http(reqwest::Error),
    Json(serde_json::Error),
    Io(std::io::Error),
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::Http(e)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Json(e)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Http(e) if e.is_decode() => (
                StatusCode::BAD_GATEWAY,
                format!("Upstream returned and error: {}", e),
            ),

            AppError::Http(e) => (
                StatusCode::BAD_GATEWAY,
                format!("Failed to fetch upstream: {}", e),
            ),

            AppError::Json(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to serialize data: {}", e),
            ),

            AppError::Io(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to write data: {}", e),
            ),
        };

        eprintln!("error: {message}");
            (status, Json(json!({"error": message}))).into_response()
    }
}
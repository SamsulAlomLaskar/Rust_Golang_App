use axum::{extract::State, http::StatusCode, Json};
use reqwest::Client;

use serde_json::{json, Value};
use crate::{errors::AppError, models::Post, services, storage};

pub async fn fetch(State(client): State<Client>) -> Result<Json<Vec<Post>>, AppError>{
    let posts = services::fetch_all_posts(&client).await?;  

    storage::save_posts(&posts).await?;
    Ok(Json(posts))
}

pub async fn not_found() -> (StatusCode, Json<Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(json!({"error": "Route not found"})),
    )
}

pub async fn method_not_allowed() -> (StatusCode, Json<Value>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(json!({"error": "Method not allowed"})),
    )
}
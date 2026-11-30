use axum::{extract::State, Json};
use reqwest::Client;

use crate::{errors::AppError, models::POST, services, storage};

pub async fn fetch(State(client): State<Client>) -> Result<Json<Vec<POST>>, AppError>{
    let posts = services::fetch_all_posts(&client).await?;  

    storage::save_posts(&posts).await?;
    Ok(Json(posts))
}
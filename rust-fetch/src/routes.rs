use axum::{routing::get, Router};
use reqwest::Client;

use crate::handlers;

pub fn create_router(client: Client) -> Router {
    Router::new()
        .route("/fetch", get(handlers::fetch))
        .fallback(handlers::not_found)
        .with_state(client)
}
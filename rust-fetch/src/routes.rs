use axum::{routing::get, Router};
use reqwest::Client;

use crate::handlers;

pub fn create_router(client: Client) -> Router {
    Router::new()
        .route("/fetch", get(handlers::fetch))
        .method_not_allowed_fallback(handlers::method_not_allowed)
        .fallback(handlers::not_found)
        .with_state(client)
}
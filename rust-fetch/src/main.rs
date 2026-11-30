mod config;
mod errors;
mod handlers;
mod storage;
mod routes;
mod services;
mod models;

#[tokio::main]
async fn main() {
    let client = reqwest::Client::builder().timeout(config::REQUEST_TIMEOUT).build().expect("Failed to create HTTP client");

    let app = routes::create_router(client);

    let listener = tokio::net::TcpListener::bind(config::PORT).await.expect("Failed to bind to PORT");

    println!("rust-fetch listening on {}", config::PORT);

    axum::serve(listener, app).await.expect("Failed to serve");
}
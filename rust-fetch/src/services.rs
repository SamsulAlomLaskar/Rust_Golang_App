use reqwest::Client;

use crate::{config::POSTS_API, errors::AppError, models::POST};

async fn fetch_posts(client: &Client, url: &str) -> Result<POST, AppError> {
    let post = client.get(url)
                .send().await?
                .error_for_status()?
                .json::<POST>()
                .await?;
    Ok(post)
}

// fetches all posts concurrently & returns them as one collection
pub async fn fetch_all_posts(client: &Client) -> Result<Vec<POST>, AppError> {
    let (first, second) = tokio::try_join!(
        fetch_posts(client, POSTS_API[0]),
        fetch_posts(client, POSTS_API[1]),
    )?;
    Ok(vec![first, second])
}
use std::path::Path;

use crate::{config::FILE_PATH, errors::AppError, models::Post};

// Serializes posts and write it to the posts.json
pub async fn save_posts(posts: &[Post]) -> Result<(), AppError> {
    let bytes = serde_json::to_vec_pretty(posts)?;

    if let Some(dir) = Path::new(FILE_PATH).parent() {
        tokio::fs::create_dir_all(dir).await?;
    }

    tokio::fs::write(FILE_PATH, bytes).await?;
    Ok(())
}
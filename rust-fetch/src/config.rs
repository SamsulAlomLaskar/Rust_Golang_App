use std::time::Duration;

pub const PORT: &str = "0.0.0.0:8081";
pub const FILE_PATH: &str = "../data/posts.json";
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

pub const POSTS_API: [&str; 2] = [
    "https://jsonplaceholder.typicode.com/posts/1",
    "https://jsonplaceholder.typicode.com/posts/2",
];
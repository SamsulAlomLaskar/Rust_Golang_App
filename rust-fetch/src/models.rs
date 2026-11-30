use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct POST {
    pub user_id: u32,
    pub id: u32,
    pub title: String,
    pub body: String,
}
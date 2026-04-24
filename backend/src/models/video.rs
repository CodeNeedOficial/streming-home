use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Video {
    pub id: String,
    pub library_id: String,
    pub title: String,
    pub file_path: String,
    pub extension: String,
    pub size_bytes: i64,
    pub created_at: String,
    pub updated_at: String,
}

use std::path::PathBuf;
use std::sync::Arc;

use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub media_root: Arc<PathBuf>,
}

impl AppState {
    pub fn new(pool: SqlitePool, media_root: impl Into<PathBuf>) -> Self {
        Self {
            pool,
            media_root: Arc::new(media_root.into()),
        }
    }
}

use axum::{extract::State, routing::post, Json, Router};

use crate::error::AppResult;
use crate::services::scanner::{scan_all, ScanReport};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/scan", post(trigger_scan))
}

async fn trigger_scan(State(state): State<AppState>) -> AppResult<Json<ScanReport>> {
    let report = scan_all(&state.pool).await?;
    Ok(Json(report))
}

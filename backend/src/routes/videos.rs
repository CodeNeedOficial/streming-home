use std::path::PathBuf;

use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::models::Video;
use crate::services::paths::ensure_inside_libraries;
use crate::services::streamer::serve_file_with_range;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/videos", get(list))
        .route("/videos/:id", get(get_one))
        .route("/videos/:id/stream", get(stream))
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    q: Option<String>,
    library_id: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    Query(params): Query<ListQuery>,
) -> AppResult<Json<Vec<Video>>> {
    let mut sql = String::from(
        "SELECT id, library_id, title, file_path, extension, size_bytes, \
         created_at, updated_at FROM videos",
    );
    let mut clauses: Vec<&'static str> = Vec::new();
    if params.q.is_some() {
        clauses.push("title LIKE ?");
    }
    if params.library_id.is_some() {
        clauses.push("library_id = ?");
    }
    if !clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&clauses.join(" AND "));
    }
    sql.push_str(" ORDER BY title COLLATE NOCASE ASC");

    let mut query = sqlx::query_as::<_, Video>(&sql);
    if let Some(q) = params.q.as_ref() {
        query = query.bind(format!("%{}%", q));
    }
    if let Some(lib) = params.library_id.as_ref() {
        query = query.bind(lib);
    }
    let rows = query.fetch_all(&state.pool).await?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Video>> {
    let row: Option<Video> = sqlx::query_as(
        "SELECT id, library_id, title, file_path, extension, size_bytes, \
         created_at, updated_at FROM videos WHERE id = ?1",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?;
    row.map(Json).ok_or(AppError::NotFound)
}

async fn stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let video: Video = sqlx::query_as(
        "SELECT id, library_id, title, file_path, extension, size_bytes, \
         created_at, updated_at FROM videos WHERE id = ?1",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;

    let lib_paths: Vec<String> =
        sqlx::query_scalar("SELECT path FROM libraries")
            .fetch_all(&state.pool)
            .await?;
    let lib_paths_pb: Vec<PathBuf> = lib_paths.into_iter().map(PathBuf::from).collect();

    let safe_path = ensure_inside_libraries(
        std::path::Path::new(&video.file_path),
        &lib_paths_pb,
    )?;

    serve_file_with_range(&safe_path, &headers).await
}

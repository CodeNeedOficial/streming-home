use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete as delete_route, get},
    Json, Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::Library;
use crate::services::paths::canonicalize_library_path;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/libraries", get(list).post(create))
        .route("/libraries/:id", delete_route(remove))
}

async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<Library>>> {
    let rows: Vec<Library> = sqlx::query_as(
        "SELECT id, path, created_at FROM libraries ORDER BY created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
struct CreateLibraryBody {
    path: String,
}

async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateLibraryBody>,
) -> AppResult<(StatusCode, Json<Library>)> {
    let canonical = canonicalize_library_path(&body.path, &state.media_root)?;
    let canonical_str = canonical.to_string_lossy().to_string();

    let id = Uuid::new_v4().to_string();
    let inserted = sqlx::query_as::<_, Library>(
        r#"INSERT INTO libraries (id, path) VALUES (?1, ?2)
           RETURNING id, path, created_at"#,
    )
    .bind(&id)
    .bind(&canonical_str)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
            AppError::BadRequest("library path already registered".into())
        }
        other => AppError::Database(other),
    })?;

    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM libraries WHERE id = ?1")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

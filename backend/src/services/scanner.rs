use serde::Serialize;
use sqlx::SqlitePool;
use uuid::Uuid;
use walkdir::WalkDir;

use crate::error::AppResult;
use crate::services::paths::{file_extension, file_title, is_supported_video};

#[derive(Debug, Default, Serialize)]
pub struct ScanReport {
    pub libraries_scanned: usize,
    pub files_found: usize,
    pub files_added: usize,
    pub files_updated: usize,
    pub files_removed: usize,
}

pub async fn scan_all(pool: &SqlitePool) -> AppResult<ScanReport> {
    let libraries: Vec<(String, String)> =
        sqlx::query_as("SELECT id, path FROM libraries ORDER BY created_at")
            .fetch_all(pool)
            .await?;

    let mut report = ScanReport::default();

    for (library_id, library_path) in &libraries {
        report.libraries_scanned += 1;

        let mut seen_paths: Vec<String> = Vec::new();

        for entry in WalkDir::new(library_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if !is_supported_video(path) {
                continue;
            }
            report.files_found += 1;

            let canonical = match std::fs::canonicalize(path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let file_path_str = canonical.to_string_lossy().to_string();
            seen_paths.push(file_path_str.clone());

            let size_bytes = entry.metadata().map(|m| m.len() as i64).unwrap_or(0);
            let title = file_title(&canonical);
            let extension = file_extension(&canonical);

            let existing: Option<(String, i64)> =
                sqlx::query_as("SELECT id, size_bytes FROM videos WHERE file_path = ?1")
                    .bind(&file_path_str)
                    .fetch_optional(pool)
                    .await?;

            match existing {
                None => {
                    let id = Uuid::new_v4().to_string();
                    sqlx::query(
                        r#"INSERT INTO videos
                            (id, library_id, title, file_path, extension, size_bytes)
                           VALUES (?1, ?2, ?3, ?4, ?5, ?6)"#,
                    )
                    .bind(&id)
                    .bind(library_id)
                    .bind(&title)
                    .bind(&file_path_str)
                    .bind(&extension)
                    .bind(size_bytes)
                    .execute(pool)
                    .await?;
                    report.files_added += 1;
                }
                Some((id, prev_size)) if prev_size != size_bytes => {
                    sqlx::query(
                        r#"UPDATE videos
                             SET size_bytes = ?1, updated_at = datetime('now')
                           WHERE id = ?2"#,
                    )
                    .bind(size_bytes)
                    .bind(&id)
                    .execute(pool)
                    .await?;
                    report.files_updated += 1;
                }
                _ => {}
            }
        }

        // Remove records whose files no longer exist within this library.
        let db_rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, file_path FROM videos WHERE library_id = ?1",
        )
        .bind(library_id)
        .fetch_all(pool)
        .await?;

        for (video_id, file_path) in db_rows {
            if !seen_paths.iter().any(|p| p == &file_path) {
                sqlx::query("DELETE FROM videos WHERE id = ?1")
                    .bind(&video_id)
                    .execute(pool)
                    .await?;
                report.files_removed += 1;
            }
        }
    }

    Ok(report)
}

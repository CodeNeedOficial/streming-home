use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

pub const SUPPORTED_EXTENSIONS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "rmvb"];

pub fn is_supported_video(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => SUPPORTED_EXTENSIONS
            .iter()
            .any(|s| s.eq_ignore_ascii_case(ext)),
        None => false,
    }
}

/// Canonicalize a candidate library path and enforce that it lives under
/// `media_root`. Returns the canonical absolute path.
pub fn canonicalize_library_path(candidate: &str, media_root: &Path) -> AppResult<PathBuf> {
    if candidate.is_empty() {
        return Err(AppError::BadRequest("path must not be empty".into()));
    }
    let path = PathBuf::from(candidate);
    let canonical = std::fs::canonicalize(&path)
        .map_err(|_| AppError::BadRequest(format!("path does not exist: {}", candidate)))?;

    if !canonical.is_dir() {
        return Err(AppError::BadRequest(format!(
            "path is not a directory: {}",
            canonical.display()
        )));
    }

    let canonical_root = std::fs::canonicalize(media_root).map_err(|_| {
        AppError::Internal(format!(
            "media root is not accessible: {}",
            media_root.display()
        ))
    })?;

    if !canonical.starts_with(&canonical_root) {
        return Err(AppError::Forbidden(format!(
            "path must live under media root {}",
            canonical_root.display()
        )));
    }

    Ok(canonical)
}

/// Verify a video file is inside one of the registered library paths.
/// Protects against path traversal and DB-tampering edge cases.
pub fn ensure_inside_libraries<P: AsRef<Path>>(
    file_path: &Path,
    library_paths: &[P],
) -> AppResult<PathBuf> {
    let canonical_file = std::fs::canonicalize(file_path)
        .map_err(|_| AppError::NotFound)?;

    for lib in library_paths {
        if let Ok(canonical_lib) = std::fs::canonicalize(lib) {
            if canonical_file.starts_with(&canonical_lib) {
                return Ok(canonical_file);
            }
        }
    }
    Err(AppError::Forbidden(
        "file is not inside any registered library".into(),
    ))
}

pub fn file_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| path.display().to_string())
}

pub fn file_extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

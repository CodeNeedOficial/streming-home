use std::path::Path;

use axum::{
    body::Body,
    http::{header, HeaderMap, HeaderValue, Response, StatusCode},
};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio_util::io::ReaderStream;

use crate::error::{AppError, AppResult};

/// Parse an HTTP `Range: bytes=start-end` header.
/// Only single-range is supported, which matches all browsers for <video>.
fn parse_range(raw: &str, total_size: u64) -> Option<(u64, u64)> {
    let bytes = raw.strip_prefix("bytes=")?;
    let (start_s, end_s) = bytes.split_once('-')?;
    let start: u64 = if start_s.is_empty() {
        // Suffix form: "-N" means the last N bytes.
        let n: u64 = end_s.parse().ok()?;
        if n == 0 || n > total_size {
            0
        } else {
            total_size - n
        }
    } else {
        start_s.parse().ok()?
    };

    let end: u64 = if end_s.is_empty() || start_s.is_empty() {
        total_size.saturating_sub(1)
    } else {
        end_s.parse().ok()?
    };

    if start > end || end >= total_size {
        return None;
    }
    Some((start, end))
}

pub async fn serve_file_with_range(
    file_path: &Path,
    headers: &HeaderMap,
) -> AppResult<Response<Body>> {
    let mut file = File::open(file_path).await.map_err(|_| AppError::NotFound)?;
    let metadata = file.metadata().await?;
    let total_size = metadata.len();

    let mime = mime_guess::from_path(file_path)
        .first_or_octet_stream()
        .to_string();

    let range_hdr = headers.get(header::RANGE).and_then(|v| v.to_str().ok());

    if let Some(range_str) = range_hdr {
        match parse_range(range_str, total_size) {
            Some((start, end)) => {
                let length = end - start + 1;
                file.seek(SeekFrom::Start(start)).await?;
                let stream = ReaderStream::new(file.take(length));
                let body = Body::from_stream(stream);

                let resp = Response::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::CONTENT_TYPE, HeaderValue::from_str(&mime).unwrap())
                    .header(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"))
                    .header(header::CONTENT_LENGTH, length.to_string())
                    .header(
                        header::CONTENT_RANGE,
                        format!("bytes {}-{}/{}", start, end, total_size),
                    )
                    .body(body)
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                return Ok(resp);
            }
            None => {
                let resp = Response::builder()
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header(header::CONTENT_RANGE, format!("bytes */{}", total_size))
                    .body(Body::empty())
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                return Ok(resp);
            }
        }
    }

    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);
    let resp = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, HeaderValue::from_str(&mime).unwrap())
        .header(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"))
        .header(header::CONTENT_LENGTH, total_size.to_string())
        .body(body)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(resp)
}

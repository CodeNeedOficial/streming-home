# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Self-hosted personal video streaming platform. Monorepo: **Rust + Axum** backend, **React + Vite + TypeScript** frontend, **SQLite** storage, deployed via **Docker Compose**. Documentation and code comments are mostly in Portuguese (pt-BR).

## Common commands

### Full stack (Docker)
```bash
docker compose up --build           # Frontend on :3000, API on :8080
```
Volumes: `./media` is mounted read-only at `/media`; SQLite lives in the named volume `backend-data` at `/data/streaming-home.db`.

### Backend (Rust)
```bash
cd backend
export MEDIA_ROOT=$(pwd)/../media
export DATABASE_URL="sqlite://$(pwd)/streaming-home.db"
cargo run                           # http://localhost:8080
cargo build --release
cargo test                          # no tests yet, but this is the runner
cargo test <name>                   # run a single test by name substring
```
Key env vars: `BIND_ADDR`, `DATABASE_URL`, `MEDIA_ROOT`, `CORS_ALLOWED_ORIGINS`, `RUST_LOG`.

### Frontend (Vite)
```bash
cd frontend
npm install
npm run dev                         # http://localhost:5173, proxies /api -> :8080
npm run typecheck                   # tsc -b --noEmit
npm run build                       # tsc -b && vite build
```
Override the proxy target with `VITE_API_PROXY_TARGET`. In production the nginx container forwards `/api/` to the backend service.

## Architecture

### Backend (`backend/src/`)
Axum router composed from feature modules in `routes/` (`health`, `videos`, `libraries`, `scan`), all sharing `AppState { pool: SqlitePool, media_root: Arc<PathBuf> }`. SQLite migrations run inline in `database/mod.rs` on startup (CREATE TABLE IF NOT EXISTS for `libraries` and `videos` with FK + cascade). Errors flow through `AppError` (in `error.rs`), which implements `IntoResponse` so handlers return `AppResult<T>`.

Two security invariants — both enforced in `services/paths.rs` — define the threat model and must be preserved when adding routes that touch the filesystem:
1. **Library registration** (`canonicalize_library_path`): the candidate path is `fs::canonicalize`'d and rejected unless it lives under the canonicalized `MEDIA_ROOT`. This blocks `..` traversal and symlink escapes at registration time.
2. **Streaming** (`ensure_inside_libraries`): before opening any video file, the canonical path is re-checked against the *current* set of registered libraries. This re-validation matters because a library may have been deleted, or the DB may contain stale rows — never trust `videos.file_path` directly.

Streaming itself (`services/streamer.rs`) parses `Range: bytes=start-end` (including the `-N` suffix form), seeks the file with `tokio::fs::File`, and returns `206 Partial Content` with a `tokio_util::io::ReaderStream`. Single-range only — sufficient for `<video>` in all browsers.

The scanner (`services/scanner.rs`) is upsert-by-`file_path`: walkdir → filter by `SUPPORTED_EXTENSIONS` (`mp4 mkv webm mov avi`) → INSERT new, UPDATE if `size_bytes` changed, DELETE rows whose files weren't seen this pass (orphan reaping). Triggered manually via `POST /scan`; no file watching.

### Frontend (`frontend/src/`)
React Router app with three pages: `Home` (list/search), `Player` (`<video controls>` pointed at `/api/videos/:id/stream`), `Settings` (manage libraries, trigger scan). All API calls funnel through `api.ts`, which hits `API_BASE` (defaults to `/api`, overridable with `VITE_API_BASE`). Browser does its own seeking via Range requests against the streaming endpoint.

### Request paths
- Dev: browser → Vite (`:5173`) → proxy `/api` → backend (`:8080`).
- Prod: browser → nginx (`:3000` → container `:80`) → `proxy_pass /api/` → `http://backend:8080/`. The nginx config explicitly disables `proxy_buffering` and forwards `Range`/`If-Range` so streaming works through the proxy.

## Constraints worth knowing

- **No auth.** README is explicit: LAN-only. Don't add internet-facing examples without a fronting auth proxy.
- **Container can only see `/media`.** Library paths registered through the API must be under `MEDIA_ROOT` (`/media` in Docker). Symlinks inside `./media/` are the intended escape hatch for external drives.
- **Duration isn't stored** — the frontend reads it from the `<video>` element's `loadedmetadata` event. README lists FFprobe-based duration as a future enhancement, so don't assume `videos.duration_seconds` exists.
- **No transcoding.** MKV/HEVC may not play in all browsers; this is a known limitation, not a bug.

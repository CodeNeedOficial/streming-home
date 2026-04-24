# syntax=docker/dockerfile:1.6
FROM rust:1.87-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Cache dependencies first.
COPY backend/Cargo.toml backend/Cargo.lock* ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src target/release/deps/streaming_home_backend*

COPY backend/src ./src
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /data /media

COPY --from=builder /app/target/release/streaming-home-backend /usr/local/bin/streaming-home-backend

ENV BIND_ADDR=0.0.0.0:8080 \
    DATABASE_URL=sqlite:///data/streaming-home.db \
    MEDIA_ROOT=/media \
    RUST_LOG=info,sqlx=warn

EXPOSE 8080
CMD ["streaming-home-backend"]

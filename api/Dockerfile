# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM rust:alpine AS builder

RUN apk add --no-cache musl-dev sqlite-dev

WORKDIR /app

# Fetch dependencies first — cached as long as Cargo.lock doesn't change.
COPY api/Cargo.toml api/Cargo.lock ./
RUN cargo fetch

# migrations must be present at compile time for sqlx::migrate!() embedding.
COPY api/migrations ./migrations

# Build with real source.
COPY api/src ./src
RUN cargo build --release

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM alpine:3.20

# FFmpeg + fonts (ttf-dejavu for drawtext watermark; fontconfig + fc-cache so FFmpeg can find the fonts)
RUN apk add --no-cache ffmpeg ca-certificates ttf-dejavu fontconfig && \
    fc-cache -f

# Non-root user for security.
RUN addgroup -S framesnap && adduser -S framesnap -G framesnap

WORKDIR /app

# Tmp dir for uploaded videos and extracted frames.
# Data dir for the persistent SQLite settings database.
RUN mkdir -p tmp data && chown framesnap:framesnap tmp data

COPY --from=builder /app/target/release/video-to-photo-api ./framesnap-api

USER framesnap

EXPOSE 8080

CMD ["./framesnap-api"]

# Framesnap

Browser-based app to extract high-quality PNG frames from videos. Upload a video, scrub through the timeline, set markers, and export them as a ZIP of PNGs. Run it locally or self-host it anywhere you like. **Installable as a PWA** on desktop and mobile.

## Stack

| Layer    | Tech                                     |
|----------|------------------------------------------|
| Frontend | Nuxt 4, Vue 3 Composition API, TypeScript |
| Styling  | Tailwind CSS v4 (CSS-first)              |
| Testing  | Vitest + Vue Test Utils                  |
| Backend  | Rust (Actix-web 4 + Tokio)               |
| Video    | FFmpeg (CLI subprocess)                  |
| PWA      | @vite-pwa/nuxt (Workbox)                 |
| Monorepo | pnpm workspaces                          |

## Install as PWA

Framesnap can be installed as a native-like app on any platform:

| Platform | How to install |
|----------|---------------|
| Chrome / Edge (desktop) | Click the **install icon** (⊕) in the address bar |
| Android | Browser menu → **Add to Home Screen** |
| iOS / Safari | Share → **Add to Home Screen** |
| macOS / Windows | Chrome → address bar install icon |

> **Note:** PWA installation requires **HTTPS** in production. `http://localhost` works without HTTPS during development.

The service worker caches the app shell for fast loads and works offline for the UI. Video processing always requires a network connection to the API.

## Docker (recommended)

The easiest way to run Framesnap. Requires [Docker](https://docs.docker.com/get-docker/) with the Compose plugin.

```bash
# 1. Copy the example env file
cp .env.example .env

# 2. Build and start all services
docker compose up --build
```

Open **http://localhost:8090** in your browser.

### Services

| Service | Role | Exposed |
|---------|------|---------|
| `framesnap-proxy` | Nginx reverse proxy | `:80` (public) |
| `framesnap-api` | Rust backend | internal only |
| `framesnap-web` | Nuxt SSR frontend | internal only |

### Configuration

All settings are in `.env` (copy from `.env.example`):

| Variable | Default | Description |
|----------|---------|-------------|
| `FRAMESNAP_MAX_UPLOAD_BYTES` | `4294967296` (4 GB) | Maximum video upload size in bytes |
| `NUXT_PUBLIC_API_BASE` | `` (empty) | API base URL — leave empty when using the proxy |
| `FRAMESNAP_PORT` | `8090` | Host port for the nginx proxy |
| `RUST_LOG` | `info` | Rust log level (`error`/`warn`/`info`/`debug`) |

### Self-hosting

To run on a server, point a domain at the machine and optionally add TLS termination (e.g. via Caddy or Traefik) in front of `framesnap-proxy`.

---

## Local development (without Docker)

### Prerequisites

- [pnpm](https://pnpm.io) v9+
- [Rust](https://rustup.rs) (stable)
- [FFmpeg](https://ffmpeg.org) in `$PATH` (`brew install ffmpeg` / `apt install ffmpeg`)
- Node.js 20+

```bash
# Install all frontend deps
pnpm install

# Run both dev servers
pnpm dev
```

- Frontend: http://localhost:3000
- API: http://localhost:8080

## Development

```bash
# Frontend only
pnpm dev:web

# Backend only
pnpm dev:api

# Frontend tests
pnpm test:web

# Backend tests
pnpm test:api
```

## API endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/upload` | Upload video → `{ sessionId, duration, width, height }` |
| GET | `/api/stream/:id` | Stream the uploaded video file |
| GET | `/api/thumbnails/:id` | WebP thumbnail strip for timeline |
| GET | `/api/frame/:id?t=` | Single PNG frame at timestamp `t` |
| POST | `/api/export/:id` | `{ timestamps[] }` → ZIP of PNGs |
| DELETE | `/api/session/:id` | Delete session and temp files |

Sessions are automatically cleaned up after 1 hour.

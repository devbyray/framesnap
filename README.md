# Framesnap

Browser-based app to extract high-quality PNG frames from videos. Upload a video, scrub through the timeline, set markers, and export them as a ZIP of PNGs. Run it locally or self-host it anywhere you like.

## Stack

| Layer    | Tech                                     |
|----------|------------------------------------------|
| Frontend | Nuxt 4, Vue 3 Composition API, TypeScript |
| Styling  | Tailwind CSS v4 (CSS-first)              |
| Testing  | Vitest + Vue Test Utils                  |
| Backend  | Rust (Actix-web 4 + Tokio)               |
| Video    | FFmpeg (CLI subprocess)                  |
| Monorepo | pnpm workspaces                          |

## Prerequisites

- [pnpm](https://pnpm.io) v9+
- [Rust](https://rustup.rs) (stable)
- [FFmpeg](https://ffmpeg.org) in `$PATH` (`brew install ffmpeg` / `apt install ffmpeg`)
- Node.js 20+

## Getting started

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

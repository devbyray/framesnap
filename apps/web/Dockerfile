# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM node:22-alpine AS builder

RUN corepack enable && corepack prepare pnpm@latest --activate

WORKDIR /app

# Copy workspace manifests for dependency resolution.
COPY pnpm-workspace.yaml package.json pnpm-lock.yaml ./
COPY apps/web/package.json ./apps/web/

RUN pnpm install --frozen-lockfile

# Copy source and build.
COPY apps/web ./apps/web

RUN pnpm --filter web build

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM node:22-alpine

# Non-root user (node user already exists in the node image).
WORKDIR /app

COPY --from=builder /app/apps/web/.output ./

ENV HOST=0.0.0.0
ENV PORT=3000
ENV NODE_ENV=production

USER node

EXPOSE 3000

CMD ["node", "server/index.mjs"]

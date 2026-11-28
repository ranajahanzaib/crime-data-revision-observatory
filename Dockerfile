# Multi-stage Dockerfile for Crime Data Revision Observatory

# ==========================================
# 1. Rust Build Stage
# ==========================================
FROM rust:1.85-bookworm AS rust-builder

WORKDIR /usr/src/observatory

RUN apt-get update && apt-get install -y --no-install-recommends \
    cmake \
    clang \
    libclang-dev \
    libssl-dev \
    pkg-config \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/

RUN cargo build --release -p observatory-cli

# ==========================================
# 2. Web Frontend Build Stage
# ==========================================
FROM node:22-bookworm-slim AS web-builder

WORKDIR /usr/src/web

RUN corepack enable && corepack prepare pnpm@12.3.4 --activate

COPY apps/web/package.json apps/web/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile

COPY apps/web/ ./
ENV NEXT_TELEMETRY_DISABLED=1
RUN pnpm run build

# ==========================================
# 3. Backend Runtime Stage (API & Scheduler)
# ==========================================
FROM debian:bookworm-slim AS backend

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=rust-builder /usr/src/observatory/target/release/observatory /usr/local/bin/observatory

ENV OBSERVATORY_DATA_DIR=/app/data
ENV OBSERVATORY_HOST=0.0.0.0
ENV OBSERVATORY_PORT=8080

EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/observatory"]
CMD ["serve"]

# ==========================================
# 4. Web Frontend Runtime Stage
# ==========================================
FROM node:22-bookworm-slim AS web

WORKDIR /app

ENV NODE_ENV=production
ENV PORT=3000
ENV NEXT_TELEMETRY_DISABLED=1

COPY --from=web-builder /usr/src/web/public ./public
COPY --from=web-builder /usr/src/web/.next ./.next
COPY --from=web-builder /usr/src/web/node_modules ./node_modules
COPY --from=web-builder /usr/src/web/package.json ./package.json

EXPOSE 3000

CMD ["node_modules/.bin/next", "start", "-p", "3000"]

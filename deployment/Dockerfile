# NexusOps Stage 5 - Dockerfile
# Multi-stage build for minimal final image size

FROM rust:1.77-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Copy dependency manifests first for caching
COPY Cargo.toml Cargo.lock* ./

# Create dummy source to pre-build dependencies
RUN mkdir src && \
    echo 'fn main() { println!("dummy"); }' > src/main.rs && \
    mkdir -p src/server src/models src/services src/handlers src/database && \
    touch src/server/mod.rs src/models/mod.rs src/services/mod.rs src/handlers/mod.rs src/database/mod.rs && \
    cargo build --release 2>/dev/null || true && \
    rm -rf src

# Copy actual source
COPY src/ src/
COPY database/ database/
COPY static/ static/

# Build the release binary
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 1000 -s /bin/bash nexusops

WORKDIR /app

COPY --from=builder /build/target/release/nexus-ops-stage5 /app/nexus-ops-stage5
COPY --from=builder /build/database/migrations/ /app/database/migrations/
COPY --from=builder /build/static/ /app/static/

RUN chown -R nexusops:nexusops /app

USER nexusops

EXPOSE 3005

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3005/api/v1/health || exit 1

ENTRYPOINT ["/app/nexus-ops-stage5"]

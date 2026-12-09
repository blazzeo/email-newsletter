# Caching layer
FROM rust:1.100.0-slim AS chef
RUN cargo install --locked cargo-chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json

# Codebase compilation layer
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo chef cook --release --recipe-path recipe.json

# Application compilation layer
COPY . .
RUN cargo build --release --bin zero2prod

# Minimal runtime setup layer
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/zero2prod /usr/local/bin/app
COPY --from=builder /app/configuration.yaml /app/configuration.yaml

ENTRYPOINT ["/usr/local/bin/app"]

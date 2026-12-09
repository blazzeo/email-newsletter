FROM rust:1.100.0-slim AS builder

RUN cargo install sqlx-cli \
    --locked \
    --version "~0.9" \
    --no-default-features \
    --features rustls,postgres

FROM debian:trixie-slim

COPY --from=builder \
    /usr/local/cargo/bin/sqlx \
    /usr/local/bin/sqlx

WORKDIR /app

COPY migrations ./migrations

CMD ["sqlx", "migrate", "run"]

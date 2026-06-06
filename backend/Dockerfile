FROM rust:1.88-bookworm AS builder

WORKDIR /app

COPY . .

# sqlx::query! and sqlx::query_as! require prepared metadata during offline builds.
ENV SQLX_OFFLINE=true

RUN test -d .sqlx && cargo build --locked --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home --uid 10001 appuser

WORKDIR /app

COPY --from=builder /app/target/release/backend /usr/local/bin/backend

ENV HOST=0.0.0.0
ENV PORT=8080

EXPOSE 8080

USER appuser

CMD ["backend"]

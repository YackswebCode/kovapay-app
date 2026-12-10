FROM rust:1.90-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY backend ./backend
COPY client ./client
COPY app ./app
# build only backend
RUN cargo build --release -p kovapay-api

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kovapay-api /usr/local/bin/kovapay-api
COPY backend/migrations ./migrations
ENV RUST_LOG=info,kovapay_api=debug,tower_http=info
EXPOSE 8080
CMD ["kovapay-api"]

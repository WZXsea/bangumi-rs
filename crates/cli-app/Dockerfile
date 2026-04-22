# Build stage
FROM m.daocloud.io/docker.io/rustlang/rust:nightly-slim AS builder

WORKDIR /app
RUN apt-get update && apt-get install -y git pkg-config libssl-dev default-libmysqlclient-dev make build-essential && rm -rf /var/lib/apt/lists/*

ENV RUSTFLAGS="-C target-cpu=generic"
ENV CARGO_NET_RETRY=10

COPY . .
RUN cargo build --release -p cli-app

# Runtime stage
FROM m.daocloud.io/docker.io/library/debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates curl libssl3 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/bangumi /app/bangumi

EXPOSE 3001
CMD ["/app/bangumi", "start", "--config", "config.toml"]

FROM rust:1.86-slim AS builder
WORKDIR /build
COPY . .
RUN cargo build --release -p p2p-daemon

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/p2p-daemon /usr/local/bin/
ENV RUST_LOG=info
EXPOSE 4545 8080
CMD ["p2p-daemon", "--relay-server-only"]

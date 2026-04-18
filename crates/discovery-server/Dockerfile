FROM rust:1.86-slim AS builder
WORKDIR /build
COPY . .
RUN cargo build --release -p discovery-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/discovery-server /usr/local/bin/
ENV RUST_LOG=info
EXPOSE 8080
CMD ["discovery-server"]

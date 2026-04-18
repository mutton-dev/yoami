# ── Stage 1: Builder ─────────────────────────────────────────────────────────
FROM rust:1-slim AS builder

WORKDIR /app

RUN apt-get update && \
    apt-get install -y --no-install-recommends pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

COPY . .

RUN cargo build --release \
    -p p2p-daemon --bin p2p-daemon \
    -p p2p-cli --bin p2p \
    -p discovery-server --bin discovery-server

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM debian:trixie-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates jq curl bash && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/p2p-daemon     /usr/local/bin/
COPY --from=builder /app/target/release/p2p            /usr/local/bin/
COPY --from=builder /app/target/release/discovery-server /usr/local/bin/
COPY scripts/ /scripts/
RUN chmod +x /scripts/*.sh

ENV RUST_LOG=info

ENTRYPOINT ["/bin/bash"]

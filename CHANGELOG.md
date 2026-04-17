# Changelog

All notable changes to this project will be documented in this file.

## [0.1.0] - 2026-04-18

### Added

- Initial Phase 1 MVP release
- `p2p-crypto`: Ed25519 keypair generation, Noise XX wrapper, canonical JSON signing
- `p2p-protocol`: Message struct with signature/freshness/size validation
- `p2p-storage`: PeerInfo and in-memory allowlist store
- `p2p-daemon`: libp2p SwarmBuilder core, daemon actor loop, Unix IPC (JSON-RPC 2.0)
- `p2p-cli`: `p2p` CLI with init/id/daemon/peer/send/recv/status commands
- macOS launchd service integration (`p2p daemon install-service`)
- Integration tests covering replay attack, allowlist, signature, freshness

### Security

- Noise XX end-to-end encryption on all connections
- Ed25519 signatures on all messages (canonical JSON / JCS RFC 8785)
- Allowlist deny-by-default; connections rejected without explicit approval
- Message deduplication (24h window) and freshness check (±5 min)

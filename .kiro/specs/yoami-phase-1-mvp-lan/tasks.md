# Phase 1: MVP LAN 内 P2P 通信 — タスク分解

## 全体スコープ

実装期間: 3-4 週間（estimate）

```
Week 1: Foundation (crypto, proto, basic daemon)
Week 2: Core (SwarmBuilder, actor loop)
Week 3: CLI + IPC integration
Week 4: E2E testing + refinement
```

## T1: Cargo workspace + project setup

**Description**: 6 crate workspace 初期化

**Deliverables**:
- [ ] Cargo.toml workspace 定義
- [ ] yoami-{core,cli,daemon,proto,crypto,storage} crate 作成
- [ ] CI/CD (GitHub Actions) 基本設定
- [ ] README + CONTRIBUTING.md

**Estimate**: 1 day

**Dependencies**: None

---

## T2: Crypto module (yoami-crypto)

**Description**: Noise XX + Ed25519 実装

**Deliverables**:
- [ ] `noise::HandshakeState` ラッパー
- [ ] Ed25519 keypair generation (ed25519_zebra)
- [ ] Canonical JSON (serde-jcs) 署名関数
- [ ] Unit tests (test vectors)

**Estimate**: 3-4 days

**Dependencies**: T1

**Notes**: 
- libp2p::noise に依存（ハンドシェイク）
- ed25519_zebra v4+ （IETF バリアント）
- serde-jcs for canonical form

---

## T3: Protocol module (yoami-proto)

**Description**: メッセージフォーマット、serialization

**Deliverables**:
- [ ] `Message` struct (type, message_id, from_peer_id, created_at, payload, signature)
- [ ] `Payload` enum (Text, File, Ack)
- [ ] serde serialization/deserialization
- [ ] Validation logic (signature, freshness, dedup)
- [ ] Unit tests

**Estimate**: 2-3 days

**Dependencies**: T2

**Notes**:
- Freshness: ±5 分チェック
- dedup: message_id registry (Phase 1b で SQLite 化)
- Replicate EARS requirements into code comments

---

## T4: Peer identity & allowlist

**Description**: Peer ID management, fingerprint generation

**Deliverables**:
- [ ] PeerInfo struct (id, name, addr, fingerprint, allowlist_status)
- [ ] Fingerprint generation (4-word + QR code)
- [ ] In-memory allowlist store (Phase 1b で SQLite)
- [ ] `peer add`, `peer list`, `peer block` command stubs
- [ ] Unit tests

**Estimate**: 2-3 days

**Dependencies**: T1, T2

**Notes**:
- qrcode crate for QR generation
- dictionary from crypto-related domain (e.g., Cardano)
- allowlist = whitelist (deny by default)

---

## T5: libp2p SwarmBuilder core

**Description**: Swarm 初期化、Transport + Behaviour 構成

**Deliverables**:
- [ ] TCP transport (with Noise middleware)
- [ ] Identify protocol
- [ ] Ping protocol
- [ ] RequestResponse protocol (for send/recv)
- [ ] Swarm event handler
- [ ] Unit/integration tests

**Estimate**: 4-5 days

**Dependencies**: T2, T3, T4

**Notes**:
- libp2p 0.55+ SwarmBuilder API
- Behaviour derive macro
- Event handler: InboundRequest → Response

---

## T6: Daemon actor loop

**Description**: Async daemon with tokio actor pattern

**Deliverables**:
- [ ] DaemonState actor (PeerId map, message queue)
- [ ] mpsc channel for IPC communication
- [ ] Message dispatch handler
- [ ] Ack generation & tracking
- [ ] at-least-once delivery logic
- [ ] Integration tests (mock swarm)

**Estimate**: 3-4 days

**Dependencies**: T5

**Notes**:
- tokio::spawn + select! for concurrency
- outbox for offline peers (basic—no persistence yet)

---

## T7: Unix IPC (UnixListener)

**Description**: CLI ↔ Daemon JSON-RPC

**Deliverables**:
- [ ] UnixListener on ~/.yoami/daemon.sock
- [ ] JSON-RPC 2.0 request/response parser
- [ ] Command handlers (send, recv, peer ops, status)
- [ ] Error response format
- [ ] Unit tests

**Estimate**: 2-3 days

**Dependencies**: T6

**Notes**:
- line-delimited JSON (not stream-based)
- timeout: 30s per request

---

## T8: CLI frontend (yoami-cli)

**Description**: Command-line interface

**Deliverables**:
- [ ] `p2p init` command
- [ ] `p2p id` (display + QR/words options)
- [ ] `p2p daemon` (start/stop/status/install-service)
- [ ] `p2p peer add|list|block` commands
- [ ] `p2p send|recv` commands
- [ ] `p2p inbox` commands
- [ ] `p2p status` command
- [ ] `p2p export` command (TAR + age encryption)
- [ ] CLI argument parsing (clap v4)
- [ ] Help / manpage generation

**Estimate**: 3-4 days

**Dependencies**: T7

**Notes**:
- age crate for backup encryption
- colored output
- --json flag for machine-readable output

---

## T9: macOS launchd integration

**Description**: Daemon auto-start service

**Deliverables**:
- [ ] `p2p daemon install-service` generates ~/Library/LaunchAgents/com.yoami.daemon.plist
- [ ] launchd plist template
- [ ] Service install/uninstall logic
- [ ] Integration test

**Estimate**: 1-2 days

**Dependencies**: T8

---

## T10: E2E testing (macOS 2-machine)

**Description**: Real-world validation

**Deliverables**:
- [ ] Test script: 2 macOS PCs, mDNS verification
- [ ] Manual Peer ID exchange (fingerprint confirmation)
- [ ] send/recv message verification
- [ ] Replay attack test (duplicate message rejection)
- [ ] Signature & freshness validation tests
- [ ] Test report document

**Estimate**: 2-3 days

**Dependencies**: T9

**Notes**:
- Network: local LAN (WiFi OK)
- Verification checklist in test report
- Success criteria from §13

---

## T11: Documentation & release prep

**Description**: Docs, examples, release notes

**Deliverables**:
- [ ] Architecture documentation
- [ ] CLI user guide
- [ ] Threat model (docs/threat-model.md)
- [ ] CHANGELOG.md v0.1.0
- [ ] Code comments (crypto, protocol logic)
- [ ] Example scripts

**Estimate**: 2 days

**Dependencies**: T10

---

## Dependencies DAG

```
T1
├─ T2 (crypto)
│  ├─ T3 (proto)
│  │  ├─ T4 (peer identity)
│  │  │  └─ T5 (swarm)
│  │  │     └─ T6 (daemon actor)
│  │  │        └─ T7 (IPC)
│  │  │           └─ T8 (CLI)
│  │  │              ├─ T9 (launchd)
│  │  │              └─ T10 (E2E test)
│  └─ T4
│     └─ T5
└─ T11 (docs, after T10)
```

## Completion Criteria

- [ ] All tasks completed and integrated
- [ ] macOS 2-machine E2E test passes
- [ ] Signed fingerprint verified
- [ ] Replay attack rejected
- [ ] Code review passed
- [ ] README + setup guide complete
- [ ] CI green (all tests pass)

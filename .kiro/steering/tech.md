# 技術スタック

## 言語・ランタイム
- Rust（最新安定版、MSRV は PRD 未指定）
- Cargo workspace 構成

## 主要依存クレート（Phase 1）

| クレート | 用途 |
|-|-|
| `libp2p` 0.55+（noise, yamux, tcp, identify, ping, request-response） | P2P 基盤 |
| `tokio` | async ランタイム・actor パターン |
| `tokio-rusqlite` | async SQLite ラッパ（storage actor 専用） |
| `serde` / `serde_json` | シリアライズ |
| `serde-jcs` | canonical JSON（JCS RFC 8785） |
| `clap` 4 | CLI |
| `tracing` + `tracing-subscriber` | ログ |
| `security-framework`（macOS） / `secret-service`（Linux） | OS 秘密鍵保管 |
| `age` | AEAD 暗号化フォールバック |
| `uuid` | uuidv7（message_id） |

### Phase 別追加
- Phase 1b: `libp2p-mdns`（LAN 自動発見）
- Phase 2: `libp2p-gossipsub`、`libp2p-stream`
- Phase 3: `libp2p-relay`、`libp2p-dcutr`

## アーキテクチャパターン
- **Tokio actor モデル**: swarm actor / storage actor / ipc actor が mpsc channel で相互通信
- `Swarm` は単一タスクが所有。外部からは `mpsc::Sender<Command>` のみアクセス
- swarm タスクから storage actor への直呼び禁止（必ず `mpsc::Sender<StorageCmd>` 経由）
- IPC: `tokio::net::UnixListener` + line-delimited JSON-RPC

## Cargo workspace 構成

```
crates/
├─ p2p-protocol/     # wire format（canonical JSON）+ codec
├─ p2p-crypto/       # Ed25519 / Noise / age / 署名正規化
├─ p2p-storage/      # SQLite schema, inbox/outbox, file_transfers
├─ p2p-daemon/       # swarm actor + IPC + 常駐 binary
├─ p2p-cli/          # CLI binary（`p2p`）
└─ discovery-server/ # Fly.io 用 binary
```

## プロトコル
- トランスポート: TCP + Noise XX（E2E 暗号化、Phase 1〜MVP は Noise XX 維持）
- Peer 認証: Ed25519 署名 + allowlist（Layer 1 `ConnectionDenier`）
- wire format: canonical JSON（JCS RFC 8785）、識別子 `protocol/yoami/1.0.0-draft`
- 署名検証順: **署名検証 → 鮮度（±5 分）→ dedup（message_id 24h）→ allowlist**
- Peer ID: Ed25519 公開鍵の multihash（libp2p 標準）

## CI/CD
- GitHub Actions（macOS + Ubuntu）
- sigstore cosign 署名 + SLSA provenance + CycloneDX SBOM
- dev ツール: `cargo-audit`, `cargo-deny`, `cargo-vet`, `cargo-hack`

## テスト方針
- **単体**: `p2p-crypto` / `p2p-protocol` / `p2p-storage` の暗号・署名・シリアライズ境界値（`proptest`）
- **統合**: libp2p `MemoryTransport` で 2 Peer 同一プロセス
- **E2E**: `tokio::test` + tempdir + tempport（2 バイナリ起動）
- **ファズ**: `cargo-fuzz`（IPC JSON-RPC パーサ、wire format デシリアライザ）

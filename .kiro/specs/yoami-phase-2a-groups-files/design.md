# Phase 2a: グループメッセージ + ファイル転送 — 設計書

## アーキテクチャ概要

Phase 2a は Phase 1b の基盤（mDNS, 二層 allowlist, SQLite）上に gossipsub チャンネルとチャンク転送ファイルプロトコルを追加する。

```
CLI (p2p channel / p2p file)
    │ JSON-RPC IPC
    ▼
[swarm actor]
    ├── gossipsub::Behaviour  ← Phase 2a 追加（チャンネル pub/sub）
    ├── identify::Behaviour
    ├── ping::Behaviour
    ├── mdns::tokio::Behaviour
    └── FileOfferStore        ← Phase 2a 追加（チャンク管理）
```

## FR-1: gossipsub チャンネル

### トピック命名規則

```
yoami/channel/<name>
```

例: `yoami/channel/general`, `yoami/channel/project-alpha`

### データフロー

```
Sender                       Receiver A, B, C
  p2p channel send general "hello"
  │
  │── gossipsub::publish("yoami/channel/general", b"hello")
                               │
                     gossipsub::Event::Message { ... }
                               │
                          ログ + IPC push（将来実装）
```

### NodeCommand 追加

```rust
ChannelJoin  { name: String, reply: oneshot::Sender<Result<(), String>> }
ChannelLeave { name: String, reply: oneshot::Sender<Result<(), String>> }
ChannelSend  { name: String, message: String, reply: oneshot::Sender<Result<(), String>> }
ChannelList  { reply: oneshot::Sender<Vec<String>> }
```

### IPC メソッド

| method | params | 説明 |
|---|---|---|
| `channel.join` | `{"name": "general"}` | チャンネル購読 |
| `channel.leave` | `{"name": "general"}` | 購読解除 |
| `channel.send` | `{"name": "general", "message": "hi"}` | メッセージ送信 |
| `channel.list` | `{}` | 参加チャンネル一覧 |

## FR-2: ファイル転送

### プロトコルフロー

```
Sender                        Receiver
  p2p file offer <peer> <path>
  │
  │ 1. compute SHA-256 of file
  │ 2. split into 256 KiB chunks
  │ 3. IPC: file.offer → FileOffer struct
  │── channel.send: FileOffer JSON ──────────▶ 受信
                                              p2p file list → offer_id 確認
                                              p2p file accept <offer_id>
  │◀── FileAccept ──────────────────────────── │
  │
  │ 4. send chunks via channel.send (JSON)
  │── FileChunk × N ────────────────────────▶ │
                                              5. verify each chunk SHA-256
                                              6. reassemble + verify total SHA-256
                                              7. save to ~/.yoami/downloads/<filename>
```

### 制限値

| 項目 | 値 |
|---|---|
| 最大ファイルサイズ | 100 MiB |
| チャンクサイズ | 256 KiB |
| チャンクハッシュ | SHA-256 (hex) |
| 総ファイルハッシュ | SHA-256 (hex) |

### FileOffer 型

```rust
pub struct FileOffer {
    pub offer_id: String,     // uuid v4
    pub from_peer_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub total_chunks: u64,
    pub sha256: String,       // hex
}
```

### FileChunk 型

```rust
pub struct FileChunk {
    pub offer_id: String,
    pub chunk_index: u64,
    pub data: Vec<u8>,        // raw bytes
    pub chunk_sha256: String, // hex
}
```

## FR-3: Tier 2 Adapter

### Gemini CLI adapter

- `crates/yoami-adapters/src/gemini.rs`
- `GEMINI_SKILL_MANIFEST`: allowed-tools は `p2p` コマンド限定
- `wrap_for_gemini(from_peer, content)`: `[YOAMI/GEMINI]` プリフェース

### Codex CLI adapter

- `crates/yoami-adapters/src/codex.rs`
- 同パターン

## セキュリティ考慮

- チャンネルメッセージは gossipsub の `MessageAuthenticity::RandomAuthor`（Phase 2a）
- ファイル受信は `p2p file accept` による明示的承認のみ（自動承認禁止）
- オフラインピアへのファイルは outbox に保持（最大 24h）

## テスト方針

| テスト種別 | 内容 |
|---|---|
| Unit | ChannelManager join/leave/list/topic形式 |
| Unit | FileOfferStore 分割・再結合・SHA-256 |
| Unit | Gemini/Codex wrap + manifest valid JSON |
| Integration | gossipsub channel flow (simulated) |
| Integration | file transfer chunk + reassembly |

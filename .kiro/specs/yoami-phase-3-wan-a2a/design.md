# Phase 3: WAN + A2A + 標準化準備 — 設計書

## アーキテクチャ概要

```
[Agent A - LAN 1]          [Relay Server (VPS)]          [Agent B - LAN 2]
    │                              │                              │
    │── reserve relay slot ───────▶│                              │
    │                              │◀─── reserve relay slot ──────│
    │                              │                              │
    │── DCUtR hole-punch ──────────────────────────────────────▶ │
    │                              │                              │
    │◀─────────────── direct P2P (if NAT traversal succeeds) ────│
    │                    (or relay if fails)
```

## FR-1: Circuit Relay v2 + DCUtR

### SwarmBuilder 変更

```rust
SwarmBuilder::with_existing_identity(keypair)
    .with_tokio()
    .with_tcp(...)
    .with_quic()           // QUIC transport 追加（WAN 用）
    .with_relay_client(...)// relay client 追加
    .with_behaviour(|key, relay_client| {
        YoamiBehaviour {
            identify: ...,
            ping: ...,
            mdns: ...,
            gossipsub: ...,
            relay_client,              // 追加
            dcutr: dcutr::Behaviour::new(key.public().to_peer_id()),  // 追加
        }
    })
```

### discovery-server リレー機能

`crates/discovery-server` に relay server 機能追加:
- `libp2p::relay::Behaviour` を有効化
- 1 VPS が LAN 間のリレーとして機能

## FR-2: A2A Agent Card + directory

### AgentCard 型

```rust
pub struct AgentCard {
    pub agent_id: String,     // uuid v4
    pub name: String,         // 人間可読名
    pub peer_id: String,      // libp2p PeerId
    pub version: String,      // yoami version
    pub capabilities: Vec<String>,  // ["p2p_send", "file_transfer", ...]
    pub endpoint: Option<String>,   // WAN relay multiaddr
    pub registered_at: i64,
}
```

### discovery-server エンドポイント

```
POST /a2a/register          AgentCard → 登録
GET  /a2a/directory         全登録エージェント一覧
GET  /a2a/lookup?name=<n>   名前で検索
DELETE /a2a/unregister      登録削除
```

### CLI コマンド

```
p2p a2a register <agent-name> [--capabilities cap1,cap2]
p2p a2a lookup <agent-name>
p2p a2a list
p2p a2a unregister
```

## FR-3: 鍵ローテーション・失効

```
p2p key rotate
  → 新しい Ed25519 keypair 生成
  → ~/.yoami/keys/ に保存（古い鍵はバックアップ）
  → allowlist ストアに新 peer_id で再登録

p2p key revoke <old-peer-id>
  → 失効リスト (~/.yoami/revoked.toml) に追加
  → allowlist から削除
```

### 失効チェックフロー

```
メッセージ受信時:
  1. revoked.toml にpeer_idが含まれる → 即座に拒否
  2. 通常フロー（署名 → freshness → dedup → allowlist）
```

## FR-4: プロトコル仕様書

- `docs/PROTOCOL.md` — ワイヤーフォーマット完全仕様
- `agent://` URI スキーム定義
- CC BY 4.0 ライセンス表記

## セキュリティ

- relay 経由メッセージも Noise XX で E2E 暗号化（relay は暗号文のみ転送）
- AgentCard の peer_id はピアの Ed25519 公開鍵から導出
- 鍵ローテーション後の古い鍵で署名されたメッセージは失効フラグで拒否

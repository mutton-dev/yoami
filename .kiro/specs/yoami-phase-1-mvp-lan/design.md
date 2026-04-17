# Phase 1: MVP LAN 内 P2P 通信 — 設計書

## アーキテクチャ全体

```
┌─────────────────┐         ┌─────────────────┐
│  PC-A           │         │  PC-B           │
│  ┌───────────┐  │         │  ┌───────────┐  │
│  │ CLI       │  │         │  │ CLI       │  │
│  │ p2p send  │  │         │  │ p2p recv  │  │
│  └─────┬─────┘  │         │  └─────┬─────┘  │
│        │        │         │        │        │
│  ┌─────▼──────────────────────────▼─────┐  │
│  │ daemon (actor)                 │      │  │
│  │ - SwarmBuilder (libp2p)         │      │  │
│  │ - Noise XX handshake            │      │  │
│  │ - RequestResponse protocol      │      │  │
│  └────┬────────────────────────────┬─────┘  │
│       │                            │        │
│  ┌────▼──────┐               ┌─────▼────┐  │
│  │ TCP       │◄─────────────►│ TCP      │  │
│  │ 127.0.0.1 │               │ 127.0.0.1│  │
│  │ :5000     │               │ :5000    │  │
│  └──────────┘               └──────────┘  │
└─────────────────┘         └─────────────────┘
```

## コンポーネント設計

### 1. Cargo Workspace（6 crate）

```
yoami/
├── yoami-core/              # libp2p swarm logic
├── yoami-cli/               # CLI frontend
├── yoami-daemon/            # actor daemon + IPC
├── yoami-proto/             # protocol + serialization
├── yoami-crypto/            # Noise + Ed25519
└── yoami-storage/           # SQLite (Phase 1b)
```

### 2. daemon デザイン

- **Actor Model**: tokio::spawn + mpsc channel
- **libp2p SwarmBuilder**:
  - Noise XX + TCP
  - Identify + Ping
  - RequestResponse（send/recv）
- **Unix IPC**: UnixListener (localhost) + line JSON-RPC
- **State**: PeerId ↔ PeerInfo（name, addr, allowlist status）

### 3. Protocol（Message Format）

```json
{
  "type": "text|file|ack",
  "message_id": "uuid",
  "from_peer_id": "12D3Koo...",
  "created_at": "2026-04-18T01:00:00Z",
  "payload": {},
  "signature": "base64(ed25519_sig(canonical_json))"
}
```

- Canonical JSON (serde-jcs) で署名
- 署名・鮮度・dedup・allowlist の順で多層検証

### 4. Peer Discovery（Phase 1）

- **手動**: `p2p peer add <name> <peer-id> --addr <multiaddr>`
- **Fingerprint**:
  - Binary: 4 bytes (16 bit checksum) → 4語（日本語 / English）
  - QR: full Peer ID
- **TOFU** (Trust On First Use): 初回接続で fingerprint 確認強制

### 5. Allowlist / Security

- **allowlist**: 明示的に追加した peer のみ受信
- **署名検証**: Ed25519 + created_at
- **鮮度チェック**: ±5 分
- **dedup**: message_id を 24h メモリキャッシュ
- **リプレイ防止**: 使用済み nonce / timestamp チェック

### 6. CLI / Daemon IPC

```
CLI                     Daemon
─────────────────────────────
p2p send alice msg  ──► send {from: alice, msg}
                     ◄── {ok|err}
p2p recv --follow   ──► subscribe recv events
                     ◄── {type: msg, data}
                     ◄── {type: msg, data}
```

- JSON-RPC over Unix socket
- line-delimited JSON

### 7. Testing Strategy

- **Unit**: crypto, proto, message validation
- **Integration**: 2 daemon インスタンス + IPC
- **E2E**: macOS 2 台実機、Peer ID 手動共有、送受信確認

## セキュリティ設計

- Noise XX: forward secrecy あり
- Ed25519: 512-bit state-of-the-art
- fingerprint: 4語（cardano-style） + QR
- allowlist: whitelist 方式（デフォルト deny）

## 実装順序

1. yoami-crypto（Noise + Ed25519）
2. yoami-proto（message format）
3. yoami-core（SwarmBuilder + actor）
4. yoami-daemon（IPC）
5. yoami-cli（CLI）
6. E2E テスト

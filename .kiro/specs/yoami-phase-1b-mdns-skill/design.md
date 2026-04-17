# Phase 1b: mDNS + 二層 allowlist + Claude Code Skill — 設計書

## Phase 1 からの差分アーキテクチャ

### mDNS Discovery の追加

```
daemon1                daemon2
  │                      │
  ├─ mDNS publish ───────┤
  │  yoami._tcp.local   │
  │  (Peer ID + addr)   │
  │                      │
  └─ mDNS query ────────►│
     Services found      │
```

- `p2p discover` で Bonjour/mDNS browse
- `_yoami._tcp.local` サービス型で登録・検出
- 自動 addr 抽出 → `p2p peer add` 対話的提案

### SQLite inbox 設計

```
yoami.db
├── messages (id, peer_id, created_at, payload, acked, deleted_at)
├── peers (peer_id, name, addr, status)
└── allowlist (peer_id, approved_at)
```

- tokio-rusqlite で非同期 I/O
- secure_delete（上書き削除）
- `p2p inbox list` → SQLite query

### 二層 allowlist フロー

```
New peer connection
  ├─ Layer 1: pending キュー登録
  │  ├─ `p2p peer pending` で確認
  │  └─ ユーザ判断
  │
  ├─ Layer 2: `p2p peer approve <peer-id>` 実行
  │  ├─ allowlist DB に追加
  │  └─ 以降 rejected を受信可能
  │
  └─ deny: `p2p peer block <peer-id>`
     ├─ allowlist から削除
     └─ future connection は拒否
```

### Claude Code Skill 統合

```
Claude Code                 Yoami daemon
     │                           │
     ├─ Skill request (JSON) ───►│
     │  {tool: "p2p", args...}  │
     │                           │
     │◄─ Response ───────────────┤
     │  {result: "..."}          │
     │
```

- **Skill manifest**: `tools/yoami-daemon.json`
- **allowed-tools**: "p2p-send", "p2p-recv", "p2p-inbox-read" のみ（狭域）
- **prompt injection テンプレート**:
  - sandbox 内での prompt injection simulation
  - escape 字列、multi-line injection テスト

### Linux 対応

- **systemd unit file**: `/etc/systemd/user/yoami.service`
- **data dir**: `~/.local/share/yoami/`
- **socket**: `/run/user/$UID/yoami.sock`

### opt-in telemetry 設計

```
daemon (week 1)         discovery-server
       │                      │
       ├─ anonymous ping ────►│
       │  {version, os, ...}  │
       │  (no peer_id)        │
       │
       └─ opt-in config
          defaults: false
```

- **config**: `~/.config/yoami/telemetry.json` で opt-in
- **payload**: peer_id 除外（匿名）
- **transmission**: 週次、HTTP POST
- **collection endpoint**: `/api/v1/telemetry` (discovery-server)

## Component Updates

### yoami-daemon crate

- **mDNS** module: zeroconf crate 使用
- **SQLite** module: tokio-rusqlite
- **allowlist** middleware: actor での request filter
- **telemetry** module: weekly task

### yoami-cli crate

```
p2p discover
  ├─ Services found:
  │  ├─ alice (12D3Koo...) @ 192.168.1.100:5001
  │  └─ bob   (12D3Koo...) @ 192.168.1.101:5001
  │
  └─ Do you want to add alice? [y/n]
     $ p2p peer add alice 12D3Koo... --addr /ip4/192.168.1.100/tcp/5001 --accept-fingerprint "word word word word"
```

- `discover` サブコマンド追加
- interactive prompt で `peer add` 自動生成

### Skill manifest

```json
{
  "tool_use_id": "yoami-daemon",
  "name": "Yoami P2P Daemon",
  "allowed_tools": ["p2p-send", "p2p-recv", "p2p-inbox-read"],
  "category": "system",
  "icon": "🤝",
  "description": "Send/receive P2P messages via Yoami daemon"
}
```

## Security enhancements

- **Skill sandbox**: prompt injection テスト → escape simulation
- **allowlist deny-by-default**: pending → approve workflow
- **secure_delete**: overwrite before rm

## Testing Strategy

- **Unit**: mDNS discovery, SQLite queries, telemetry formatting
- **Integration**: 
  - macOS + Linux 2 台混在
  - mDNS auto-discovery → approve → send/recv
  - Skill invoke → message send/recv
- **E2E**:
  - prompt injection simulation
  - telemetry opt-in/out toggle
  - 4-peer network (Claude Code Skill 相互通信)

## Implementation order

1. SQLite + allowlist schema
2. mDNS discovery module
3. Two-layer allowlist logic
4. Claude Code Skill manifest + wrapper
5. Telemetry module
6. Linux systemd support
7. E2E tests

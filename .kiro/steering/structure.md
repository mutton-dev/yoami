# プロジェクト構造

## Cargo Workspace 構成（PRD §7 確定）

```
yoami/                        # workspace root（恒久名: Yoami）
├── Cargo.toml                # workspace manifest
└── crates/
    ├── p2p-protocol/         # wire format（canonical JSON / JCS RFC 8785）+ codec
    ├── p2p-crypto/           # Ed25519 / Noise XX / age / 署名正規化
    ├── p2p-storage/          # SQLite schema、inbox/outbox、file_transfers（tokio-rusqlite）
    ├── p2p-daemon/           # libp2p swarm actor + IPC actor + 常駐 binary
    ├── p2p-cli/              # CLI binary（`p2p` コマンド、リブランド時に `yoami` へ変更）
    └── discovery-server/     # VPS 用 binary（Fly.io デプロイ）
```

## Actor パターン（必須）

```
外部コード
    │ mpsc::Sender<Command>
    ▼
[swarm actor] ──mpsc──► [storage actor]  (tokio-rusqlite / spawn_blocking)
    │
    └──mpsc──► [ipc actor]  (tokio::net::UnixListener, line-delimited JSON-RPC)
```

- `Swarm` は単一タスクが所有。外部からは `mpsc::Sender<Command>` のみ
- swarm → storage actor の直呼び禁止

## 設定ファイル

| パス | 用途 |
|---|---|
| `~/.yoami/config.toml` | ユーザー設定 |
| `~/.yoami/allowlist.toml` | Phase 1: 一層 / Phase 1b: 二層モデル（pending キュー） |
| `~/.yoami/keys/` | Ed25519 鍵ペア（OS キーチェーン優先 / age+passphrase フォールバック） |

## 命名規則

| 対象 | 規則 | 例 |
|---|---|---|
| クレート | snake_case with hyphen | `p2p-daemon`, `p2p-crypto` |
| モジュール | snake_case | `swarm_actor`, `inbox` |
| 型/トレイト | PascalCase | `SwarmActor`, `PeerInfo` |
| 定数 | SCREAMING_SNAKE_CASE | `MAX_MESSAGE_SIZE` |
| CLI コマンド | kebab-case | `p2p peer add`, `p2p send` |

## Phase 別構成変化

- **Phase 1**: `p2p-daemon` + `p2p-cli` + `p2p-crypto` + `p2p-protocol` で最小構成
- **Phase 1b**: `p2p-storage`（SQLite inbox）追加、mDNS、二層 allowlist
- **Phase 2a+**: `discovery-server` 本格稼働、adapter 群（`crates/adapters/` 以下）追加

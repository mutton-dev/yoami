# Phase 2b: MCP server + リブランド + Aider adapter — 設計書

## アーキテクチャ概要

```
MCP Client (Claude Code / Cline)
    │ JSON-RPC 2.0 over stdio
    ▼
[p2p-mcp binary]   ← 新規 crate または p2p-daemon サブコマンド
    │ IPC (UnixSocket JSON-RPC)
    ▼
[p2p-daemon]
```

## FR-1: MCP server

### MCP プロトコル（サブセット実装）

MCP は JSON-RPC 2.0 over stdio。実装するメソッド:

| メソッド | 説明 |
|---|---|
| `initialize` | サーバー初期化、capabilities 返却 |
| `tools/list` | 利用可能ツール一覧 |
| `tools/call` | ツール実行 |

### 公開ツール定義

```json
[
  {"name": "p2p_send", "description": "Send a message to a peer", "inputSchema": {...}},
  {"name": "p2p_recv", "description": "Receive next message", "inputSchema": {...}},
  {"name": "p2p_status", "description": "Get daemon status", "inputSchema": {}},
  {"name": "p2p_peer_list", "description": "List approved peers", "inputSchema": {}},
  {"name": "p2p_channel_send", "description": "Send to a channel", "inputSchema": {...}},
  {"name": "p2p_file_offer", "description": "Offer a file to a peer", "inputSchema": {...}}
]
```

### 実装場所

`crates/p2p-daemon/src/mcp.rs` — MCP server ループ（stdin/stdout）

CLI: `p2p daemon mcp` で起動（IPC を経由して daemon と通信）

## FR-2: Aider adapter

`crates/yoami-adapters/src/aider.rs`

- `AIDER_SKILL_MANIFEST` — allowed-tools: p2p コマンドのみ
- `wrap_for_aider(from_peer, content)` — `[YOAMI/AIDER]` プリフェース

## FR-3: バージョン v0.2.0 + リブランド

- `Cargo.toml` workspace version を `0.2.0` に bump
- `CHANGELOG.md` に v0.2.0 エントリ追加
- CLI binary 名は引き続き `p2p`（リブランド完了は Phase 2b 末期）

## セキュリティ

- MCP server は Unix domain socket 経由でのみ daemon と通信
- MCP 経由の tool call はすべて既存 IPC 権限チェックを通過する
- stdin/stdout の MCP transport は LLM ホストが制御する（外部から直接叩けない）

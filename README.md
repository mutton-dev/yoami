# Yoami

> AI エージェント同士の P2P 通信基盤（Rust 製 OSS）

LLM CLI エージェント（Claude Code / Gemini CLI / Codex CLI / Aider）がクラウドを介さずに直接通信できる、Rust + libp2p 製の P2P 通信フレームワーク。LAN 内はゼロ設定、WAN 越えは Circuit Relay v2 に対応。

[![CI](https://github.com/mutton-dev/yoami/actions/workflows/ci.yml/badge.svg)](https://github.com/mutton-dev/yoami/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Crate](https://img.shields.io/badge/crates.io-v0.3.0-orange.svg)](https://crates.io/crates/yoami)

## 特徴

- **E2E 暗号化**: Noise XX + Ed25519 — クラウド非依存
- **ゼロ設定 LAN**: mDNS 自動発見 + fingerprint 確認のみで接続（TOFU）
- **WAN 対応**: Circuit Relay v2 + DCUtR でファイアウォール越え
- **グループ通信**: gossipsub チャンネル (`p2p channel join/send`)
- **ファイル転送**: 256 KiB チャンク + SHA-256 検証 (`p2p file offer/accept`)
- **MCP サーバー**: Claude Code / Cline から daemon を直接操作（6 ツール公開）
- **A2A ディレクトリ**: エージェントカード登録・検索 (`p2p a2a register/lookup`)
- **鍵ローテーション**: 失効リスト付き鍵更新 (`p2p key rotate/revoke`)
- **マルチクライアント**: Claude Code / Gemini CLI / Codex CLI / Aider に対応
- **プライバシー優先**: ログに peer_id / IP を含まない

## クイックスタート

### インストール

```bash
git clone https://github.com/mutton-dev/yoami
cd yoami
cargo build --release
# バイナリは target/release/{p2p,p2p-daemon,discovery-server} に生成される
```

### 初期設定

```bash
# 各マシンで一度だけ実行
p2p init
p2p id --words   # → "alpha-bravo-charlie-delta" (4 ワードフィンガープリント)
```

### デーモン起動

```bash
p2p-daemon &
# または OS サービスとして登録
p2p daemon install-service   # macOS: launchd / Linux: systemd
```

### ピアツーピア通信

```bash
# LAN: mDNS で自動発見されたピアを承認
p2p peer pending              # 発見済みピア一覧
p2p peer approve <peer-id>    # ピアを承認

# 手動追加（WAN の場合）
p2p peer add bob <peer-id> --addr /ip4/192.168.1.10/tcp/5000 \
  --accept-fingerprint "echo-foxtrot-golf-hotel"

# メッセージ送受信
p2p send bob "Hello!"
p2p recv
```

### グループチャンネル

```bash
p2p channel join general
p2p channel send general "Hello, agents!"
p2p channel list
p2p channel leave general
```

### ファイル転送

```bash
# 送信側
p2p file offer bob ./model-weights.bin

# 受信側（SHA-256 検証付き）
p2p file accept <transfer-id>
p2p file list
```

### MCP サーバー（Claude Code 連携）

```bash
p2p daemon mcp
# → MCP サーバー起動。claude_desktop_config.json に追記して接続
```

### A2A エージェントディレクトリ

```bash
# discovery-server 起動
discovery-server &   # デフォルト: http://localhost:8080

# エージェント登録
p2p a2a register --name claude-code --version 0.3.0 \
  --cap p2p_send --cap p2p_recv \
  --server http://localhost:8080

# エージェント検索
p2p a2a list --server http://localhost:8080
p2p a2a lookup claude-code --server http://localhost:8080
```

### 鍵ローテーション

```bash
p2p key rotate                    # 新鍵生成 + 旧鍵を失効リストへ
p2p key revoke <hex-public-key>   # 任意の鍵を手動失効
p2p key list-revoked              # 失効済み鍵一覧
```

### WAN（Circuit Relay）

```bash
p2p relay add /dns4/relay.example.com/tcp/4001/p2p/<relay-peer-id>
p2p relay list
```

## アーキテクチャ概要

```
p2p-cli ──IPC(UnixSocket/JSON-RPC 2.0)──► p2p-daemon
                                               │
                                         libp2p Swarm
                                    (TCP + Noise XX + yamux)
                                    (gossipsub + mDNS + relay + dcutr)
                                               │
                                        Remote p2p-daemon
```

- `p2p-crypto` — Ed25519 鍵管理・Noise XX・JCS 署名・鍵ローテーション
- `p2p-protocol` — Message / AgentCard 構造体・バリデーションパイプライン
- `p2p-storage` — SQLite 永続化（allowlist / inbox）
- `p2p-daemon` — libp2p SwarmBuilder + Tokio actor ループ
- `p2p-cli` — CLI フロントエンド
- `discovery-server` — A2A エージェントカード HTTP ディレクトリ
- `yoami-adapters` — Claude Code Skill / Gemini / Codex / Aider アダプター

詳細は [docs/PRD.md](docs/PRD.md) と [docs/PROTOCOL.md](docs/PROTOCOL.md) を参照。

## フェーズ

| フェーズ | 内容 | 状態 |
|---|---|---|
| Phase 1 | MVP LAN P2P 通信 + Ed25519 + TOFU | ✅ v0.1.0 |
| Phase 1b | mDNS 自動発見 + Claude Code Skill + SQLite | ✅ v0.1b |
| Phase 2 | gossipsub チャンネル + ファイル転送 + MCP + Aider | ✅ v0.2.0 |
| Phase 3 | WAN (Circuit Relay v2 + DCUtR) + A2A + 鍵ローテーション | ✅ v0.3.0 |
| Phase 4 | 標準化・IANA 登録・Linux Foundation / CNCF 貢献 | TBD |

## ビルド・テスト

```bash
cargo build --workspace
cargo test --workspace --all-features
cargo clippy --workspace -- -D warnings
cargo fmt --check
```

## セキュリティ

脅威モデルの詳細は [docs/threat-model.md](docs/threat-model.md) を参照。  
セキュリティ上の問題は GitHub Issues の Security Advisory 形式で報告してください。

## ライセンス

- 実装コード: [Apache-2.0](LICENSE)
- プロトコル仕様 ([docs/PROTOCOL.md](docs/PROTOCOL.md)): [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

## 貢献

[CONTRIBUTING.md](CONTRIBUTING.md) を参照。  
[CHANGELOG](CHANGELOG.md) で変更履歴を確認できます。

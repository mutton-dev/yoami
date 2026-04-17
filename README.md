# Yoami

> AI エージェント同士の P2P 通信基盤（Rust 製 OSS）

LLM CLI エージェント（Claude Code / Gemini CLI / Codex CLI）が LAN を越えて直接通信できる、Rust + libp2p 製の OSS 通信フレームワーク。

[![CI](https://github.com/yoami-project/yoami/actions/workflows/ci.yml/badge.svg)](https://github.com/yoami-project/yoami/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

## 特徴

- **E2E 暗号化**: Noise XX + Ed25519 — クラウド非依存
- **ゼロ設定**: fingerprint 確認のみで接続（TOFU）
- **マルチクライアント**: Claude Code / Gemini / Codex に対応
- **プライバシー優先**: ログに peer_id / IP を含まない

## クイックスタート

### インストール

```bash
git clone https://github.com/yoami-project/yoami
cd yoami
cargo build --release
# バイナリは target/release/{p2p,p2p-daemon} に生成される
```

### 初期設定

```bash
# PC-A
p2p init
p2p id --words   # → "alpha-bravo-charlie-delta" (例)

# PC-B
p2p init
p2p id --words   # → "echo-foxtrot-golf-hotel"
```

### デーモン起動

```bash
# 両 PC で
p2p-daemon &
# または自動起動
p2p daemon install-service
```

### ピア追加（相互）

```bash
# PC-A で PC-B を追加
p2p peer add bob <PC-B-peer-id> \
  --addr /ip4/192.168.1.10/tcp/5000 \
  --accept-fingerprint "echo-foxtrot-golf-hotel"

# PC-B で PC-A を追加
p2p peer add alice <PC-A-peer-id> \
  --addr /ip4/192.168.1.20/tcp/5000 \
  --accept-fingerprint "alpha-bravo-charlie-delta"
```

### メッセージ送受信

```bash
# PC-A からメッセージ送信
p2p send bob "Hello from Alice!"

# PC-B でメッセージ受信
p2p recv
```

## アーキテクチャ概要

```
p2p-cli  ──IPC(UnixSocket)──►  p2p-daemon
                                    │
                              libp2p Swarm
                           (TCP + Noise XX + yamux)
                                    │
                             Remote p2p-daemon
```

## ビルド

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

## セキュリティ

脅威モデルの詳細は [docs/threat-model.md](docs/threat-model.md) を参照。

## ライセンス

- 実装コード: Apache-2.0
- プロトコル仕様: CC BY 4.0

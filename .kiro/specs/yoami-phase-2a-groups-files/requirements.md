# Phase 2a: グループメッセージ + ファイル転送 — 要件定義（骨子）

## 概要
Phase 2a は、LAN 内の複数エージェント間でのグループ通信とセキュアなファイル転送を実現。gossipsub チャンネルで 3 台以上が共通コンテキスト共有、libp2p-stream でファイル完全性検証付き転送を提供。Tier 2 adapter（Gemini CLI, Codex CLI）も同時サポート。

## 前提条件
- Phase 1b が完了していること（mDNS, allowlist, Claude Code Skill）

## 主要機能要件

### FR-1: gossipsub チャンネル
- `p2p channel create|join|leave|send|listen <name>` コマンド実装
- 3 台以上の peer が同一チャンネルで通信可能
- メッセージ配信順序保証なし（payload 層で論理時計はオプション）

### FR-2: ファイル転送（完全性検証付き）
- `p2p file offer <peer> <path>` で 100 MiB までのファイル提供
- `p2p file accept <offer-id>` で受信
- 256 KiB / chunk、全体 SHA-256 + chunk hash 検証

### FR-3: 構造化 JSON payload
- メッセージを JSON 化、Agent URI スキーム `agent://` 対応

### FR-4: Tier 2 adapter
- Gemini CLI adapter 実装
- Codex CLI adapter 実装

## 非機能要件
- ファイル受信は明示的な accept のみ（自動承認不可）
- 相手オフライン時は outbox 保持、指数バックオフ、最大 24h

## 完了基準（PRD §12 から転記）
- [ ] 3 台 LAN で共通チャンネル動作確認
- [ ] 100 MiB ファイル転送（完全性検証）成功
- [ ] Claude + Gemini + Codex で相互通信確認

---
*注: design.md と tasks.md は Phase 着手時に `/kiro:spec-design` コマンドで詳細化する*

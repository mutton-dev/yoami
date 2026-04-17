# Phase 3: WAN + A2A + 標準化準備 — 要件定義（骨子）

## 概要
Phase 3 は、LAN 外での通信実現。discovery-server によるクロス WAN peer 発見、Circuit Relay v2 フォールバック、Agent-to-Agent (A2A) Card 仕様、プロトコル標準化準備を遂行。鍵ローテ・失効管理も実装。

## 前提条件
- Phase 2b が完了していること（MCP server, リブランド）

## 主要機能要件

### FR-1: WAN 通信（Circuit Relay v2）
- Circuit Relay v2 + DCUtR による別 LAN 間 P2P 直結
- relay フォールバック機構
- 帯域 metrics (DCUtR) 測定

### FR-2: Agent Card / A2A ディレクトリ
- `p2p a2a register <agent-card.json>` で Agent 登録
- `p2p a2a lookup <agent-name>` で discovery-server 問い合わせ
- `GET /directory` 公開エンドポイント

### FR-3: 鍵ローテ・失効
- `p2p key rotate` コマンド実装
- `p2p key revoke` コマンド実装

### FR-4: プロトコル標準化準備
- 別 repo で protocol spec（CC BY 4.0）公開
- Governance v0 定義
- `agent://` IANA provisional 登録申請

### FR-5: discovery-server VPS デプロイ
- オンプレまたはクラウド VPS でのデプロイ可能性確保
- フェデレーション対応（複数 discovery-server 間の連携）

## 非機能要件
- 3 adapter（Claude / Gemini / Codex / Aider）同時稼働検証

## 完了基準（PRD §12 から転記）
- [ ] 別 LAN 間で P2P 直結通信成功
- [ ] Circuit Relay v2 フォールバック確認
- [ ] 3 adapter 同時稼働検証
- [ ] IANA provisional 受理

---
*注: design.md と tasks.md は Phase 着手時に `/kiro:spec-design` コマンドで詳細化する*

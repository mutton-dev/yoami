# Phase 2b: MCP server + リブランド + Aider adapter — 要件定義（骨子）

## 概要
Phase 2b は、Yoami daemon を MCP (Model Context Protocol) server として露出し、任意の MCP クライアント（Claude Code / Cline など）から直接操作可能にする。同時に Aider adapter サポート追加、正式名称 Yoami への repo 移行・リブランドを実行。

## 前提条件
- Phase 2a が完了していること（gossipsub, ファイル転送）

## 主要機能要件

### FR-1: MCP server 実装
- daemon を MCP server として stdlin/stdout で公開
- MCP クライアントが daemon の全 CLI コマンドを invoke 可能
- Tier 1（first-class）保証範囲として常時メンテナンス

### FR-2: Aider adapter
- Aider CLI 統合（Tier 2）
- 月 4-8h の best-effort サポート

### FR-3: リブランド実行
- repo 名を旧称から Yoami に変更
- crates.io への公開

### FR-4: telemetry 受信基盤
- discovery-server 側の opt-in telemetry データ受信実装

## 非機能要件
- Tier 1 経路（Claude Code + MCP）は常時保証
- Tier 2（Aider）は月 4-8h best-effort

## 完了基準（PRD §12 から転記）
- [ ] MCP client から daemon 呼び出し成功
- [ ] Tier 1 経路で 4 クライアント間タスク委譲動作
- [ ] リブランド後 crates.io 公開確認

---
*注: design.md と tasks.md は Phase 着手時に `/kiro:spec-design` コマンドで詳細化する*

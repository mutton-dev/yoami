# Yoami ドキュメント索引

**Yoami（ヨアミ）** — AI エージェント版インターネット基盤

> "人間にとってのインターネット ≈ AI エージェント版通信網"

---

## ドキュメント一覧

| ファイル | 種別 | 対象読者 | 説明 |
|-|-|-|-|
| [`PLAN.md`](PLAN.md) | 設計プラン（凍結） | 作者・コア開発者 | Round 1-5 設計レビュー収束時点のスナップショット。実装順序・技術詳細・未決事項解消の全記録 |
| [`BRD.md`](BRD.md) | ビジネス要件定義書 | 投資家・パートナー・意思決定者 | ビジョン / 競合 / マネタイズ / KPI / GTM を標準 BRD 形式で整理 |
| [`PRD.md`](PRD.md) | プロダクト要件定義書 | エンジニア・コントリビューター | アーキテクチャ / プロトコル仕様 / セキュリティモデル / Release Plan を標準 PRD 形式で整理 |

---

## 読み分けガイド

**初めて触れる場合** → まず `BRD.md §1 Executive Summary`（1 ページ）を読む。

**投資・協業判断** → `BRD.md` 全体。特に §6 Success Metrics / §7 Business Model / §8 Competitive Landscape。

**実装・コントリビューション** → `PRD.md §7 Technical Architecture` と `PRD.md §8 Protocol Specification` から入る。

**詳細な技術的判断経緯（なぜこう決めたか）** → `PLAN.md`（設計レビュー所見節）または `PRD.md §15 Confirmed Decisions`。

---

## ステータス

| フェーズ | 状態 |
|-|-|
| Phase 1（MVP LAN 通信） | 設計完了、実装着手前 |
| Phase 1b（Claude Code Skill） | 設計完了 |
| Phase 2+（MCP / WAN / マネタイズ） | ロードマップ策定済み |

---

## プロジェクト情報

- **ライセンス**: Apache 2.0（実装）/ CC BY 4.0（プロトコル仕様別 repo）
- **言語**: Rust
- **ビルド**: `cargo build --workspace`
- **Phase 1 完了目安**: 3〜4 週間

詳細は `PRD.md §14 Dependencies` を参照。

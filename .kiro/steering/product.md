# プロダクト概要

## ビジョン
人間にとってのインターネット（TCP/IP + HTTP + DNS）≈ AI エージェント版通信網。LLM エージェント（Claude Code / Gemini CLI / Codex CLI 等）がクラウドを介さず LAN/WAN を越えて直接 P2P 通信できる OSS 基盤。

## ターゲットユーザー
| 層 | 説明 | 時期 |
|-|-|-|
| Tier A: 個人開発者 | 複数 CLI エージェントを日常運用する dogfooding ユーザー | Phase 1〜2 |
| Tier B: OSS コミュニティ | adapter / 言語実装を貢献するエージェント開発者 | Phase 2〜3 |
| Tier C: 中小企業 | エージェント基盤の業務導入を検討する企業 | Phase 4〜5 |

## 価値提案
- **P2P 直結 + リレーフォールバック**（クラウド非依存、LAN 内サブ秒）
- **マルチクライアント Day 1**（Claude / Gemini / Codex / Aider）
- **E2E 暗号化**（Noise XX + Ed25519、TOFU fingerprint）
- **プライバシー優先**（peer_id 難読化、ログ最小化）
- **プロトコル公開**（CC BY 4.0）でベンダーロック回避
- **MCP server + A2A 互換**（Phase 2b〜）

## 現在のフェーズ
**Phase 1 MVP（LAN 内通信）— 実装着手前**
設計完了（BRD / PRD v1.0.0-draft 承認済み）、想定所要期間 3〜4 週間。

## North Star KPI（BRD §6 から転記）
- **Phase 1 完了**: GitHub Star 50、dogfooding 稼働
- **Phase 1b 完了**: Star 200、外部貢献者 1 人、telemetry 報告 10
- **Phase 2a 完了**: Star 500、Discord 30 人、telemetry 報告 25
- **Phase 2b 完了**: Star 1k、Discord 50 人、telemetry 報告 40
- **Phase 3 完了**: Star 5k、Agent Card 200、Discord 300 人、寄付 $100/月、**外部 maintainer 2 名**
- **Phase 4 完了**: telemetry 報告 500、Agent Card 2000、複数実装 2 種、LF/CNCF 申請
- **Phase 5 ローンチ**: telemetry 報告 2000、寄付/有償サポート $1k/月、LOI 3 社

撤退条件: Phase 完了時 KPI **50% 未達** → 方針見直し、**70% 未達** → 撤退検討。

## マネタイズロードマップ概要
| Phase | 収益活動 |
|-|-|
| 1〜2 | ゼロ。OSS 構築・コミュニティ獲得 |
| 3 | GitHub Sponsors / Polar 寄付受付。個人受託並走 |
| 4 | 有償サポート / 導入コンサル（$10k〜/プロジェクト） |
| 5 | マネージド discovery/Relay SaaS（$5〜$50/月）、プレミアム Agent 名（$10〜$500/年） |
| 6+ | エンタープライズ版（$5k〜$50k/年）、マーケットプレイス（GMV 5〜10%） |

採用しない手法: 独自トークン・広告・メタデータ販売。

## 設計原則・制約
- **ライセンス**: Rust 実装 Apache 2.0 / プロトコル仕様 CC BY 4.0（別 repo）
- **認証**: Ed25519 公開鍵（Peer ID = multihash）、Noise XX、TOFU
- **wire format**: canonical JSON（JCS RFC 8785）v1.0 凍結
- **IPC**: UnixListener + line-delimited JSON-RPC
- **秘密鍵保管**: macOS Keychain / Linux secret-service / age AEAD フォールバック
- **telemetry**: opt-in のみ、peer_id / IP / payload 送信禁止
- **法人化ゲート**: Year 2 Q4 pre-ゲート → Year 3 Q1/Q2 本ゲート
- **LF/CNCF 寄贈申請**: Phase 4 後半（外部 maintainer 2 名 + commit author 3 社後）

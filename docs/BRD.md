# Yoami — ビジネス要件定義書 (BRD)

**バージョン**: 1.0.0-draft  
**作成日**: 2026-04-18  
**ステータス**: 承認済み（Round 1-5 設計レビュー収束）  
**ライセンス**: Apache 2.0（実装）/ CC BY 4.0（プロトコル仕様別 repo）

---

## 目次

1. [Executive Summary](#1-executive-summary)
2. [Business Problem](#2-business-problem)
3. [Vision & Mission](#3-vision--mission)
4. [Goals & Non-Goals](#4-goals--non-goals)
5. [Target Market](#5-target-market)
6. [Success Metrics](#6-success-metrics)
7. [Business Model](#7-business-model)
8. [Competitive Landscape](#8-competitive-landscape)
9. [GTM & Community Strategy](#9-gtm--community-strategy)
10. [Governance & Licensing](#10-governance--licensing)
11. [Financial Outlook](#11-financial-outlook)
12. [Risks & Mitigations](#12-risks--mitigations)

---

## 用語集

| 用語 | 定義 |
|-|-|
| Yoami | 本プロジェクトの恒久名（ヨアミ、Yoh-ah-mee）。世（yo）+ 編み（ami）=「世界を編む」 |
| P2P | Peer-to-Peer。中央サーバーを介さず端末間で直接通信する方式 |
| LLM | Large Language Model。大規模言語モデル |
| エージェント | LLM を組み込んだ自律的タスク実行システム（Claude Code / Gemini CLI 等） |
| Peer ID | Ed25519 公開鍵の multihash。エージェントの永続的識別子 |
| MCP | Model Context Protocol。Anthropic が策定した LLM ツール統合標準 |
| A2A | Agent-to-Agent。Google が策定した HTTP ベースのエージェント間通信標準 |
| adapter | Yoami daemon を各 AI クライアント（Claude Code 等）に接続するプラグイン |
| discovery-server | Peer ID 登録・検索を提供する軽量 HTTP サーバー |
| Relay | NAT 越えを補助する中継ノード（Circuit Relay v2） |
| Phase | 開発フェーズ（Phase 1 = MVP 〜 Phase 5+ = マネタイズ）。詳細は PRD §12 |
| North Star KPI | ネットワーク効果を近似する合成指標 |
| Tier | adapter の公式サポートレベル分類（Tier 1〜3） |
| バス係数 | プロジェクト継続に必要な最小人数。現状 1（作者単独） |
| TOFU | Trust On First Use。初回接続時に fingerprint を確認し以降は信頼する方式 |

---

## 1. Executive Summary

Yoami は、**LLM AI エージェント（Claude Code / Gemini CLI / Codex CLI 等）がインターネットを越えて直接 P2P 通信するための OSS 基盤**である。

人間にとってのインターネットが TCP/IP + HTTP + DNS で成り立つように、Yoami はエージェント世界の通信網として **libp2p + Noise XX + 独自プロトコル + discovery-server** を提供する。

**一行ビジョン**: "人間にとってのインターネット ≈ AI エージェント版通信網"

**主要な差別化**:
- P2P 直結 + リレーフォールバック（クラウド非依存）
- マルチクライアント Day 1（Claude / Gemini / Codex / Aider）
- MCP server + A2A 互換を Phase 2b から搭載
- プロトコル公開（CC BY 4.0）でベンダーロック回避
- プライバシー優先（E2E、peer_id 難読化、ログ最小化）

**開発ステータス**: Phase 1（MVP）設計完了、実装着手前  
**想定所要期間**: Phase 1 完了まで 3〜4 週間  
**ライセンス**: Apache 2.0（永続無料コア）  
**作者**: 個人開発（バス係数 1）、Year 3 法人化判断ゲートあり

*技術詳細は PRD を参照。*

---

## 2. Business Problem

### 現状の課題

AI エージェント同士の協調は、現在以下の手段に依存している：

| 現状手段 | 問題点 |
|-|-|
| クラウド API 経由（OpenAI / Anthropic 等） | レイテンシ増加、コスト累積、ベンダーロック、プライバシーリスク |
| 共有ファイル（Git / Dropbox / S3） | リアルタイム通信不可、ファイル管理コスト、競合 |
| 手動コピペ / 人間仲介 | スケール不可、人間の負荷増大、ミス多発 |
| Slack Bot / Discord Bot | クラウド集中、レート制限、月額コスト、API 変更リスク |

### 機会

- **エージェント普及加速**: Claude Code / Gemini CLI / Codex CLI 等の個人 PC エージェントが急増中
- **P2P 基盤の空白**: libp2p は堅牢だが、エージェント統合はゼロ。Matrix / Nostr はエージェント特化でない
- **標準化レース**: 2026 年に OpenAI / Google / Anthropic / AutoGen / LangGraph が Agent 間通信標準を相次いで提案予定。先行実装で事実上の標準を狙う

### 解決する問題

Yoami は以下を同時解決する：

- **レイテンシ**: P2P 直結で LAN 内はサブ秒
- **コスト**: 中間クラウド不要
- **プライバシー**: E2E 暗号化、peer_id 難読化
- **ベンダーロック**: プロトコル公開、マルチクライアント
- **運用負荷**: daemon 常駐、CLI 1 コマンド

---

## 3. Vision & Mission

### ミッション

> AI エージェントが場所・ベンダーを問わず、安全かつ低コストで直接通信・協調できる標準基盤を OSS として提供する。

### ビジョン

**人間にとってのインターネット ≈ AI エージェント版通信網**

| 人間のインターネット | Yoami での相当物 |
|-|-|
| TCP/IP | libp2p + Noise XX |
| IP アドレス | Peer ID（Ed25519 hash） |
| DNS | discovery-server + Agent Card |
| ドメイン / URL | `agent://<name>.<namespace>/<skill>` |
| HTTP | 独自プロトコル（canonical JSON + 署名） |
| SMTP / Inbox | SQLite inbox |
| IRC / Matrix | gossipsub チャンネル |
| FTP | libp2p-stream ベースチャンク転送 |
| TLS + 証明書 | Noise + TOFU + 将来 Web of Trust |
| CA / Let's Encrypt | 将来 agent namespace registry |
| HTTP 402 | 将来 x402 / L402 互換 payload 型 |

### 長期ビジョン（Year 3+）

- エージェント間マイクロペイメント（x402 / L402）
- Linux Foundation AI & Data / CNCF Sandbox 寄贈
- プロトコル v1.0 正式凍結と複数実装の共存
- プレミアム Agent 名マーケットプレイス

---

## 4. Goals & Non-Goals

### ビジネス目標

| 期間 | 目標 |
|-|-|
| Year 1 Q1（Phase 1） | 同一 LAN で手動 Peer ID + テキスト送受信（dogfooding） |
| Year 1 Q2（Phase 1b） | Claude Code Skill 経由でエージェント→エージェント委譲。GitHub Star 200 |
| Year 1 Q3-Q4（Phase 2） | ファイル共有・gossipsub チャンネル・MCP server。Star 1k |
| Year 2（Phase 3） | WAN 対応・A2A 互換・有償サポート開始。Star 5k |
| Year 3（Phase 4-5） | 法人化判断・SaaS 化・エンタープライズ展開 |

### 非目標（明示的に作らないもの）

- スマートフォン / モバイルアプリ（Phase 5+）
- 独自トークン / 暗号通貨決済
- inbox のデバイス間同期
- IETF / W3C 正式標準化（Linux Foundation AI & Data を現実解として目指す）
- MVP での SAML / 監査ログ
- エンドポイント侵害後の機密保護（OS の責務）
- 量子耐性暗号（Phase 6+ 検討）
- 匿名性（Tor 相当）

---

## 5. Target Market

### 想定ユーザー 3 層

| 層 | 規模 | 時期 | 説明 |
|-|-|-|-|
| **Tier A: 個人開発者** | 個人〜数人 | Phase 1〜2 | 複数 CLI エージェント（Claude Code 等）を日常運用する開発者。dogfooding ユーザー |
| **Tier B: OSS コミュニティ** | 数十〜数千人 | Phase 2〜3 | エージェント開発者コミュニティ。adapter / 言語実装を貢献する主体 |
| **Tier C: 中小企業** | 数人〜数十人 | Phase 4〜5 | エージェント運用を業務に取り込んだ企業。有償サポートの主要購買者 |

### アドレス可能市場（定性評価）

- 2025 年現在、Claude Code / Gemini CLI ユーザーは急増中
- 個人開発者 Tier A は無料獲得、コミュニティ Tier B は口コミ + OSS 貢献で拡大
- 中小企業 Tier C は有償サポート（$10k〜/プロジェクト）を Phase 4 から狙う

---

## 6. Success Metrics

### 計測基盤

WAU（週次アクティブユーザー）の直接計測はプライバシー優先設計と矛盾するため、**合成指標**で代用する。

合成指標の構成:
- GitHub Star 数
- Discord メンバー数
- opt-in telemetry 週次 ping 数（Phase 1b 以降）
- crates.io 月次 download 数
- 外部 maintainer 数（commit 権限保有者）

### Phase 別 North Star KPI

| マイルストーン | KPI（合成指標）|
|-|-|
| Phase 1 完了 | GitHub Star 50、自分+α が dogfooding |
| Phase 1b 完了 | 週次 blog 10 本、デモ動画 3 本、Star 200、外部貢献者 1 人、telemetry 報告 10 |
| Phase 2a 完了 | Star 500、Discord 30 人、Tier 2 adapter 2 種稼働、telemetry 報告 25 |
| Phase 2b 完了 | Star 1k、Discord 50 人、Tier 1 (MCP) + Tier 2 合計 4 経路稼働、telemetry 報告 40 |
| Phase 3 完了 | Star 5k、telemetry 報告 50、Agent Card 200、Discord 300 人、寄付 $100/月、**外部 maintainer 2 名**、IANA provisional 受理 |
| Phase 4 完了 | telemetry 報告 500、Agent Card 2000、Discord 1000 人、月次 PR 20+、複数実装 2 種、commit author 3 社、LF/CNCF 申請受付 |
| Phase 5 ローンチ | telemetry 報告 2000、寄付 / 有償サポート $1k/月、エンタープライズ LOI 3 社 |

### 撤退条件

- 各 Phase 完了時点で KPI **50% 未達** → 方針見直し
- 各 Phase 完了時点で KPI **70% 未達** → 撤退検討

### 法人化 2 段階ゲート

| ゲート | 条件 | 時期 |
|-|-|-|
| **pre-ゲート** | 有償サポート 2 件受注 OR エンタープライズ LOI 3 社獲得 | Year 2 Q4 |
| **本ゲート** | pre-ゲート達成 + KPI 70% 達成 | Year 3 Q1（未達なら Q2 後倒し） |
| **法人化断念** | Year 3 Q2 時点 2 回連続未達 | — |

---

## 7. Business Model

### 基本原則

- コアプロトコルと reference 実装は **永続無料（Apache 2.0）**
- マネタイズ層はサービス / B2B / ブランド冠
- 独自トークン / 広告 / メタデータ販売は**採用しない**

### 改訂タイムライン

| Phase | 収益活動 |
|-|-|
| 1〜2 | なし。OSS 構築とコミュニティ獲得 |
| 3 | GitHub Sponsors / Polar / OpenCollective 設置（寄付受付）。**個人受託開発並走**（生活費と OSS 開発時間の分離） |
| 4 | **有償サポート / 導入コンサル**（プロジェクト $10k〜）、エンタープライズ 3 社パイロット無償 |
| 5 | **マネージド discovery/Relay SaaS**（月 $5〜$50）、**プレミアム Agent 名**（$10〜$500/年） |
| 6+ | **エンタープライズ版**（年 $5k〜$50k）、**マーケットプレイス**（GMV 5〜10%） |

### 採用しないマネタイズ手法

- 独自トークン / 暗号通貨
- 広告 / ランキング操作
- メタデータ販売

---

## 8. Competitive Landscape

### 6 競合比較

| 競合 | 強み | 弱み | Yoami のポジション |
|-|-|-|-|
| Anthropic MCP | 単一ホスト内ツール統合、SDK 充実 | 横方向未整備、単一ベンダー | **MCP / A2A 包含トランスポート層**。MCP server を Phase 2b から搭載 |
| Google A2A | Agent Card / HTTPS、企業グレード | HTTPS 前提、P2P 薄い | **A2A 互換個人 PC ランタイム** |
| libp2p 素 | 堅牢、多言語実装 | エージェント統合ゼロ | **libp2p エージェント統合プロダクト** |
| Matrix | 成熟 E2E、フェデレーション | 人間チャット中心、重い | **Matrix 軽量・AI 特化版** |
| Nostr | ID 署名モデル、シンプル | リレー中心、P2P 弱い | **Nostr エージェント特化 + P2P 直結** |
| Slack Bot | 普及、UI 充実 | クラウド集中、レート制限 | **クラウド非依存** |

### コア差別化ポイント

1. P2P 直結 + リレーフォールバック（個人 PC first）
2. マルチクライアント Day 1（Claude / Gemini / Codex / Aider / Cursor / Continue）
3. MCP server + A2A 互換を Phase 2b から搭載（既存プロトコル包含）
4. プロトコル公開 + マルチ実装歓迎（ベンダーロック回避）
5. プライバシー優先（E2E、peer_id redaction、ログ最小化）

### 2026 標準化ラッシュへの対応

OpenAI / Google / Anthropic / AutoGen / LangGraph / CrewAI が Agent 間通信標準を相次いで発表予定。

**対応方針**:
- `docs/competitive-landscape.md` を**四半期更新**
- 主要ベンダーが P2P 発表後 **60 日以内**に互換レイヤ実装 OR 撤退判断（pivot 判断基準）
- 再ポジション: "MCP / A2A を包含するトランスポート層"、Anthropic を "初日取り込み対象" として扱う

---

## 9. GTM & Community Strategy

### Phase 1 から開始するアウトリーチ

| 施策 | 内容 | 頻度 |
|-|-|-|
| 週次ブログ | 開発日記 / 技術解説 / ユースケース。Zenn / dev.to クロスポスト | 週 1 本 |
| 月次デモ動画 | "Claude Code 2 台でタスク分担" / "ファイル P2P 共有" 等 | 月 1 本 |
| SNS | X（旧 Twitter）+ Bluesky。ハッシュタグ `#AIAgentMesh` | 随時 |
| Show HN / Reddit | Phase 1b / Phase 2 / Phase 3 完了時の 3 回 | Phase 完了時 |
| カンファレンス | RustConf / AI Engineer Summit / FOSDEM / OSC / builderscon | 年 1〜2 回 |

### コミュニティ運営

| 施策 | 開始時期 |
|-|-|
| GitHub Discussions（フォーラム代替） | Phase 1 |
| 週次 office hour（YouTube Live / X Spaces） | Phase 1b |
| Discord（100 人超えたら開設） | Phase 2 |
| 月次コミュニティコール（Zoom） | Phase 2 |
| RFC プロセス（Rust RFC 形式） | Phase 3 |

### ガバナンスロードマップ

- Phase 3: Governance v0（PR process / RFC template / steering committee）
- Phase 3: プロトコル spec を**独立 repo + CC BY 4.0** 分離
- Phase 4: Linux Foundation AI & Data / CNCF Sandbox 寄贈申請（外部 maintainer 2 名 + commit author 3 社後）

---

## 10. Governance & Licensing

### ライセンス方針

| 対象 | ライセンス | 理由 |
|-|-|-|
| Rust 実装（crates 全体） | **Apache 2.0** | 企業採用しやすい OSS 標準 |
| プロトコル仕様（別 repo） | **CC BY 4.0** | 他言語実装・フォーク実装を促進 |
| adapter（Tier 2/3） | Apache 2.0 | 統一管理 |

### 商標・スクワッティング対策

- `Yoami` ブランドを米国 / EU / 日本で商標登録（Phase 3 前後）
- プレミアム名（主要 AI ベンダー名等）は予約語リストで保護
- UDRP 風異議プロセスを規約に明記

### フォーク対策

- 商標は Rust 実装側に保有（"Yoami 互換" 表記は可）
- spec は CC BY 4.0（自由実装歓迎）
- コアプロトコルは別 repo 管理で独立性を担保

---

## 11. Financial Outlook

### Year 別収益予測（保守的シナリオ）

| 年 | 主な収益源 | 想定収益 |
|-|-|-|
| Year 1 | ゼロ（個人受託並走で生活費補填） | ¥0 |
| Year 2 | 寄付 $100/月 + 個人受託 | ~$1.2k/年 |
| Year 3 | 有償サポート $200/月 + 寄付 | ~$2.4k/年 |
| Year 3+（法人化後） | SaaS + エンタープライズ | seed 調達後に再計画 |

### 個人受託並走戦略

- Phase 3 から個人受託開発を並走（OSS 時間と生活費の財務分離）
- 受託案件は Yoami 関連ドメイン（AI エージェント構築 / P2P 通信）に限定推奨

### 法人化判断フロー

```
Year 2 Q4 → pre-ゲート判定
├─ 達成（有償サポート 2 件 OR LOI 3 社）
│   └─ Year 3 Q1 本ゲート（KPI 70%）
│       ├─ 達成 → 法人化 + seed pitch
│       └─ 未達 → Year 3 Q2 に後倒し
└─ 未達
    └─ Year 3 Q2 本ゲート
        ├─ 達成 → 法人化
        └─ 未達 → 法人化断念、OSS 副業継続
```

---

## 12. Risks & Mitigations

| リスク | 対応 |
|-|-|
| **Anthropic MCP 横方向拡張** | MCP server を Phase 2b から搭載、"既に対応済み" で対抗、再ポジション |
| **Google A2A 企業採用** | A2A 互換個人 PC ランタイム、GCP Marketplace 展開検討 |
| **2026 年標準化ラッシュ** | competitive-landscape.md 四半期更新、60 日以内 pivot 判断基準 |
| **バス係数 1 燃え尽き** | Phase 3 寄付、Phase 4 有償サポート、Year 3 法人化ゲート |
| **ブランド弱小** | Phase 2b 前リブランド（Yoami）、商標サーチ + ドメイン取得 |
| **ネットワーク効果不発** | GTM §9 施策を Phase 1 から実行、KPI 撤退条件 |
| **OSS 中立性損失** | コア永続無料、spec 別 repo (CC BY 4.0)、独立ガバナンス |
| **プロトコルフォーク** | Governance v0、spec 別ライセンス、商標保有 |
| **悪用（違法取引等）** | SECURITY.md + abuse@ 設置、Phase 4 opt-in blocklist |
| **輸出管理（EAR）** | README Export Notice、BIS TSU 通知（OSS 公開時） |
| **規制（EU AI Act / GDPR / 電通）** | SaaS 化時に正式法務レビュー。それまで "個人利用・小規模コミュニティ" 明示 |
| **サプライチェーン汚染** | cosign + SLSA + SBOM + cargo-vet |
| **NAT 越え失敗** | Phase 3 Circuit Relay v2 + 帯域 metrics / cap |
| **量子耐性** | Phase 6+ で PQ Noise 検討、現状は範囲外 |

---

*技術詳細は `PRD.md` を参照。本文書は経営判断・投資判断のための BRD として位置づける。*  
*ドキュメント索引は `README.md` を参照。*

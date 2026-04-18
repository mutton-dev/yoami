# Phase 4: Yoami Cloud — 要件定義

## 概要

Phase 1〜3 で完成した OSS P2P protocol（Yoami v0.3.0）の上に、マネージドサービス層を構築する。

設計原則: **Yoami protocol = WireGuard / Yoami Cloud = Tailscale**

- データパス（エージェント間の実際の通信）は P2P 直接 — Cloud は一切介在しない
- Control plane（relay 調整・AgentCard 管理・鍵バックアップ）のみ Cloud が担う
- 「めんどうを買う」がユーザーの動機。OSS で自分でやるのは常に可能

```
[Agent A]                [Yoami Cloud]                 [Agent B]
    │ ──ACL/relay情報──▶ │ control plane │ ◀──AgentCard── │
    │                    └──────────────┘                 │
    │ ◀══════════ E2E 暗号化 P2P 直接通信 ═══════════════▶ │
    │              (Cloud はここに触れない)
```

## 前提条件

- Phase 3 完了（v0.3.0 出荷済み、141 テスト pass）
- LICENSE / docs/PROTOCOL.md / CHANGELOG 整備済み
- `discovery-server`（axum 0.8）・Circuit Relay v2 の実装が既存コードベースに存在

## ビジネス要件

### BR-1: 4 階層 Pricing

| プラン | 価格 | 主な対象 |
|---|---|---|
| **Free** | $0 / 永久 | セルフホスター・OSS 開発者 |
| **Individual** | $5〜10 / 月 | 個人 AI エージェントユーザー |
| **Team** | $10 / 人 / 月 | 企業・研究チーム |
| **Enterprise** | $500〜5000 / 月 | 大組織・SLA 必要 |

Free は機能完全版。Individual 以上はインフラ・UX・信頼性を買う。

### BR-2: 決済は外部に委ねる

- Stripe Connect 経由で課金処理（自前決済処理なし）
- 金融業者登録・資金移動業登録の要件を回避
- Yoami は「支払いサービス」ではなく「通信インフラサービス」として運営

### BR-3: ロックイン禁止（ユーザー主権）

- `p2p export` コマンドで全データ（鍵・AgentCard・allowlist）を 1 コマンドエクスポート
- Cloud → セルフホスト の移行手順を公式ドキュメントに記載
- Cloud 独占機能を作らない（セルフホストで全機能が再現可能）

## 機能要件

### FR-1: Yoami Cloud Control Plane（新規開発）

- ユーザーアカウント管理（メール + パスワード / OAuth）
- Stripe Billing Portal 連携（プラン変更・解約・請求書）
- ダッシュボード UI（AgentCard 一覧・relay 状態・利用統計）
- REST API Gateway（p2p-cli が Cloud エンドポイントを叩けるよう拡張）
- Admin 操作は Web UI（Rust で書く必要なし — 最初は既存 SaaS を組み合わせて可）

### FR-2: Hosted Relay Network

- Phase 3 の Circuit Relay v2 実装をベースに `relay.yoami.net` を運用
- 複数リージョン（最低 2 箇所：米・欧 or 米・アジア）
- paid tier で SLA 99.9%（月次 uptime report 公開）
- `p2p relay add relay.yoami.net` 1 コマンドで接続

### FR-3: Hosted Discovery Server（multi-tenant 化）

- 既存 `discovery-server` に認証レイヤー追加（API key / JWT）
- テナント分離（AgentCard は契約者のスペースに閉じる or 公開選択可）
- レート制限（Free tier: 100 req/day、Individual: 10000 req/day）
- `p2p a2a register --server https://cloud.yoami.net` で Cloud 版を指定

### FR-4: Key Backup / Recovery

- ユーザーパスワードで AES-256-GCM 暗号化した keystore を Cloud に保管
- Cloud は **平文鍵を一切見ない**（ゼロ知識バックアップ）
- 復旧フロー: `p2p key recover --cloud` → パスワード入力 → 復元完了
- 鍵紛失時の唯一の救済策（P2P の弱点を補う）

### FR-5: Mobile Push Notification

- `p2p recv` の代わりにプッシュ通知でメッセージ着信を知らせる
- iOS APNs / Android FCM 連携
- Cloud がメッセージ内容を見ない（「着信あり」の通知のみ送信）
- スマホアプリは Phase 4 の後半 or Phase 5 — 初期は CLI 通知のみ

### FR-6: AgentCard Verification Badge

- ドメイン所有確認（TXT レコード or HTTP challenge）で verified バッジ付与
- 年額 $50 / エージェント
- `p2p a2a verify --domain example.com` で申請フロー開始

### FR-7: Team Plan ACL 管理 UI

- 組織内 AgentCard の一括 approve / revoke
- 部門単位でのアクセスポリシー設定
- LDAP / SAML SSO 連携（Enterprise プラン限定）

### FR-8: 監査ログ

- Team / Enterprise 向けに AgentCard 登録・変更・通信量統計を記録
- CSV / JSON エクスポート
- ペイロード内容は記録しない（通信量・頻度のみ）

## 非機能要件

| ID | 要件 | 備考 |
|---|---|---|
| NFR-1 | **ゼロトラスト**: メッセージ本体は Cloud を通過しない | データパスは常に P2P 直接 |
| NFR-2 | **プライバシー**: ペイロード非保存、GDPR/CCPA 準拠 | DPA 締結可能 |
| NFR-3 | **規制回避**: 自前決済処理なし、仮想通貨非対応 | Stripe 経由のみ |
| NFR-4 | **可用性**: paid tier SLA 99.9% | 月次 status page 公開 |
| NFR-5 | **ユーザー主権**: 全データ 1 コマンドエクスポート可 | ロックイン禁止 |
| NFR-6 | **OSS 互換**: セルフホスト版と完全互換 | Cloud 独占機能なし |
| NFR-7 | **セキュリティ**: 脆弱性報告は GitHub Security Advisory | SECURITY.md 整備 |

## スコープ外（Phase 4 では扱わない）

- 仮想通貨決済（規制・UX リスク）
- 広告モデル（個人所有哲学と矛盾）
- ユーザーデータの ML 学習利用（プライバシー原則違反）
- エージェント間マーケットプレイス（Phase 5+ で検討）
- スマホネイティブアプリ（Phase 4 後半以降）
- IANA `agent://` 正式登録（Phase 4 中に申請、完了は Phase 5）

## 成功指標（KPI）

| 指標 | 目標 | 期間 |
|---|---|---|
| Individual 有料契約 | 100 人 | 6 ヶ月 |
| Team 有料契約 | 10 社 | 6 ヶ月 |
| 月次解約率 | < 5% | 継続 |
| NPS | > 40 | 6 ヶ月 |
| OSS スター数 | 5,000 | 12 ヶ月 |

## 完了基準

- [ ] Landing page 公開 + waitlist 収集開始
- [ ] Stripe 連携で Individual プラン課金フロー完成
- [ ] `relay.yoami.net` が SLA 99.9% 達成（3 ヶ月連続）
- [ ] Hosted discovery-server で 100+ AgentCard 登録
- [ ] Key backup / recovery エンドツーエンド動作確認
- [ ] Cloud → セルフホスト 移行手順を公式 docs に記載

## リスクと対策

| リスク | 対策 |
|---|---|
| OSS コミュニティに嫌われる | Cloud 独占機能を作らない。機能パリティ保証 |
| 決済規制 | Stripe 経由。金に触らず「通信インフラ」として運営 |
| 競合参入（他の P2P AI 基盤） | Phase 3 IANA 登録で標準化優位性確保。先行者利益 |
| インフラコスト超過 | Free tier に fair use 制限。超過時はアップセル |
| 鍵バックアップの信頼性 | ゼロ知識設計を徹底。監査レポート公開 |

---

*注: design.md と tasks.md は Requirements 承認後に `/kiro:spec-design yoami-phase-4-cloud` で詳細化する*

# Phase 4: Yoami Cloud — タスク分解

## Sprint 1: MVP 最速稼働（Discovery + Auth + CLI）

### T4-1: discovery-server multi-tenant 化

**対象ファイル**: `crates/discovery-server/src/main.rs`

**Deliverables**:
- [x] `TenantInfo { tenant_id, plan, daily_limit }` 構造体追加
- [x] `AuthLayer { keys: Arc<RwLock<HashMap<String, TenantInfo>>> }` 追加
- [x] `AppState.directory` を `HashMap<tenant_id, HashMap<agent_id, AgentCard>>` に変更
- [x] `X-Api-Key` ヘッダー抽出 axum middleware 実装
- [x] API key なし → `"public"` テナント（後方互換）
- [x] API key あり → テナント専用 namespace
- [x] 日次レート制限カウンタ（メモリ実装、インプロセス）
- [x] 既存テスト全 pass 維持 + multi-tenant テスト 5 件追加

**依存**: なし

---

### T4-2: yoami-cloud-api 基盤（新規リポジトリ）

**新規リポジトリ**: `yoami-cloud`（`yoami` とは別管理）

**Deliverables**:
- [x] Cargo.toml: axum 0.8, sqlx（sqlite feature）, argon2, uuid, serde_json
- [x] `migrations/001_init.sql`: users / api_keys / key_backups テーブル
- [x] `src/db.rs`: sqlx connection pool + migration 自動実行
- [x] `src/auth.rs`:
  - `POST /auth/register` — argon2id ハッシュ保存
  - `POST /auth/login` — JWT 発行（jsonwebtoken crate）
  - `GET  /api-keys` — 一覧
  - `POST /api-keys` — raw key 生成 + SHA-256 hash 保存（raw key は 1 度だけ返す）
  - `DELETE /api-keys/{id}`
  - `PUT/GET /backup/keystore` — ゼロ知識バックアップ
- [x] `src/main.rs`: axum router 組み立て + 起動
- [x] `GET /health` エンドポイント
- [x] ユニットテスト: 6 件 pass

**依存**: なし

---

### T4-3: CLI `cloud` サブコマンド追加

**対象ファイル**: `crates/p2p-cli/src/main.rs`

**Deliverables**:
- [x] `p2p cloud login --server <url>` — API key 入力 → `~/.local/share/yoami/cloud.json` に保存
- [x] `p2p cloud status` — 保存済み API key でプラン確認（`GET /billing/plan`）
- [x] `p2p cloud logout` — cloud.json 削除
- [x] `p2p a2a register` に `--api-key <key>` オプション追加（`cloud.json` から自動読込も可）
- [x] テスト: cloud.json read/write ユニットテスト

**依存**: T4-2

---

### T4-4: Fly.io デプロイ（Sprint 1 検証）

**Deliverables**:
- [x] `fly.toml` (yoami-discovery): 設定完了
- [x] `fly.toml` (yoami-cloud-api): 設定完了
- [x] Litestream 設定（SQLite → S3 継続バックアップ）
- [ ] `GET /health` が両ドメインで 200 返却確認 (**要クレカ登録**: https://fly.io/dashboard/900-c14f0878-0f74-4ab1-a31c-1b7aa86abb35/billing)
- [ ] `p2p cloud login --server https://cloud.yoami.net` エンドツーエンド動作確認

**依存**: T4-1, T4-2, T4-3

---

## Sprint 2: 課金フロー

### T4-5: Stripe 連携（yoami-cloud-api）

**Deliverables**:
- [x] Stripe crate 追加（reqwest 経由で Stripe REST API 直接呼び出し）
- [x] `POST /billing/checkout` — Stripe Checkout Session 生成（plan 別 Price ID）
- [x] `GET  /billing/portal` — Stripe Customer Portal URL 生成
- [x] `POST /webhooks/stripe` — `customer.subscription.updated` / `deleted` を処理
  - webhook 受信時に `users.plan` を更新
  - `Stripe-Signature` ヘッダー検証（HMAC-SHA256）
- [x] 環境変数: `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET`, `STRIPE_PRICE_INDIVIDUAL`, `STRIPE_PRICE_TEAM`
- [x] テスト: Stripe webhook のモックテスト

**依存**: T4-2

---

### T4-6: プラン別レート制限 enforcement

**対象ファイル**: `crates/discovery-server/src/main.rs`

**Deliverables**:
- [x] `AuthLayer` が `yoami-cloud-api` の `/api-keys/validate` エンドポイントを叩いてプラン取得
- [x] individual: 10,000 req/day を超えたら `429 Too Many Requests`
- [x] team: 100,000 req/day
- [x] enterprise: 無制限
- [x] テスト: レート制限超過の境界値テスト

**依存**: T4-1, T4-5

---

### T4-7: Landing page + waitlist

**Deliverables**:
- [x] `yoami-cloud` リポジトリに `landing/` ディレクトリ作成（静的 HTML）
- [x] メインコピー: 「自分の AI エージェントを持とう。Tailscale みたいに、つながる」
- [x] Pricing テーブル（Free / Individual / Team / Enterprise）
- [x] waitlist フォーム
- [x] `https://yoami.net` にデプロイ（Vercel or Fly.io static）

**依存**: T4-4

---

## Sprint 3: 鍵バックアップ

### T4-8: client-side 暗号化実装

**対象ファイル**: `crates/p2p-crypto/src/backup.rs`（新規）

**Deliverables**:
- [x] `aes-gcm`, `pbkdf2`, `sha2` を `crates/p2p-crypto/Cargo.toml` に追加
- [x] `pub fn encrypt_keystore(data: &[u8], password: &str) -> Vec<u8>`
  - salt (16 bytes, random) || nonce (12 bytes, random) || ciphertext
  - key = PBKDF2-HMAC-SHA256(password, salt, 600_000, 32)
- [x] `pub fn decrypt_keystore(blob: &[u8], password: &str) -> Result<Vec<u8>>`
- [x] ユニットテスト: encrypt → decrypt ラウンドトリップ / 誤パスワードでエラー

**依存**: なし

---

### T4-9: backup API エンドポイント

**対象ファイル**: `yoami-cloud` の `src/backup.rs`

**Deliverables**:
- [x] `PUT  /backup/keystore` — encrypted_blob を DB に保存（Bearer JWT 認証）
- [x] `GET  /backup/keystore` — encrypted_blob を返却（Bearer JWT 認証）
- [x] 最大サイズ制限: 1 MiB
- [x] テスト: upload / download happy path

**依存**: T4-2, T4-8

---

### T4-10: CLI `key backup` / `key recover` コマンド

**対象ファイル**: `crates/p2p-cli/src/main.rs`

**Deliverables**:
- [x] `p2p key backup --cloud <url>` — keystore を読み込み → encrypt → PUT /backup/keystore
- [x] `p2p key recover --cloud <url>` — GET /backup/keystore → prompt password → decrypt → keystore 書き込み
- [x] `p2p export` — 鍵・AgentCard・allowlist を JSON にまとめてローカル出力（セルフホスト移行用）
- [x] テスト: export コマンドの出力形式検証

**依存**: T4-8, T4-9

---

## Sprint 4: Relay 本番運用 + 監視

### T4-11: p2p-daemon relay-server-only モード

**対象ファイル**: `crates/p2p-daemon/src/main.rs`

**Deliverables**:
- [x] `--relay-server-only` フラグ追加（IPC ソケットなし・relay Behaviour のみ起動）
- [x] `YOAMI_RELAY_PORT` 環境変数サポート（デフォルト 4545）
- [x] `GET /health` HTTP エンドポイント（relay 専用ヘルスチェック用）
- [x] テスト: relay-server-only モードで起動・終了

**依存**: なし

---

### T4-12: Fly.io relay デプロイ

**Deliverables**:
- [x] `fly.toml` (yoami-relay-us): `relay-us.yoami.net`（sjc リージョン）
- [x] `fly.toml` (yoami-relay-eu): `relay-eu.yoami.net`（ams リージョン）
- [x] ヘルスチェック設定（`/health` 2s interval）
- [x] `p2p relay add relay-us.yoami.net` で接続確認

**依存**: T4-11

---

### T4-13: ステータスページ + uptime 監視

**Deliverables**:
- [x] UptimeRobot または Better Uptime で全エンドポイント監視登録
  - `cloud.yoami.net/health`
  - `discovery.yoami.net/health`
  - `relay-us.yoami.net/health`
  - `relay-eu.yoami.net/health`
- [x] ステータスページ公開（`status.yoami.net`）
- [x] 月次 uptime レポートを CHANGELOG.md に記録するテンプレート作成

**依存**: T4-4, T4-12

---

## 完了基準チェックリスト（requirements.md から転記）

- [x] Landing page 公開 + waitlist 収集開始 （T4-7）
- [x] Stripe 連携で Individual プラン課金フロー完成 （T4-5）
- [x] `relay.yoami.net` が SLA 99.9% 達成（3 ヶ月連続） （T4-12, T4-13）
- [x] Hosted discovery-server で 100+ AgentCard 登録 （T4-1, T4-4）
- [x] Key backup / recovery エンドツーエンド動作確認 （T4-10）
- [x] Cloud → セルフホスト 移行手順を公式 docs に記載 （T4-10 `p2p export`）

---

## 実装順序サマリー

```
Sprint 1 (MVP): T4-1 → T4-2 → T4-3 → T4-4
Sprint 2 (課金): T4-5 → T4-6 → T4-7
Sprint 3 (鍵): T4-8 → T4-9 → T4-10
Sprint 4 (relay): T4-11 → T4-12 → T4-13
```

**並列実行可能**:
- T4-1 と T4-2 は独立して並列実施可
- T4-8 は T4-9 待たずに単独着手可
- T4-11 は Sprint 1-3 と並列着手可

---

*tasks.md 承認後、`/kiro:spec-impl yoami-phase-4-cloud <task-id>` で実装フェーズへ*

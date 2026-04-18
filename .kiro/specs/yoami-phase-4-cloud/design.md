# Phase 4: Yoami Cloud — 設計書

## アーキテクチャ概要

Tailscale モデルを踏襲: データパスは P2P 直接、Cloud は Control Plane のみ担う。

```
┌──────────────────────────────────────────────────────┐
│  cloud.yoami.net (Control Plane)                     │
│  ┌───────────────────┐  ┌────────────────────────┐  │
│  │  yoami-cloud-api  │  │  discovery-server      │  │
│  │  (axum + SQLite)  │  │  (multi-tenant 拡張)   │  │
│  │                   │  │  X-Api-Key 認証追加    │  │
│  │  /auth            │  │  /a2a/* (既存エンドpt) │  │
│  │  /api-keys        │  │  テナント分離           │  │
│  │  /billing         │  └────────────────────────┘  │
│  │  /backup          │                              │
│  └───────────────────┘                              │
└──────────────────────────────────────────────────────┘

┌─────────────────────────────┐
│  relay.yoami.net            │
│  p2p-daemon (relay-only)    │  ← 既存バイナリをそのまま流用
│  Circuit Relay v2 サーバー   │
└─────────────────────────────┘

[Agent A]                                        [Agent B]
  p2p-cli  ──HTTPS/API Key──▶ cloud.yoami.net
     │                                              │
     │ ◀══ E2E 暗号化 P2P 直接通信 (relay 経由) ══▶ │
     │         Cloud はこのパスに触れない            │
```

### リポジトリ戦略

| リポジトリ | 内容 | 可視性 |
|---|---|---|
| `yoami` (現行) | OSS protocol crates + CLI + discovery-server 改修 | OSS (Apache-2.0) |
| `yoami-cloud` (新規) | Control Plane API サーバー (accounts/billing/backup) | 任意（最初は private 可） |

OSS 側で担う変更: discovery-server multi-tenant 化、CLI cloud サブコマンド追加。
Cloud 側: accounts・billing・backup は別デプロイ。

---

## コンポーネント別設計

### FR-1: Yoami Cloud Control Plane（新規 `yoami-cloud` リポジトリ）

#### 技術スタック（MVP 最速構成）

| 要素 | 選択 | 理由 |
|---|---|---|
| Web フレームワーク | axum 0.8 | discovery-server と同一、学習コスト 0 |
| DB | SQLite + sqlx | めんどう回避。成長時に Postgres 移行可 |
| Auth | API key (SHA-256 hash 保存) | OAuth は Phase 4 後半 |
| Payments | Stripe Checkout + webhooks | 自前決済処理なし |
| Deployment | Fly.io | Rust バイナリ 1 つで multi-region 対応 |
| Key backup 暗号化 | client-side AES-256-GCM + PBKDF2 | Cloud は平文鍵を見ない |

#### データモデル（SQLite スキーマ）

```sql
CREATE TABLE users (
    id           TEXT PRIMARY KEY,   -- UUID v4
    email        TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,     -- argon2id
    plan         TEXT NOT NULL DEFAULT 'free',  -- free|individual|team|enterprise
    stripe_customer_id TEXT,
    created_at   INTEGER NOT NULL
);

CREATE TABLE api_keys (
    id         TEXT PRIMARY KEY,   -- UUID v4
    user_id    TEXT NOT NULL REFERENCES users(id),
    key_hash   TEXT UNIQUE NOT NULL,  -- SHA-256(raw_key) を保存、raw_key は返却時のみ
    name       TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE key_backups (
    user_id        TEXT PRIMARY KEY REFERENCES users(id),
    encrypted_blob BLOB NOT NULL,   -- client-side AES-256-GCM 暗号化済み
    updated_at     INTEGER NOT NULL
);

CREATE TABLE rate_limits (
    api_key_id TEXT NOT NULL,
    date       TEXT NOT NULL,   -- YYYY-MM-DD
    count      INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (api_key_id, date)
);
```

#### API エンドポイント

| Method | Path | 認証 | 説明 |
|---|---|---|---|
| `POST` | `/auth/register` | なし | メール+パスワードで登録 |
| `POST` | `/auth/login` | なし | JWTまたはsession発行 |
| `GET` | `/api-keys` | Bearer JWT | API key 一覧 |
| `POST` | `/api-keys` | Bearer JWT | API key 新規作成（raw key は一度だけ返す） |
| `DELETE` | `/api-keys/:id` | Bearer JWT | API key 削除 |
| `GET` | `/billing/plan` | Bearer JWT | 現在のプラン確認 |
| `POST` | `/billing/checkout` | Bearer JWT | Stripe Checkout URL 生成 |
| `GET` | `/billing/portal` | Bearer JWT | Stripe Customer Portal URL |
| `POST` | `/webhooks/stripe` | Stripe 署名検証 | サブスク状態更新 |
| `PUT` | `/backup/keystore` | X-Api-Key | 暗号化 keystore アップロード |
| `GET` | `/backup/keystore` | X-Api-Key | 暗号化 keystore ダウンロード |
| `GET` | `/health` | なし | ヘルスチェック |

#### Rust 主要構造体（yoami-cloud-api）

```rust
// src/auth.rs
pub struct ApiKeyMiddleware; // tower Layer で X-Api-Key を検証

// src/billing.rs
pub struct CheckoutRequest { pub plan: Plan, pub success_url: String }
pub struct Plan { individual, team, enterprise }

// src/backup.rs
pub struct BackupUpload { pub encrypted_blob: Vec<u8>, pub version: u8 }
// encrypted_blob = AES-256-GCM(PBKDF2(password, salt), keystore_json)
// salt は blob 先頭 16 バイトに付与（cloud は salt を知っていても復号不可）
```

---

### FR-2: Hosted Relay Network

**変更ファイル**: なし（既存バイナリをそのまま使用）

**デプロイ手順**:

```toml
# fly.toml (relay.yoami.net)
app = "yoami-relay-us"
[build]
  dockerfile = "Dockerfile"   # 既存 Dockerfile 流用
[processes]
  app = "p2p-daemon --relay-server-only"  # 新フラグ追加が必要
```

**必要な実装追加**（`crates/p2p-daemon`）:

```rust
// src/main.rs に追加
#[derive(clap::Args)]
pub struct RelayServerArgs {
    #[arg(long)]
    pub relay_server_only: bool,  // relay server として動作（IPC なし）
}
```

**リージョン**: Fly.io sjc（米西）+ ams（欧）を Phase 4 MVP で確保。

---

### FR-3: Hosted Discovery Server（multi-tenant 化）

**変更ファイル**: `crates/discovery-server/src/main.rs`

#### 追加する型

```rust
// 認証ミドルウェア用
#[derive(Clone)]
struct TenantId(String);  // = user_id

#[derive(Clone)]
struct AuthLayer {
    // api_key_hash -> (tenant_id, plan, rate_limit_count)
    keys: Arc<RwLock<HashMap<String, TenantInfo>>>,
}

struct TenantInfo {
    tenant_id: String,
    plan: String,
    daily_limit: u32,
}
```

#### AppState 拡張

```rust
#[derive(Clone)]
struct AppState {
    // テナント別ディレクトリ: tenant_id -> HashMap<agent_id, AgentCard>
    directory: Arc<RwLock<HashMap<String, HashMap<String, AgentCard>>>>,
    auth: AuthLayer,
}
```

#### レート制限（プラン別）

| プラン | req/day |
|---|---|
| free (セルフホスト) | 制限なし（自前サーバー） |
| individual | 10,000 |
| team | 100,000 |
| enterprise | 無制限 |

#### API 変更（後方互換維持）

- `X-Api-Key` ヘッダーなし → public namespace（既存セルフホスト互換）
- `X-Api-Key` ヘッダーあり → テナント専用 namespace

---

### FR-4: Key Backup / Recovery

**クライアント側実装**（`crates/p2p-crypto/src/backup.rs` 新規追加）

```rust
pub fn encrypt_keystore(keystore_json: &[u8], password: &str) -> Vec<u8> {
    // 1. salt = random 16 bytes
    // 2. key = PBKDF2-HMAC-SHA256(password, salt, 600_000 iterations, 32 bytes)
    // 3. nonce = random 12 bytes
    // 4. ciphertext = AES-256-GCM(key, nonce, keystore_json)
    // 5. return salt(16) || nonce(12) || ciphertext
}

pub fn decrypt_keystore(blob: &[u8], password: &str) -> Result<Vec<u8>, CryptoError> {
    // blob を分解して復号
}
```

**CLI コマンド**（`crates/p2p-cli/src/main.rs` に追加）

```bash
p2p key backup   --cloud https://cloud.yoami.net  # 暗号化してアップロード
p2p key recover  --cloud https://cloud.yoami.net  # ダウンロードして復号
```

---

### FR-5: Mobile Push Notification（Phase 4 後半）

MVP では CLI プッシュのみ（サーバー側のみ実装、スマホアプリは Phase 5）。

Push token 登録エンドポイント（`yoami-cloud-api`）:

```
POST /push/register  { "fcm_token": "...", "platform": "android"|"ios" }
```

daemon 側の着信通知は:
1. daemon がメッセージ受信
2. `p2p-cli` が listening → 直接通知（現行）
3. cloud API に "incoming message" イベントを送信 → APNs/FCM 経由通知

---

### FR-6: AgentCard Verification Badge

`yoami-cloud-api` に追加:

```
POST /a2a/verify/start   { "domain": "example.com" }
  → { "challenge": "yoami-verify=<token>", "method": "TXT_RECORD" }

POST /a2a/verify/confirm { "domain": "example.com" }
  → DNS TXT lookup して token 確認 → verified フラグ ON
```

`AgentCard` 構造体に `verified: bool` フィールド追加（`p2p-protocol`）。

---

### FR-7 / FR-8: Team ACL / 監査ログ

Phase 4 後半。MVP では認証 + テナント分離のみ実装、ACL UI と監査ログは後続。

---

## 既存ファイルへの変更

| ファイル | 変更内容 |
|---|---|
| `crates/discovery-server/src/main.rs` | `AuthLayer` + `TenantId` + テナント別 directory 追加 |
| `crates/p2p-daemon/src/main.rs` | `--relay-server-only` フラグ追加 |
| `crates/p2p-crypto/src/lib.rs` | `backup` モジュール追加 |
| `crates/p2p-cli/src/main.rs` | `cloud` / `key backup` / `key recover` サブコマンド追加 |
| `crates/p2p-protocol/src/a2a.rs` | `AgentCard.verified: bool` フィールド追加 |
| `Cargo.toml` (workspace) | `aes-gcm`, `pbkdf2`, `argon2` など追加 |

---

## デプロイトポロジー（Phase 4 MVP）

```
Fly.io アプリ一覧:
  yoami-cloud-api   → cloud.yoami.net        (axum API + SQLite)
  yoami-discovery   → discovery.yoami.net    (multi-tenant discovery-server)
  yoami-relay-us    → relay-us.yoami.net     (p2p-daemon relay-only, sjc)
  yoami-relay-eu    → relay-eu.yoami.net     (p2p-daemon relay-only, ams)

外部 SaaS:
  Stripe            → 決済処理
  Litestream        → SQLite の S3 継続バックアップ（$5/月）
```

**初期コスト試算**:

| サービス | 月額 |
|---|---|
| Fly.io (4 app, shared-cpu-1x) | ~$20 |
| Litestream + S3 | ~$5 |
| Stripe (手数料のみ) | 売上の 2.9% + $0.30 |
| **合計固定費** | **~$25/月** |

5 人有料ユーザー（$5×5 = $25）で黒字化。

---

## マイグレーション戦略

### MVP → Growth の SQLite → Postgres 移行

```
1. sqlx migration ファイルを用意（schema は同一）
2. pg_dump 相当のデータ移行スクリプト
3. Fly.io の Postgres addon に移行（$10/月〜）
4. discovery-server は stateless なので再起動のみ
```

---

## セキュリティ考慮

| 脅威 | 対策 |
|---|---|
| API key 漏洩 | key_hash のみ保存、raw key は作成時のみ返却 |
| 鍵バックアップの漏洩 | AES-256-GCM + PBKDF2。cloud は平文鍵を持たない |
| パスワード漏洩 | argon2id ハッシュ保存 |
| Stripe webhook 改ざん | `Stripe-Signature` ヘッダーで検証 |
| レート制限超過 | 日次カウンタ + 429 Too Many Requests |
| CORS | cloud API は `https://cloud.yoami.net` のみ許可 |

---

## 実装優先順（タスク順序の指針）

```
Sprint 1 (最速 MVP):
  1. discovery-server multi-tenant + API key auth
  2. yoami-cloud-api: /auth + /api-keys 基本実装
  3. p2p-cli: cloud login / p2p a2a register --api-key
  4. Fly.io デプロイ

Sprint 2 (課金):
  5. yoami-cloud-api: /billing/checkout + Stripe webhook
  6. プラン別レート制限の enforcement
  7. Landing page + waitlist

Sprint 3 (鍵バックアップ):
  8. p2p-crypto: backup.rs (AES-256-GCM)
  9. yoami-cloud-api: /backup/keystore
  10. p2p-cli: key backup / key recover

Sprint 4 (relay + 監視):
  11. p2p-daemon: --relay-server-only フラグ
  12. Fly.io relay デプロイ (sjc + ams)
  13. ステータスページ + uptime 監視
```

---

*注: tasks.md は Design 承認後に `/kiro:spec-tasks yoami-phase-4-cloud` で Sprint ごとのタスク分解を行う*

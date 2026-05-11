# デプロイ残タスク

最終更新: 2026-04-19

## 稼働済み

| サービス | URL | 状態 |
|---|---|---|
| Landing page | https://yoami-landing.pages.dev | ✅ 稼働中 |
| Cloud API Worker | https://yoami-cloud-api.ron-kovic-0704.workers.dev | ✅ 稼働中 |
| Discovery Worker | https://yoami-discovery.ron-kovic-0704.workers.dev | ✅ 稼働中 |
| D1 Database | yoami-db (Cloudflare, APAC) | ✅ スキーマ適用済み |
| Relay | 未デプロイ | ❌ |

## 残タスク

### 🔴 優先度: 高

#### 1. ドメイン取得 `yoami.net`
- Cloudflare Registrar 推奨（Workers/Pages と同一管理）
- 費用: ~$10/年
- URL: https://dash.cloudflare.com → Domains → Register

#### 2. カスタムドメイン設定
ドメイン取得後に以下を設定:

| ドメイン | 向き先 |
|---|---|
| `yoami.net` | Cloudflare Pages (yoami-landing) |
| `cloud.yoami.net` | Workers: yoami-cloud-api |
| `discovery.yoami.net` | Workers: yoami-discovery |
| `relay.yoami.net` | Oracle Cloud VM (TCP 4545 / HTTPS health) |
| `status.yoami.net` | Cloudflare Pages /status.html へリダイレクト |

設定手順:
```
Cloudflare Dashboard → Workers & Pages → yoami-cloud-api → Settings → Domains
→ "Add Custom Domain" → cloud.yoami.net
```

### 🟡 優先度: 中

#### 3. Oracle Cloud アカウント作成 → Relay デプロイ
- URL: https://cloud.oracle.com → Always Free
- クレカ必要（身元確認のみ、課金なし）
- ARM A1 Flex VM (4 OCPU / 24GB RAM、永久無料) を作成
- SSH 後に実行:
  ```bash
  bash <(curl -fsSL https://raw.githubusercontent.com/mutton-dev/yoami/main/deploy/oracle-cloud/setup.sh)
  ```
- Oracle Cloud VCN Security List で TCP 4545 を開放

#### 4. Landing page waitlist フォーム URL
- `landing/index.html` の form action が `https://cloud.yoami.net/waitlist` を向いている
- ドメイン設定後に自動で機能する（変更不要）

### 🟢 優先度: 低

#### 5. Stripe 設定（課金機能）
Stripe アカウント作成後:
```bash
cd yoami-cloud/worker

# Price ID を Stripe Dashboard で作成後:
wrangler secret put STRIPE_SECRET_KEY      # sk_live_...
wrangler secret put STRIPE_WEBHOOK_SECRET  # whsec_...
wrangler vars set STRIPE_PRICE_INDIVIDUAL  # price_...
wrangler vars set STRIPE_PRICE_TEAM        # price_...

# Webhook エンドポイント登録:
# https://cloud.yoami.net/webhooks/stripe
```

#### 6. Status page 動作確認
- `yoami-landing.pages.dev/status.html` が以下 4 エンドポイントを監視
  - `cloud.yoami.net/health`
  - `discovery.yoami.net/health`
  - `relay.yoami.net/health`
  - `relay-eu.yoami.net/health` (将来)
- ドメイン設定後に自動で動く

## インフラ構成（完成形）

```
yoami.net          → Cloudflare Pages (landing, static)
cloud.yoami.net    → Cloudflare Workers + D1 (cloud-api)
discovery.yoami.net→ Cloudflare Workers + D1 (discovery)
relay.yoami.net    → Oracle Cloud ARM VM (libp2p TCP 4545)
status.yoami.net   → Cloudflare Pages /status.html

月額コスト: $0（全て無料枠）
```

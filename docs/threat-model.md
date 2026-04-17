# Yoami 脅威モデル（Phase 1 スコープ）

## 保護対象

- エージェント間のメッセージ内容（暗号化）
- エージェントの身元（署名認証）
- エージェントの接続先（allowlist による拒否）

## 脅威と対策

| 脅威 | 対策 | 実装 |
|---|---|---|
| MITM（中間者）| fingerprint 確認（TOFU）| `p2p peer add --accept-fingerprint` |
| Replay 攻撃 | message_id 24h dedup + ±5min 鮮度チェック | `DaemonState::record_if_new` |
| 不正接続 | allowlist（deny by default）| `InMemoryAllowlistStore::is_allowed` |
| Prompt injection | XML タグで untrusted コンテンツ明示 | Claude Code Skill（Phase 1b） |

## Phase 1 スコープ外（対策なし）

- **エンドポイント侵害**: OS レベルのマルウェア
- **DOS 攻撃**: 帯域・CPU 枯渇
- **トラフィック解析**: 通信パターンのメタデータ
- **鍵ローテーション**: Phase 3 で対応予定

## 前提条件

- LAN は基本的に信頼された環境（家庭・オフィス内）
- OS キーチェーンの秘密鍵は保護されている
- ユーザーが fingerprint を適切に確認する

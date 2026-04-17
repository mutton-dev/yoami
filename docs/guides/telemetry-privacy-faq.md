# テレメトリ プライバシー FAQ

## テレメトリとは？

Yoami は任意でイベントデータを送信する機能を持ちます。これによりプロジェクト改善に役立てます。

## デフォルト設定は？

**デフォルトは無効**です。明示的にオプトインしない限り、ネットワーク通信は一切発生しません。

```toml
# ~/.yoami/config.toml デフォルト
[telemetry]
enabled = false
```

## 何が送信されますか？

送信される情報（オプトイン時）:

| フィールド | 内容 |
|---|---|
| `event_type` | イベント種別（`message_sent`, `peer_connected` 等） |
| `session_id` | セッション ID（ランダム UUID） |
| `version` | Yoami バージョン |
| `timestamp` | イベント発生時刻（Unix epoch） |

## 何が送信されませんか？

以下は**絶対に送信されません**:

- `peer_id` — ピアの識別子
- IP アドレス
- メッセージ内容 (`payload`)
- 接続先・送信先情報
- ユーザー名・ホスト名
- ファイルパス

## 有効化方法

```bash
# config.toml で設定
echo '[telemetry]
enabled = true
endpoint = "https://telemetry.yoami.dev/v1/events"' >> ~/.yoami/config.toml

# または環境変数
export YOAMI_TELEMETRY_ENABLED=1
```

## 無効化方法

```bash
# デフォルトで無効。念のため確認:
p2p status | grep telemetry
# "telemetry": "disabled"
```

## コード確認

テレメトリ実装は `crates/p2p-daemon/src/telemetry.rs` で確認できます。`enabled = false` の場合、`reqwest::Client` が生成されない（ゼロネットワーク接続）ことをコードレベルで保証しています。

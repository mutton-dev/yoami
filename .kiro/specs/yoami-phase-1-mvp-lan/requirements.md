# Phase 1: MVP LAN 内 P2P 通信 — 要件定義

## 概要

Phase 1 は Yoami の MVP（Minimum Viable Product）として、LAN 内の 2 エージェント間でテキストメッセージを E2E 暗号化送受信できる基盤を確立する。Noise XX + Ed25519 による暗号化・認証、署名検証・鮮度チェック・重複排除・allowlist の 4 層セキュリティ、および SQLite ベースの outbox 永続化を実装する。CLI コマンド群（`p2p`）と常駐 daemon の実装完了が Phase 1 の完了基準となる。

## ユーザーストーリーと要件

### US-1: ピアツーピアメッセージ送受信

**WHEN** ユーザーが `p2p send <name|peer-id> <message>` を実行し、相手ピアが同一 LAN に存在する  
**THEN** システムは TCP 接続を確立し Noise XX ハンドシェイクで E2E 暗号化チャネルを開設し、メッセージを at-least-once で配送しなければならない

#### 受入条件
- [ ] 1.1 `p2p send alice "hello"` を実行したとき、LAN 内ピアへメッセージが配送されなければならない（SHALL）
- [ ] 1.2 `p2p recv --follow` を実行したとき、受信メッセージがリアルタイムに表示されなければならない（SHALL）
- [ ] 1.3 `p2p recv --from <peer>` を実行したとき、指定ピアからのメッセージのみ表示されなければならない（SHALL）
- [ ] 1.4 `p2p recv --since <ts>` を実行したとき、指定タイムスタンプ以降のメッセージが表示されなければならない（SHALL）
- [ ] 1.5 メッセージに Ed25519 署名が付与されなければならず、受信側が署名検証を実施しなければならない（SHALL）
- [ ] 1.6 `created_at` が現在時刻 ±5 分を超えたメッセージは拒否されなければならない（SHALL）
- [ ] 1.7 同一 `message_id` のメッセージが 24 時間以内に 2 回受信されたとき、2 回目は拒否されなければならない（SHALL）
- [ ] 1.8 allowlist に存在しないピアからの接続は Layer 1 ConnectionDenier でリジェクトされなければならない（SHALL）
- [ ] 1.9 メッセージ受信側は `{type: "ack", message_id}` を専用ストリームで返信しなければならない（SHALL）
- [ ] 1.10 単発メッセージサイズが 1 MiB を超える場合、拒否されなければならない（SHALL）

---

### US-2: 初回接続時の中間者攻撃防止

**WHEN** ユーザーが `p2p peer add <name> <peer-id> --addr <multiaddr> --accept-fingerprint <fp>` を実行する  
**THEN** システムは指定 fingerprint と実際の peer 公開鍵を照合し、一致しない場合は接続を拒否しなければならない

#### 受入条件
- [ ] 2.1 `--accept-fingerprint` オプションが必須であり、省略時は接続を拒否しなければならない（SHALL）
- [ ] 2.2 `p2p id --words` を実行したとき、4 語の fingerprint 表現が出力されなければならない（SHALL）
- [ ] 2.3 `p2p id --qr` を実行したとき、QR コードが端末に表示されなければならない（SHALL）
- [ ] 2.4 fingerprint が peer の実公開鍵と一致しない場合、接続は確立されてはならない（SHALL NOT）
- [ ] 2.5 `p2p peer list` を実行したとき、登録済みピア一覧が表示されなければならない（SHALL）
- [ ] 2.6 `p2p peer block <peer-id>` を実行したとき、対象ピアからの接続が即座に拒否されなければならない（SHALL）

---

### US-3: Prompt Injection 防止

**WHEN** エージェントが Claude Code Skill 経由で別ピアからメッセージを受信する  
**THEN** システムは受信メッセージを XML タグで囲み untrusted コンテンツとして提示し、safety preface を付加しなければならない

#### 受入条件
- [ ] 3.1 Claude Code Skill が受信メッセージを XML タグで囲んで untrusted コンテンツとして提示しなければならない（SHALL）
- [ ] 3.2 safety preface テキストがメッセージ前に付加されなければならない（SHALL）
- [ ] 3.3 `p2p recv` の出力に送信元 peer_id が含まれなければならない（SHALL）
- [ ] 3.4 未知の `type` フィールドを持つメッセージは ack せず drop し、tracing ログに記録されなければならない（SHALL）
- [ ] 3.5 `revocation_cert` 等の予約 `type` を持つメッセージを受信したとき、ack せず drop し tracing ログが出力されなければならない（SHALL）

---

### US-4: オフラインピアへの配送保証

**WHEN** ユーザーが `p2p send <name> <message>` を実行し、相手ピアがオフラインである  
**THEN** システムはメッセージを outbox に保持し、相手ピアが復帰したとき指数バックオフで再送しなければならない

#### 受入条件
- [ ] 4.1 送信先ピアがオフラインのとき、メッセージは SQLite outbox に永続化されなければならない（SHALL）
- [ ] 4.2 outbox のメッセージは最大 24 時間保持されなければならない（SHALL）
- [ ] 4.3 再送は指数バックオフで実施されなければならない（SHALL）
- [ ] 4.4 ack 受信後、メッセージは outbox から削除されなければならない（SHALL）
- [ ] 4.5 `p2p inbox list` を実行したとき、受信済みメッセージ一覧が表示されなければならない（SHALL）
- [ ] 4.6 `p2p inbox read <id>` を実行したとき、指定メッセージが既読になり内容が表示されなければならない（SHALL）
- [ ] 4.7 `p2p inbox ack <id>` を実行したとき、指定メッセージが確認済みになれなければならない（SHALL）
- [ ] 4.8 `p2p inbox clear` を実行したとき、既読メッセージが削除されなければならない（SHALL）

---

### US-5: Daemon 初期セットアップと鍵管理

**WHEN** ユーザーが `p2p init` および `p2p daemon start` を実行する  
**THEN** システムは Ed25519 鍵ペアを生成し OS キーチェーンに保存し、daemon を起動して IPC エンドポイントを公開しなければならない

#### 受入条件
- [ ] 5.1 `p2p init` を実行したとき、Ed25519 鍵ペアが生成され macOS Keychain または Linux secret-service に保存されなければならない（SHALL）
- [ ] 5.2 `p2p init --insecure-plaintext` を実行したとき、鍵がプレーンテキストで保存されなければならない（SHALL）
- [ ] 5.3 `p2p init` を再実行したとき、既存鍵を上書きしてはならない（SHALL NOT）
- [ ] 5.4 `p2p daemon start` を実行したとき、daemon が起動し Unix socket IPC エンドポイントが公開されなければならない（SHALL）
- [ ] 5.5 `p2p daemon stop` を実行したとき、daemon が正常終了しなければならない（SHALL）
- [ ] 5.6 `p2p daemon install-service` を実行したとき、OS 起動時に daemon が自動起動されなければならない（SHALL）
- [ ] 5.7 `p2p daemon status` を実行したとき、daemon の起動状態が表示されなければならない（SHALL）
- [ ] 5.8 `p2p id` を実行したとき、自ノードの peer-id と multiaddr が表示されなければならない（SHALL）
- [ ] 5.9 `p2p status` を実行したとき、接続ピア数・inbox 件数・daemon 状態が表示されなければならない（SHALL）
- [ ] 5.10 `p2p export --out backup.tar.age` を実行したとき、鍵・設定・inbox が暗号化アーカイブにエクスポートされなければならない（SHALL）

---

## 非機能要件

### NFR-1: 性能

- メッセージ配送レイテンシ: LAN 内サブ秒（at-least-once 配信）
- per-peer レート制限: 10 msg/sec
- グローバルレート制限: 100 msg/sec
- 単発メッセージ上限: 1 MiB

### NFR-2: セキュリティ

- 全メッセージに Noise XX + Ed25519 暗号化・認証を適用
- 検証順序: 署名 → 鮮度（±5 分）→ dedup（24h）→ allowlist
- 未認証接続 per-IP 上限: 10
- ハンドシェイクタイムアウト: 5 秒
- per-peer メモリ上限: 8 MiB
- wire format: canonical JSON（JCS RFC 8785）v1.0 凍結
- IPC: line-delimited JSON-RPC on `tokio::net::UnixListener`

### NFR-3: ストレージ・可用性

- ストレージ: SQLite（`PRAGMA secure_delete=ON`、定期 VACUUM）
- メッセージ TTL: 7 日
- ストレージ容量上限: 500 MiB
- daemon 常駐: launchd（macOS）/ systemd（Linux）

### NFR-4: ログプライバシー

- peer_id は既定で session-salted hash の先頭 8 文字のみ表示
- フル peer_id は `RUST_LOG=debug` 限定
- payload は `P2P_LOG_PAYLOAD=1` 明示時のみ出力
- multiaddr の IP は既定で伏せる
- ログローテ: 7 日（`~/.local/share/yoami/log/daemon.log`）

---

## 完了基準（Phase 1 Exit Criteria）

以下の E2E シナリオが全て成功すること（PRD §13 より）:

- [ ] PC-A で `p2p init` → `p2p daemon start` → `p2p id --words` が動作する
- [ ] PC-B で `p2p peer add alice <Peer-A> --addr <multiaddr> --accept-fingerprint "foo bar baz qux"` が成功する
- [ ] `p2p send alice "hello from B"` → PC-A の `p2p recv --follow` で受信できる
- [ ] 署名を改ざんしたメッセージを注入したとき、拒否される
- [ ] `created_at` が 5 分超のメッセージを注入したとき、拒否される
- [ ] 同一 `message_id` を 2 回送信したとき、2 回目が拒否される
- [ ] 未 `add` の Peer-C から接続したとき、Layer 1 ConnectionDenier でリジェクトされる
- [ ] 予約 `type` フィールド（例: `revocation_cert`）を持つメッセージを受信したとき、ack せず drop し tracing ログが出力される

### テスト品質基準（PRD §13 より）

| 種別 | 対象 | ツール |
|-|-|-|
| 単体テスト | 暗号・署名・シリアライズ・境界値 | `cargo test` |
| プロパティテスト | ラウンドトリップ + canonical JSON 一意性 | `proptest` |
| 統合テスト | `MemoryTransport` で 2 Peer | `tokio::test` |
| E2E テスト | 2 バイナリ起動 + tempdir + tempport | `tokio::test` |
| ファズテスト | IPC JSON-RPC パーサ、wire format デシリアライザ | `cargo-fuzz` |
| セキュリティ | 依存脆弱性、サプライチェーン | `cargo-audit`, `cargo-deny`, `cargo-vet` |

### CI 要件（PRD §13 より）

- GitHub Actions（macOS + Ubuntu）での全テスト通過
- sigstore cosign 署名 + SLSA provenance + CycloneDX SBOM

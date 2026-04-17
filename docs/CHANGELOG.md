# Changelog

## v0.1b — 2026-04-18 (Phase 1b: LAN Comfort + Claude Code Skill)

### 新機能

**mDNS 自動検出**
- LAN 内のピアを `_yoami._tcp.local.` サービスで自動発見
- 発見されたピアは `Pending` 状態でキューに入る（deny-by-default）

**二層 allowlist**
- `AllowlistStatus::Pending` — mDNS 自動発見ピア
- `AllowlistStatus::Approved` — ユーザーが明示承認したピア
- `AllowlistStatus::Blocked` — 拒否ピア（Pending への降格不可）
- CLI: `p2p peer pending`, `p2p peer approve <peer-id>`

**Claude Code Skill 統合**
- Skill マニフェスト (`crates/yoami-adapters/src/skill.rs`)
- allowed-tools: `Bash(p2p send:*)`, `Bash(p2p recv:*)`, `Bash(p2p status)` 等のみ
- `wrap_untrusted_message()` — 受信メッセージを安全な XML エンベロープに包む
- `</untrusted-content>` タグのエスケープで nested injection を防止

**Prompt Injection 防御**
- 6 種類の攻撃パターンに対するテスト (`test_injection_attacks_contained_in_xml_envelope`)
- 安全プリフェース (`[YOAMI]`) が常にコンテンツより前に出力

**SQLite 永続化**
- `crates/p2p-storage`: `SqliteAllowlistStore` + `SqliteInbox`
- tokio-rusqlite 0.5 + rusqlite 0.31 (bundled SQLite)
- データディレクトリ: `~/.local/share/yoami/` (Linux), `~/Library/Application Support/yoami/` (macOS)

**opt-in テレメトリ**
- `TelemetryConfig { enabled: false }` がデフォルト（ゼロネットワーク呼び出し）
- `TelemetryEvent` は PII フィールドなし（peer_id / IP / payload 除外）
- `TelemetrySender::try_send()` は disabled 時に `None` を返す

**Linux (Ubuntu) サポート**
- systemd ユーザーサービス: `p2p daemon install-service` で `~/.config/systemd/user/p2p-daemon.service` 生成
- GitHub Actions CI に ubuntu-latest ジョブ追加

**macOS launchd 更新**
- `YOAMI_TELEMETRY_ENABLED=0` 環境変数を plist に追加

### テスト

- Phase 1b 統合テスト: 11 件 (`tests/phase_1b_integration.rs`)
- p2p-storage: 13 件（二層 allowlist 4 件含む）
- yoami-adapters: 9 件（injection 6 パターン含む）
- 全体: **87 テスト pass** (0 failed)

---

## v0.1 — 2026-04-18 (Phase 1: MVP LAN P2P 通信)

### 新機能

- Ed25519 鍵ペア生成 (`crates/p2p-crypto`)
- Canonical JSON (JCS RFC 8785) 署名・検証
- 4 ワードフィンガープリント（TOFU 確認用）
- P2P メッセージフォーマット (`crates/p2p-protocol`)
  - 署名 / 鮮度チェック (±5 分) / サイズ制限 (1 MiB) / dedup (24h)
- libp2p SwarmBuilder (TCP + Noise XX + yamux) (`crates/p2p-daemon`)
- Tokio actor パターン: `mpsc::Sender<NodeCommand>`
- Unix domain socket JSON-RPC IPC
- CLI (`p2p`) — init / id / daemon / peer / send / recv / status / export
- macOS launchd サービス (`com.yoami.daemon`)
- Cargo workspace 6 crate 構成

### テスト

- Phase 1 統合テスト: 12 件 (`tests/integration_test.rs`)
- 全体: 76 テスト pass (0 failed)

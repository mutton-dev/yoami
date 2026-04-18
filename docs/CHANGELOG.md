# Changelog

## v0.3.0 — 2026-04-18 (Phase 3: WAN + A2A + 鍵ローテーション)

### 新機能

**Circuit Relay v2 + DCUtR (WAN)**
- libp2p `relay` + `dcutr` feature を p2p-daemon に追加
- `YoamiBehaviour` に `relay_client` + `dcutr` フィールド追加
- `relay::client::Event::ReservationReqAccepted` / `dcutr::Event` のログ処理
- `NodeCommand::RelayConnect { relay_addr }` — relay サーバーへの接続コマンド

**A2A Agent Card + Discovery Server**
- `crates/p2p-protocol/src/a2a.rs` — `AgentCard` 構造体 (agent_id, name, peer_id, version, capabilities, endpoint)
- `crates/discovery-server` — axum 0.8 HTTP API (全面刷新)
  - `POST /a2a/register`, `GET /a2a/directory`, `GET /a2a/lookup?name=`, `DELETE /a2a/unregister?agent_id=`
  - `GET /health`

**鍵ローテーション + 失効リスト**
- `crates/p2p-crypto/src/rotation.rs` — `RevocationList` + `rotate_keypair()` + `pubkey_to_hex()`
- 失効リスト JSON シリアライズ対応 (`~/.local/share/yoami/revoked.json`)
- CLI コマンド: `p2p key rotate` / `p2p key revoke <hex>` / `p2p key list-revoked`

### テスト

- Phase 3 統合テスト: 10 件 (`tests/phase_3_integration.rs`)
- 全体: **141 テスト pass**（0 failed）

---

## v0.2.0 — 2026-04-18 (Phase 2b: MCP server + Aider adapter)

### 新機能

**MCP server**
- `p2p daemon mcp` コマンドで MCP server 起動
- 6 ツール公開: p2p_send / p2p_recv / p2p_status / p2p_peer_list / p2p_channel_send / p2p_file_offer
- Claude Code / Cline から直接 daemon 操作可能

**Aider CLI adapter**
- `crates/yoami-adapters/src/aider.rs` — AIDER_SKILL_MANIFEST + wrap_for_aider
- `[YOAMI/AIDER]` プリフェース + injection 防御

**gossipsub チャンネル** (Phase 2a から繰り越し)
- `p2p channel join|leave|send|list <name>`
- トピック形式: `yoami/channel/<name>`

**ファイル転送** (Phase 2a から繰り越し)
- `p2p file offer|accept|list`
- 256 KiB チャンク + SHA-256 検証

**Tier 2 adapters** (Phase 2a から繰り越し)
- Gemini CLI adapter + Codex CLI adapter

### テスト

- Phase 2a 統合テスト: 15 件 (`tests/phase_2a_integration.rs`)
- 全体: 120 テスト pass（目標）

---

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

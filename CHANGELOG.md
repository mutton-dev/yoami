# Changelog

All notable changes to this project will be documented in this file.

## [0.3.0] - 2026-04-18

### Added

- **Circuit Relay v2 + DCUtR (WAN)**: libp2p `relay` + `dcutr` features で LAN 外のピアとの接続を実現
- **A2A エージェントディレクトリ**: `AgentCard` 構造体 + axum HTTP API (`POST /a2a/register`, `GET /a2a/directory`, `GET /a2a/lookup`, `DELETE /a2a/unregister`)
- `p2p a2a register|list|lookup|unregister` CLI サブコマンド
- **鍵ローテーション + 失効リスト**: `rotate_keypair()` + `RevocationList` (`~/.local/share/yoami/revoked.json`)
- `p2p key rotate|revoke|list-revoked` CLI サブコマンド
- `p2p relay add|list` — Circuit Relay サーバー設定
- Phase 3 統合テスト 10 件 (`tests/phase_3_integration.rs`)

### Changed

- libp2p 0.56 へアップデート（relay_client + dcutr Behaviour 追加）
- discovery-server を axum 0.8 で全面再実装
- 全体: **141 テスト pass**（0 failed）

---

## [0.2.0] - 2026-04-18

### Added

- **MCP サーバー**: `p2p daemon mcp` で 6 ツール公開 (p2p_send / p2p_recv / p2p_status / p2p_peer_list / p2p_channel_send / p2p_file_offer)
- Claude Code / Cline から daemon を直接操作可能
- **Aider CLI adapter**: `AIDER_SKILL_MANIFEST` + `wrap_for_aider()` + injection 防御
- **gossipsub チャンネル**: `p2p channel join|leave|send|list <name>` (トピック: `yoami/channel/<name>`)
- **ファイル転送**: `p2p file offer|accept|list` — 256 KiB チャンク + SHA-256 検証
- **Tier 2 adapters**: Gemini CLI adapter + Codex CLI adapter
- Phase 2a 統合テスト 15 件 (`tests/phase_2a_integration.rs`)

---

## [0.1b] - 2026-04-18

### Added

- **mDNS 自動発見**: `_yoami._tcp.local.` でピアを自動検出（deny-by-default）
- **二層 allowlist**: `Pending` / `Approved` / `Blocked` ステータス
- `p2p peer pending|approve` CLI サブコマンド
- **Claude Code Skill 統合**: Skill マニフェスト + `wrap_untrusted_message()` + injection 防御 (6 パターン)
- **SQLite 永続化**: `SqliteAllowlistStore` + `SqliteInbox` (`~/.local/share/yoami/`)
- **opt-in テレメトリ**: デフォルト無効、PII なし
- Linux (Ubuntu) systemd ユーザーサービスサポート
- Phase 1b 統合テスト 11 件 (`tests/phase_1b_integration.rs`)
- 全体: 87 テスト pass

---

## [0.1.0] - 2026-04-18

### Added

- Initial Phase 1 MVP release
- `p2p-crypto`: Ed25519 keypair generation, Noise XX wrapper, canonical JSON signing
- `p2p-protocol`: Message struct with signature/freshness/size validation
- `p2p-storage`: PeerInfo and in-memory allowlist store
- `p2p-daemon`: libp2p SwarmBuilder core, daemon actor loop, Unix IPC (JSON-RPC 2.0)
- `p2p-cli`: `p2p` CLI with init/id/daemon/peer/send/recv/status commands
- macOS launchd service integration (`p2p daemon install-service`)
- Integration tests covering replay attack, allowlist, signature, freshness

### Security

- Noise XX end-to-end encryption on all connections
- Ed25519 signatures on all messages (canonical JSON / JCS RFC 8785)
- Allowlist deny-by-default; connections rejected without explicit approval
- Message deduplication (24h window) and freshness check (±5 min)

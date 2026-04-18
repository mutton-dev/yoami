# Phase 2a: グループメッセージ + ファイル転送 — タスク分解

## T2a-1: gossipsub チャンネルモジュール

**Deliverables**:
- [x] `crates/p2p-daemon/Cargo.toml` — libp2p `gossipsub` feature 追加
- [x] `crates/p2p-daemon/src/gossipsub.rs` — ChannelManager (join/leave/list/topic)
- [x] `crates/p2p-daemon/src/behaviour.rs` — `gossipsub::Behaviour` フィールド追加
- [x] `crates/p2p-daemon/src/command.rs` — ChannelJoin/Leave/Send/List
- [x] `crates/p2p-daemon/src/ipc.rs` — channel.join/leave/send/list ハンドラ
- [x] `crates/p2p-cli/src/main.rs` — `p2p channel` サブコマンド
- [x] Unit tests (ChannelManager)

**Dependencies**: Phase 1b 完了

---

## T2a-2: ファイル転送モジュール

**Deliverables**:
- [x] `crates/p2p-protocol/src/file.rs` — FileOffer / FileChunk / FileAccept 型
- [x] `crates/p2p-daemon/src/file_transfer.rs` — FileOfferStore (prepare/receive/finalize)
- [x] `crates/p2p-daemon/Cargo.toml` — sha2 / base64 追加
- [x] `crates/p2p-daemon/src/ipc.rs` — file.offer/accept/list ハンドラ（スタブ）
- [x] `crates/p2p-cli/src/main.rs` — `p2p file` サブコマンド
- [x] Unit tests (FileOfferStore)

**Dependencies**: T2a-1（行動パターン参照のみ）

---

## T2a-3: Tier 2 Adapter (Gemini CLI + Codex CLI)

**Deliverables**:
- [x] `crates/yoami-adapters/src/gemini.rs` — GEMINI_SKILL_MANIFEST + wrap_for_gemini
- [x] `crates/yoami-adapters/src/codex.rs` — CODEX_SKILL_MANIFEST + wrap_for_codex
- [x] `crates/yoami-adapters/src/lib.rs` — 公開モジュール更新
- [x] Unit tests × 6 (各 adapter 3 テスト)

**Dependencies**: Phase 1b 完了（skill.rs パターン参照）

---

## T2a-4: Phase 2a 統合テスト + spec docs

**Deliverables**:
- [ ] `tests/phase_2a_integration.rs` — gossipsub channel + file transfer 統合テスト
- [ ] `docs/CHANGELOG.md` — v0.2.0 エントリ追加
- [ ] Phase 2a spec docs 更新

**Dependencies**: T2a-1, T2a-2, T2a-3

---

## 完了基準

- [ ] 全タスク完了
- [ ] `cargo test --workspace` 全 pass
- [ ] `cargo clippy --workspace -- -D warnings` エラーなし
- [ ] gossipsub topic 形式: `yoami/channel/<name>` 確認
- [ ] FileOffer SHA-256 検証動作確認

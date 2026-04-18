# Phase 3: WAN + A2A + 標準化準備 — タスク分解

## T3-1: Circuit Relay v2 + WAN サポート

**Deliverables**:
- [x] `crates/p2p-daemon/Cargo.toml` — libp2p `relay` + `dcutr` features 追加
- [x] `crates/p2p-daemon/src/behaviour.rs` — relay_client + dcutr::Behaviour 追加
- [x] `crates/p2p-daemon/src/lib.rs` — SwarmBuilder に relay_client + dcutr 追加
- [x] `crates/discovery-server/src/main.rs` — relay server 機能追加
- [x] `crates/p2p-daemon/src/command.rs` — ConnectViaRelay コマンド追加
- [x] Unit tests (relay config)

**Dependencies**: T2b-2 (Phase 2b 完了)

---

## T3-2: A2A Agent Card + discovery-server directory

**Deliverables**:
- [x] `crates/p2p-protocol/src/a2a.rs` — AgentCard struct
- [x] `crates/discovery-server/src/main.rs` — HTTP エンドポイント (axum)
  - `POST /a2a/register`
  - `GET /a2a/directory`
  - `GET /a2a/lookup?name=<n>`
  - `DELETE /a2a/unregister`
- [x] `crates/p2p-daemon/src/command.rs` — A2aRegister/Lookup/Unregister
- [x] `crates/p2p-cli/src/main.rs` — `p2p a2a` サブコマンド
- [x] Unit tests (AgentCard serialization + directory lookup)

**Dependencies**: T3-1

---

## T3-3: 鍵ローテーション + 最終ドキュメント

**Deliverables**:
- [x] `crates/p2p-cli/src/main.rs` — `p2p key rotate|revoke` コマンド
- [x] `crates/p2p-daemon/src/command.rs` — KeyRotate / KeyRevoke
- [x] `crates/p2p-storage/src/revocation.rs` — 失効リスト管理
- [x] `docs/PROTOCOL.md` — ワイヤーフォーマット完全仕様 (CC BY 4.0)
- [x] `docs/CHANGELOG.md` — v0.3.0 エントリ
- [x] Phase 3 統合テスト

**Dependencies**: T3-1, T3-2

---

## 完了基準

- [x] SwarmBuilder に relay + dcutr 追加完了
- [x] discovery-server に A2A directory エンドポイント稼働
- [x] `p2p key rotate` でキーペア更新
- [x] `p2p a2a register` で AgentCard 登録
- [x] `cargo test --workspace` 全 pass
- [x] `docs/PROTOCOL.md` 完成

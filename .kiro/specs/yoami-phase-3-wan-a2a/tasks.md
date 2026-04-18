# Phase 3: WAN + A2A + 標準化準備 — タスク分解

## T3-1: Circuit Relay v2 + WAN サポート

**Deliverables**:
- [ ] `crates/p2p-daemon/Cargo.toml` — libp2p `relay` + `dcutr` features 追加
- [ ] `crates/p2p-daemon/src/behaviour.rs` — relay_client + dcutr::Behaviour 追加
- [ ] `crates/p2p-daemon/src/lib.rs` — SwarmBuilder に relay_client + dcutr 追加
- [ ] `crates/discovery-server/src/main.rs` — relay server 機能追加
- [ ] `crates/p2p-daemon/src/command.rs` — ConnectViaRelay コマンド追加
- [ ] Unit tests (relay config)

**Dependencies**: T2b-2 (Phase 2b 完了)

---

## T3-2: A2A Agent Card + discovery-server directory

**Deliverables**:
- [ ] `crates/p2p-protocol/src/a2a.rs` — AgentCard struct
- [ ] `crates/discovery-server/src/main.rs` — HTTP エンドポイント (axum)
  - `POST /a2a/register`
  - `GET /a2a/directory`
  - `GET /a2a/lookup?name=<n>`
  - `DELETE /a2a/unregister`
- [ ] `crates/p2p-daemon/src/command.rs` — A2aRegister/Lookup/Unregister
- [ ] `crates/p2p-cli/src/main.rs` — `p2p a2a` サブコマンド
- [ ] Unit tests (AgentCard serialization + directory lookup)

**Dependencies**: T3-1

---

## T3-3: 鍵ローテーション + 最終ドキュメント

**Deliverables**:
- [ ] `crates/p2p-cli/src/main.rs` — `p2p key rotate|revoke` コマンド
- [ ] `crates/p2p-daemon/src/command.rs` — KeyRotate / KeyRevoke
- [ ] `crates/p2p-storage/src/revocation.rs` — 失効リスト管理
- [ ] `docs/PROTOCOL.md` — ワイヤーフォーマット完全仕様 (CC BY 4.0)
- [ ] `docs/CHANGELOG.md` — v0.3.0 エントリ
- [ ] Phase 3 統合テスト

**Dependencies**: T3-1, T3-2

---

## 完了基準

- [ ] SwarmBuilder に relay + dcutr 追加完了
- [ ] discovery-server に A2A directory エンドポイント稼働
- [ ] `p2p key rotate` でキーペア更新
- [ ] `p2p a2a register` で AgentCard 登録
- [ ] `cargo test --workspace` 全 pass
- [ ] `docs/PROTOCOL.md` 完成

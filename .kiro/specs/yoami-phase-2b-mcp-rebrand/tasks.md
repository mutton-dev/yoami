# Phase 2b: MCP server + リブランド + Aider adapter — タスク分解

## T2b-1: MCP server (stdio JSON-RPC)

**Deliverables**:
- [ ] `crates/p2p-daemon/src/mcp.rs` — MCP server ループ (initialize / tools/list / tools/call)
- [ ] `crates/p2p-cli/src/main.rs` — `p2p daemon mcp` サブコマンド追加
- [ ] ツール定義: p2p_send / p2p_recv / p2p_status / p2p_peer_list / p2p_channel_send / p2p_file_offer
- [ ] Unit tests (MCP message parsing / tool dispatch)

**Dependencies**: T2a-4 (Phase 2a 完了)

---

## T2b-2: Aider adapter + v0.2 rebrand

**Deliverables**:
- [ ] `crates/yoami-adapters/src/aider.rs` — AIDER_SKILL_MANIFEST + wrap_for_aider
- [ ] `crates/yoami-adapters/src/lib.rs` 更新
- [ ] `Cargo.toml` workspace version → `0.2.0`
- [ ] `docs/CHANGELOG.md` — v0.2.0 エントリ
- [ ] Unit tests × 3 (Aider adapter)

**Dependencies**: T2b-1

---

## 完了基準

- [ ] `p2p daemon mcp` で stdio JSON-RPC サーバーが起動
- [ ] `tools/list` が 6 ツールを返す
- [ ] `tools/call p2p_status` が daemon に IPC して結果を返す
- [ ] Aider adapter テスト pass
- [ ] `cargo test --workspace` 全 pass

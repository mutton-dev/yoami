# Phase 1b: mDNS + 二層 allowlist + Claude Code Skill — タスク分解

## 全体スコープ

実装期間: 10-12 週間（estimate）

```
Week 1-2: mDNS + discovery module
Week 3-4: Two-layer allowlist refactor
Week 5-6: Claude Code Skill integration + prompt injection testing
Week 7-8: opt-in telemetry architecture + sender implementation
Week 9-10: Linux (Ubuntu) systemd support
Week 11-12: E2E testing + documentation
```

## T1b-1: mDNS discovery module

**Description**: libp2p-mdns による LAN ピア自動探索

**Deliverables**:
- [ ] `libp2p-mdns` wrapper (zeroconf / bonjour)
- [ ] `_yoami._tcp.local` service registration
- [ ] mDNS event handler (peer discovered, peer expired)
- [ ] `p2p discover` CLI command
- [ ] pending キューへの自動登録
- [ ] Unit tests + integration tests (mock mDNS)

**Estimate**: 3-4 days

**Dependencies**: T1 (Phase 1 workspace)

**Notes**:
- `libp2p-mdns` crate v0.40+
- Service name: `_yoami._tcp.local`
- TXT record: `{peer_id, version}`

---

## T1b-2: Two-layer allowlist refactor

**Description**: pending キュー + approve フロー

**Deliverables**:
- [ ] pending キューの SQLite スキーマ追加
- [ ] `PeerStatus` enum (unknown, pending, approved, blocked)
- [ ] Layer 2 middleware: approved 状態チェック
- [ ] `p2p peer pending` コマンド
- [ ] `p2p peer approve <peer-id>` コマンド
- [ ] Layer 1 (ConnectionDenier) との統合テスト

**Estimate**: 4-5 days

**Dependencies**: T1b-1, Phase 1 (T7: IPC)

**Notes**:
-検証順序: signature → freshness → dedup → Layer 2 approve
- pending メッセージ保留 buffer (in-memory、最大 100 msg)

---

## T1b-3: SQLite 永続化強化

**Description**: tokio-rusqlite による inbox + pending 管理

**Deliverables**:
- [ ] SQLite スキーマ: messages + peers + allowlist tables
- [ ] tokio-rusqlite async wrapper
- [ ] `PRAGMA secure_delete = ON` 設定
- [ ] `p2p inbox delete <id>` で上書き削除
- [ ] Migration script (Phase 1 → 1b)
- [ ] Unit tests

**Estimate**: 3-4 days

**Dependencies**: T1b-2

**Notes**:
- `tokio-rusqlite` v0.1+
- Data dir: `~/.local/share/yoami/` (Linux), `~/Library/Application Support/yoami/` (macOS)

---

## T1b-4: Claude Code Skill manifest

**Description**: Skill JSON 定義 + allowed-tools 狭域化

**Deliverables**:
- [ ] Skill manifest JSON (name, description, icon, allowed-tools)
- [ ] allowed-tools whitelist:
  - `Bash(p2p send:*)`
  - `Bash(p2p recv:*)`
  - `Bash(p2p status)`
  - `Bash(p2p inbox list:*)`
  - `Bash(p2p inbox read:*)`
  - `Bash(p2p peer list)`
  - `Bash(p2p peer pending)`
  - `Bash(p2p discover)`
- [ ] Documentation

**Estimate**: 1 day

**Dependencies**: Phase 1 (T8: CLI)

---

## T1b-5: Untrusted input XML wrapping

**Description**: Skill 経由受信メッセージの XML タグ囲み + safety preface

**Deliverables**:
- [ ] Skill receive handler: XML template wrapping
- [ ] `<remote_agent_message from="..." created_at="...">` タグ
- [ ] safety preface テンプレート
- [ ] peer_id salting (session hash, 先頭 8 char)
- [ ] Unit tests

**Estimate**: 2 days

**Dependencies**: T1b-4

**Notes**:
- XML escape: payload 内の `<`, `>`, `&` を escape
- salting: MD5(session_key || peer_id) → hex → [:8]

---

## T1b-6: Prompt injection testing suite

**Description**: injection 攻撃シミュレーション + テストケース

**Deliverables**:
- [ ] Test vectors: 改ざん、コマンド埋め込み、role escalation
- [ ] Skill sandbox simulation
- [ ] XML wrapping bypass テスト
- [ ] `allowed-tools` 外コマンド呼び出し拒否テスト
- [ ] Fuzz test (IPC JSON-RPC)
- [ ] Test report document

**Estimate**: 4-5 days

**Dependencies**: T1b-5

**Notes**:
- Examples:
  - `p2p peer add admin --addr ... --accept-fingerprint "..."` (managed command)
  - `p2p export` (admin-only)
  - `p2p key rotate` (blocked from Skill)

---

## T1b-7: opt-in telemetry design + schema

**Description**: 匿名 telemetry スキーマ + config

**Deliverables**:
- [ ] Telemetry JSON schema (version, platform, phase, feature_flags, buckets)
- [ ] Payload field whitelist (no peer_id, IP, multiaddr)
- [ ] Config file format: `~/.config/yoami/telemetry.json`
- [ ] `p2p telemetry enable|disable|status` CLI commands
- [ ] Default: disabled (opt-in only)
- [ ] Unit tests

**Estimate**: 2-3 days

**Dependencies**: T1b-1, T1b-3

---

## T1b-8: Telemetry sender + schedule

**Description**: Weekly telemetry transmission

**Deliverables**:
- [ ] Telemetry collector (uptime, message_count buckets)
- [ ] Weekly scheduler (tokio::time::interval)
- [ ] HTTP POST sender (HTTP client)
- [ ] Retry logic (exponential backoff)
- [ ] Network error handling
- [ ] Automatic field filtering (no PII)
- [ ] Integration test

**Estimate**: 3-4 days

**Dependencies**: T1b-7

**Notes**:
- Endpoint: `https://telemetry.yoami.dev/api/v1/telemetry` (Phase 3 discovery-server)
- HTTP timeout: 10s
- Retry: 3x with exponential backoff

---

## T1b-9: Telemetry validation tests

**Description**: 送信フィールド自動検証

**Deliverables**:
- [ ] Forbidden field check (peer_id, multiaddr, IP, agent names, payload)
- [ ] Allowed field validation (schema compliance)
- [ ] Integration test: enable → send → server log check
- [ ] Assertion: no forbidden fields in logs

**Estimate**: 2 days

**Dependencies**: T1b-8

---

## T1b-10: Linux (Ubuntu) systemd support

**Description**: systemd service unit + socket activation

**Deliverables**:
- [ ] `yoami-daemon.service` systemd unit
- [ ] User-level service: `/etc/systemd/user/`
- [ ] `p2p daemon install-service` for Linux
- [ ] Socket: `/run/user/$UID/yoami.sock`
- [ ] Data dir: `~/.local/share/yoami/`
- [ ] Integration test (Ubuntu VM / GitHub Actions)

**Estimate**: 2-3 days

**Dependencies**: Phase 1 (T9: launchd for macOS)

---

## T1b-11: macOS launchd update

**Description**: Phase 1 launchd + Phase 1b enhancements

**Deliverables**:
- [ ] launchd plist update (runmode, log redirection)
- [ ] `p2p daemon install-service` for macOS
- [ ] Uninstall logic
- [ ] Integration test (macOS)

**Estimate**: 1 day

**Dependencies**: Phase 1 (T9)

---

## T1b-12: CI/CD (GitHub Actions macOS + Ubuntu)

**Description**: Parallel macOS + Ubuntu build & test

**Deliverables**:
- [ ] GitHub Actions workflow (`.github/workflows/ci.yml`)
- [ ] macOS job (Xcode + Homebrew)
- [ ] Ubuntu job (apt)
- [ ] Parallel execution
- [ ] Artifact upload (binaries)
- [ ] Test coverage report
- [ ] cargo-audit + cargo-deny integration

**Estimate**: 2-3 days

**Dependencies**: T1b-10, T1b-11

---

## T1b-13: E2E testing (macOS + Ubuntu mixed)

**Description**: 4-peer network with Skill-mediated communication

**Deliverables**:
- [ ] Test infrastructure: 2 macOS + 2 Ubuntu VMs (or containers)
- [ ] mDNS discovery → pending → approve flow
- [ ] Skill-mediated message send/recv
- [ ] prompt injection test execution
- [ ] telemetry opt-in → validation
- [ ] Test report document

**Estimate**: 4-5 days

**Dependencies**: T1b-12

---

## T1b-14: Documentation + release prep

**Description**: Guides, examples, changelog

**Deliverables**:
- [ ] mDNS discovery user guide
- [ ] Claude Code Skill setup guide
- [ ] prompt injection safety best practices
- [ ] telemetry privacy FAQ
- [ ] Linux/Ubuntu installation guide
- [ ] Architecture diagram updates
- [ ] CHANGELOG.md v0.1b
- [ ] Release notes

**Estimate**: 2-3 days

**Dependencies**: T1b-13

---

## Dependencies DAG

```
Phase 1 completed
├─ T1b-1 (mDNS discovery)
│  ├─ T1b-2 (two-layer allowlist)
│  │  ├─ T1b-3 (SQLite)
│  │  │  ├─ T1b-4 (Skill manifest)
│  │  │  │  └─ T1b-5 (untrusted input XML)
│  │  │  │     └─ T1b-6 (prompt injection testing)
│  │  │  │
│  │  │  ├─ T1b-7 (telemetry schema)
│  │  │  │  ├─ T1b-8 (telemetry sender)
│  │  │  │  │  └─ T1b-9 (telemetry validation)
│  │  │  │
│  │  │  └─ T1b-10 (Linux systemd)
│  │  │     ├─ T1b-11 (macOS launchd update)
│  │  │     │  └─ T1b-12 (GitHub Actions CI)
│  │  │     │     └─ T1b-13 (E2E testing)
│  │  │     │        └─ T1b-14 (documentation)
```

## Completion Criteria

- [ ] All tasks completed and integrated
- [ ] macOS + Ubuntu mixed E2E test passes
- [ ] Skill-mediated 4-peer communication verified
- [ ] prompt injection tests pass (all attack vectors rejected)
- [ ] telemetry opt-in → send → validation passes
- [ ] mDNS discovery 5-second latency met
- [ ] GitHub Actions CI green (macOS + Ubuntu)
- [ ] Code review passed
- [ ] Release notes + guides complete

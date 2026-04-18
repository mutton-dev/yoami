# Yoami — Claude Code Project Instructions

## Steering（セッション開始時に必読）

以下を必ずセッション開始時に読み込むこと:

- `.kiro/steering/product.md` — ビジョン・KPI・設計原則
- `.kiro/steering/tech.md` — 技術スタック・クレート・プロトコル
- `.kiro/steering/structure.md` — Cargo workspace・命名規則

## アクティブ Spec（2026-04-18 時点）

| フィーチャー | フェーズ | requirements | design | tasks | 実装 |
|---|---|---|---|---|---|
| `yoami-phase-1-mvp-lan` | **完了** | ✅ | ✅ | ✅ | ✅ v0.1 |
| `yoami-phase-1b-mdns-skill` | **完了** | ✅ | ✅ | ✅ | ✅ v0.1b |
| `yoami-phase-2a-groups-files` | **完了** | ✅ | ✅ | ✅ | ✅ v0.2.0 |
| `yoami-phase-2b-mcp-rebrand` | **完了** | ✅ | ✅ | ✅ | ✅ v0.2.0 |
| `yoami-phase-3-wan-a2a` | **完了** | ✅ | ✅ | ✅ | ✅ v0.3.0 |
| `yoami-phase-4-cloud` | **実装中** | ✅ | ✅ | ✅ | 🚧 Sprint 1 |

次のアクション: Phase 4 実装（Sprint 1 から）。`/kiro:spec-impl yoami-phase-4-cloud T4-1` で開始。

---



**Project**: Yoami — Rust P2P AI Agent Communication Framework  
**Version**: 0.3.0  
**Last Updated**: 2026-04-18  
**Status**: Active development (Phase 1 implementation)

---

## Project Overview

Yoami is a **P2P (peer-to-peer) communication layer for AI agents** written in Rust. It enables multiple AI CLI tools (Claude Code, Gemini CLI, Codex, Aider) to communicate securely within a LAN or across WAN without cloud intermediaries.

### Key Characteristics

- **Distributed**: No central server (P2P architecture via libp2p)
- **Secure**: Noise XX + Ed25519 encryption by default
- **Agent-centric**: Designed for AI agent-to-agent workflows
- **Modular**: Cargo workspace with 6 crates
- **Multi-phase**: Phased roadmap (Phase 1–5+) tracked in PRD.md

---

## Development Methodology

### Spec-Driven Development (Kiro pattern)

All features follow a **3-phase approval workflow**:

1. **Phase 1: Requirements** → `/kiro:spec-requirements <feature>`
2. **Phase 2: Design** → `/kiro:spec-design <feature>`
3. **Phase 3: Tasks** → `/kiro:spec-tasks <feature>`
4. **Phase 4: Implementation** → `/kiro:spec-impl <feature> [tasks]`

**Rule**: Human review is required after each phase. Use `-y` flag only for intentional fast-track.

### Key Directories

```
.kiro/
├── steering/          # Project-wide context (product, tech, structure)
│   ├── product.md
│   ├── tech.md
│   └── structure.md
└── specs/             # Feature specifications (one per feature)
    ├── yoami-phase-1-mvp-lan/
    │   ├── spec.json
    │   ├── requirements.md
    │   ├── design.md
    │   └── tasks.md
    └── yoami-phase-1b-mdns-skill/
        └── [same structure]

docs/
├── PRD.md             # Product Requirements Document
├── threat-model.md    # Security threat model
└── ARCHITECTURE.md    # System design overview
```

---

## Language & Output Style

### Code Language
- **Implementation**: Rust (100%)
- **Comments**: Minimal, English (explain WHY, not WHAT)

### Documentation Language
- **Default**: English (internationally readable)
- **Project instructions**: Japanese (for team context) — but all code comments in English

### Output Style

**Tone**: Direct, concise. No ceremony.

```
✓ "Task done. Updated X, created Y, no blockers."
✗ "I've completed the requested task. Let me describe what I did..."
```

**Format Preferences**:
- Bullet points over prose
- Code snippets before explanation
- Errors/blockers flagged upfront

---

## Development Rules

### Code Quality

1. **No premature abstraction**: Three similar lines is OK; extract only if pattern is clear.
2. **Security first**: Use standard library defaults; never roll custom crypto.
3. **Testing**: Unit + integration tests required; E2E for Phase milestones.
4. **Error handling**: Validate at system boundaries (user input, network, file I/O); trust internal invariants.
5. **Logging**: Use `tracing` crate; respect privacy (no full peer_id in logs by default).

### Dependencies

- **Minimal**: Prefer Rust stdlib over external crates
- **Audited**: All dependencies must pass `cargo-audit` + `cargo-deny`
- **Locked**: Cargo.lock committed to version control

### File Organization

```
yoami/
├── Cargo.toml          # workspace root
├── yoami-core/         # libp2p swarm logic
├── yoami-cli/          # CLI frontend
├── yoami-daemon/       # actor daemon + IPC
├── yoami-proto/        # protocol + serialization
├── yoami-crypto/       # Noise + Ed25519
└── yoami-storage/      # SQLite (Phase 1b+)
```

---

## Security Requirements

### Encryption & Auth

- **TLS/DTLS**: Not used; Noise XX protocol instead (libp2p standard)
- **Signatures**: Ed25519 on all messages (canonical JSON via serde-jcs)
- **Validation order**: signature → freshness (±5 min) → dedup (24h) → allowlist

### Key Management

- **Storage**: OS keychain (macOS Keychain, Linux secret-service)
- **Backup**: age encryption for exports
- **Rotation**: Manual (Phase 3+)

### Threat Model

See `docs/threat-model.md`. Current scope (Phase 1):
- Protects against MITM on first connection (via fingerprint verification)
- Protects against replay attacks (message_id dedup + timestamp)
- **Does not protect against**: endpoint compromise, OS-level eavesdropping

---

## Git Workflow

### Branching

```
main                    # production-ready
└─ feature/phase-1-mvp  # feature branches
   └─ fix/issue-123     # bug fix branches
```

### Commits

- **One feature/fix per commit** when possible
- **Message format**:
  ```
  [Phase X] Brief title (50 char max)

  - Detailed bullet points
  - Why this change (context for future readers)
  - Related: issue #123 (if applicable)
  ```

- **No commits to main**: PR review required

### PR Review Checklist

- [ ] Passes CI (cargo test, clippy, fmt)
- [ ] Security: `cargo-audit`, `cargo-deny` pass
- [ ] Tests: unit + integration coverage
- [ ] Docs: README / CONTRIBUTING updated if needed
- [ ] Spec alignment: matches approved design.md

---

## CI/CD Pipeline

### GitHub Actions

**File**: `.github/workflows/ci.yml`

```yaml
- cargo fmt --check
- cargo clippy -- -D warnings
- cargo test --all-features
- cargo-audit
- cargo-deny check
```

**Platforms**: macOS (latest) + Ubuntu (latest LTS)

---

## Communication Channels

### Within Project

- **Design decisions**: Documented in `.kiro/steering/` files
- **Feature tracking**: PRD.md + spec.json
- **Known issues**: GitHub Issues (tagged Phase-X)
- **Async collaboration**: Git commits + PR descriptions

### Questions for AI Assistant

- "Can Claude..." → check `.kiro/steering/` first; then ask
- "How to implement X?" → check existing Phase design.md
- "Why did we choose Y?" → see decision in spec.json or steering docs

---

## Phase Milestones

### Phase 1 (Q1 2026): MVP LAN
- 2-machine P2P text messaging
- Noise XX + Ed25519 encryption
- Allowlist + signature validation
- **Completion criteria**: send/recv verified on 2 macOS PCs; replay attack rejected

### Phase 1b (Q2 2026): LAN Comfort + Claude Code Skill
- mDNS auto-discovery
- Two-layer allowlist (pending → approve)
- Claude Code Skill integration
- opt-in telemetry
- **Completion criteria**: Skill-mediated 4-peer communication; prompt injection tests pass

### Phase 2a (Q3 2026): Groups + File Transfer + Tier 2 Adapters
- gossipsub channels (3+ agents)
- File transfer (100 MiB, hash-verified)
- Gemini CLI + Codex CLI adapters
- **Completion criteria**: 3-peer group messaging; file integrity verified

### Phase 2b (Q4 2026): MCP Server + Rebrand
- MCP server exposure (Tier 1)
- Aider adapter (Tier 2)
- Rename to Yoami, publish to crates.io
- **Completion criteria**: MCP client invokes daemon; 4-client task delegation

### Phase 3 (Y2 Q1–Q2): WAN + A2A + Standardization
- Circuit Relay v2 (cross-LAN)
- Agent Card / A2A directory
- Key rotation / revocation
- Protocol standardization (separate repo, CC BY 4.0)
- **Completion criteria**: Cross-LAN communication; IANA provisional `agent://` registration

---

## Useful Commands

```bash
# Development
cargo build
cargo test --all-features
cargo clippy
cargo fmt

# Quality checks
cargo audit
cargo-deny check
cargo-udeps

# Spec workflow
/kiro:spec-status <feature-name>
/kiro:spec-requirements <feature-name>
/kiro:spec-design <feature-name>
/kiro:spec-tasks <feature-name>
/kiro:spec-impl <feature-name>

# Release
cargo release <crate-name> --execute
```

---

## Quick Onboarding Checklist

- [ ] Read PRD.md (product overview)
- [ ] Read ARCHITECTURE.md (technical design)
- [ ] Read `.kiro/steering/` files (project rules)
- [ ] Read Phase-N spec.json + design.md (current work)
- [ ] Set up Rust toolchain (1.75+, MSRV TBD)
- [ ] Run `cargo test` to verify environment
- [ ] Review threat-model.md (security assumptions)

---

## FAQ

**Q: Can I break the spec workflow?**  
A: No. The 3-phase approval ensures quality. If you need to skip a phase, document why and get explicit approval in the PR.

**Q: Do I need to implement all tasks in tasks.md?**  
A: No. tasks.md is a *suggestion*; refine it based on implementation learnings. Just ensure all acceptance criteria in requirements.md pass.

**Q: Where do I add a new protocol message type?**  
A: (1) Update `yoami-proto` (2) Add receiving logic in `yoami-core` Behaviour (3) Add CLI command in `yoami-cli` (4) Add test in unit + E2E.

**Q: How do I report a security issue?**  
A: Open a GitHub issue in security advisory format. Do not publish exploits publicly before mitigation is released.

---

## References

- **PRD**: `docs/PRD.md` — full product vision + phases
- **Architecture**: `docs/ARCHITECTURE.md` — system design
- **Threat Model**: `docs/threat-model.md` — security assumptions
- **Specs**: `.kiro/specs/<feature>/design.md` — implementation details per phase
- **libp2p**: https://docs.rs/libp2p/
- **Noise protocol**: https://noiseprotocol.org/

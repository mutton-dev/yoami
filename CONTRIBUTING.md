# Contributing to Yoami

## Development Setup

```bash
git clone https://github.com/yoami-project/yoami
cd yoami
cargo build --workspace
cargo test --workspace
```

## Code Style

- `cargo fmt` before commits
- `cargo clippy -- -D warnings` must pass
- Tests required for new features

## Spec-Driven Development

All features follow the Kiro workflow:
1. Requirements (`.kiro/specs/<feature>/requirements.md`)
2. Design (`.kiro/specs/<feature>/design.md`)
3. Tasks (`.kiro/specs/<feature>/tasks.md`)
4. Implementation

Human review required after each phase.

## Pull Request Checklist

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace -- -D warnings` passes
- [ ] `cargo fmt --check` passes
- [ ] New features have tests
- [ ] Spec alignment verified

## Security

Do not roll custom crypto. Use libp2p-noise and ed25519-dalek directly.

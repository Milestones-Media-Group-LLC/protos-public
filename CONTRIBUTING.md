# Contributing to `protos-public`

Thank you for contributing!

## Branch & PR Flow

- Target **`integration`** for feature, fix, docs, and chore pull requests (or
  `main` for repository releases/promotions).
- External pull requests require maintainer review before merging (enforced by
  `pr-policy.yml`).

## Before Opening a PR

Verify proto syntax, JSON Schemas, formatting, Clippy, and workspace tests:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

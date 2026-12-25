# AGENTS.md — `protos-public`

Canonical public Protobuf contracts (`mmg.llm.v1`, `mmg.trace.v1`, `mmg.graph.v1`) and zero-`protoc` Rust wire + `.textproto` codecs (`mmg-public-proto`).

## Invariants
- **Protobuf-Native Formats:** Use canonical `.textproto` (`# proto-file:` / `# proto-message:` headers, prefixed enum names) for human-readable files and binary `prost::Message` bytes for ConnectRPC/gRPC wire transport. Do not add JSON config detours for Protobuf payloads.
- **Bidirectional `protoc` Parity:** Every schema or `.textproto` codec change must pass `protoc --encode` and `protoc --decode` round-trip tests (`cargo test --workspace`).
- **Public Boundary:** Never mention private repositories or internal-only services in schemas, comments, tests, or docs.
- **Verification Gate:** Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

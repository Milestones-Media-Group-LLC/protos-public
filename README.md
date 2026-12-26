# protos-public

Public Apache-2.0 Protobuf contracts, zero-`protoc` pure-Rust types (`mmg-public-proto`), and closed Draft 2020-12 JSON Schemas shared across Milestones Media Group OSS projects.

## Packages

| Proto Package | File | Purpose |
| --- | --- | --- |
| `mmg.llm.v1` | `proto/mmg/llm/v1/routes.proto` | Unified LLM routing directory (`local` vs `cloud`, `cli` vs `api` vs `mcp-sampling`, data-classification clearance, and ROI circuit-breaker policy). |
| `mmg.trace.v1` | `proto/mmg/trace/v1/trace.proto` | Vendor-neutral session trace envelope (`TerminalEvent`, `ToolEvent`, `UsageEvent`, `SessionSummary`) without prompt or thought prose. |
| `mmg.graph.v1` | `proto/mmg/graph/v1/overlay.proto` | Epistemic code-graph overlay contracts (`EdgeConfidence`, `EdgeCertainty`, `UnknownEdgeMarker`, `CommunityBrief`, `SemanticEdgeProposal`, `SemanticOverlay`). |
| `mmg.graph.v1` | `proto/mmg/graph/v1/fingerprint.proto` | Layered language-identification signal cascade (`SignalLayer`: Coarse → Medium → Fine, `TieBreakerRule`, `SignalFusionResult`, and per-language `.textproto` fingerprints). |

## Zero-`protoc` Rust Usage

`crates/mmg-public-proto` ships committed pure-Rust types deriving `prost::Message` / `prost::Enumeration` alongside a zero-`protoc` `.textproto` parser/formatter (`textproto.rs`, `graph_fingerprint_textproto.rs`) verified bidirectionally against `protoc --encode` / `protoc --decode` for binary Protobuf wire compatibility, with `#![forbid(unsafe_code)]` and no `build.rs`. Downstream Rust crates can depend on `mmg-public-proto` without installing `protoc`.

## JSON Schemas

Closed Draft 2020-12 schemas (`additionalProperties: false`) live under `gen/jsonschema/`:

- `gen/jsonschema/llm-routes.schema.json` (`urn:mmg:schema:v1:llm-routes`)
- `gen/jsonschema/trace-event.schema.json` (`urn:mmg:schema:v1:trace-event`)
- `gen/jsonschema/graph-overlay.schema.json` (`urn:mmg:schema:v1:graph-overlay`)

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

Licensed under the [Apache License, Version 2.0](LICENSE).

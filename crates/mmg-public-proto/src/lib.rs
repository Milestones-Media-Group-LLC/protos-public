//! Zero-`protoc` pure-Rust Protobuf and Serde contracts for `mmg.llm.v1`,
//! `mmg.trace.v1`, and `mmg.graph.v1`.
#![forbid(unsafe_code)]

pub mod graph;
mod graph_adapter;
mod graph_fingerprint;
mod graph_fingerprint_textproto;
pub mod llm;
pub mod textproto;
pub mod trace;

/// Current schema version for `mmg.llm.v1.LlmRoutesConfig`.
pub const LLM_ROUTES_VERSION: u32 = 1;
/// Current schema version for `mmg.graph.v1.SemanticOverlay`.
pub const GRAPH_OVERLAY_SCHEMA_VERSION: u32 = 1;
/// Current schema version for `mmg.graph.v1.AdapterManifest`.
pub const ADAPTER_MANIFEST_SCHEMA_VERSION: u32 = 1;
/// Current schema version for `mmg.graph.v1.LanguageFingerprint`.
pub const LANGUAGE_FINGERPRINT_SCHEMA_VERSION: u32 = 1;

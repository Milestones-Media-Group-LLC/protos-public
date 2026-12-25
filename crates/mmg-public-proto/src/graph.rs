//! Wire-compatible Rust types for `proto/mmg/graph/v1/overlay.proto`.

pub mod v1 {
    use prost::{Enumeration, Message};
    use serde::{Deserialize, Serialize};

    #[derive(
        Clone,
        Copy,
        Debug,
        Eq,
        PartialEq,
        Ord,
        PartialOrd,
        Hash,
        Enumeration,
        Serialize,
        Deserialize,
    )]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    #[repr(i32)]
    pub enum EdgeConfidence {
        Unspecified = 0,
        Extracted = 1,
        Inferred = 2,
        Ambiguous = 3,
    }

    #[derive(
        Clone,
        Copy,
        Debug,
        Eq,
        PartialEq,
        Ord,
        PartialOrd,
        Hash,
        Enumeration,
        Serialize,
        Deserialize,
    )]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    #[repr(i32)]
    pub enum EdgeCertainty {
        Unspecified = 0,
        Exact = 1,
        Unknown = 2,
    }

    #[derive(Clone, PartialEq, Eq, Ord, PartialOrd, Hash, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct UnknownEdgeMarker {
        #[prost(string, tag = "1")]
        pub kind: String,
        #[prost(string, tag = "2")]
        pub detail: String,
        #[prost(uint32, tag = "3")]
        pub line: u32,
    }

    #[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct CommunityBrief {
        #[prost(uint32, tag = "1")]
        pub community_id: u32,
        #[prost(string, tag = "2")]
        pub members_sha256: String,
        #[prost(string, tag = "3")]
        pub summary: String,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SemanticEdgeProposal {
        #[prost(string, tag = "1")]
        pub source: String,
        #[prost(string, tag = "2")]
        pub target: String,
        #[prost(string, tag = "3")]
        pub relation: String,
        #[prost(float, tag = "4")]
        pub confidence_score: f32,
        #[prost(string, tag = "5")]
        pub source_file: String,
        #[prost(uint32, tag = "6")]
        pub line: u32,
        #[prost(string, tag = "7")]
        pub file_content_hash: String,
        #[prost(string, tag = "8")]
        pub rationale: String,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SemanticOverlay {
        #[prost(uint32, tag = "1")]
        pub schema_version: u32,
        #[prost(string, tag = "2")]
        pub generator: String,
        #[prost(message, repeated, tag = "3")]
        #[serde(default)]
        pub community_briefs: Vec<CommunityBrief>,
        #[prost(message, repeated, tag = "4")]
        #[serde(default)]
        pub edge_proposals: Vec<SemanticEdgeProposal>,
    }

    pub use crate::graph_adapter::*;
    pub use crate::graph_fingerprint::*;
}

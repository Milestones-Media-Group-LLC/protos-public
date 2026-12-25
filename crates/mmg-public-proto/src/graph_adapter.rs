//! Wire-compatible Rust types for `proto/mmg/graph/v1/adapter.proto`.

use crate::graph::v1::{EdgeConfidence, UnknownEdgeMarker};
use prost::{Enumeration, Message};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum AdapterRuntime {
    Unspecified = 0,
    BuiltinAst = 1,
    Subprocess = 2,
    TreeSitterQuery = 3,
    Wasm = 4,
    GenericFallback = 5,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum AdapterCapability {
    Unspecified = 0,
    Graph = 1,
    Complexity = 2,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
#[repr(i32)]
pub enum NodeKind {
    Unspecified = 0,
    File = 1,
    Module = 2,
    Class = 3,
    Struct = 4,
    Enum = 5,
    Trait = 6,
    Interface = 7,
    Function = 8,
    Method = 9,
    Message = 10,
    Service = 11,
    Rpc = 12,
    Document = 13,
    Heading = 14,
    ConfigKey = 15,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
#[repr(i32)]
pub enum EdgeKind {
    Unspecified = 0,
    Contains = 1,
    Imports = 2,
    Calls = 3,
    Inherits = 4,
    Implements = 5,
    References = 6,
    Documents = 7,
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn is_false(v: &bool) -> bool {
    !*v
}

macro_rules! graph_enum_serde {
    ($mod_name:ident, $enum_ty:ident) => {
        mod $mod_name {
            use super::$enum_ty;
            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            pub fn serialize<S: Serializer>(val: &i32, ser: S) -> Result<S::Ok, S::Error> {
                let variant = <$enum_ty>::try_from(*val)
                    .map_err(|_| serde::ser::Error::custom(format!("invalid enum value {val}")))?;
                variant.serialize(ser)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<i32, D::Error> {
                let variant = <$enum_ty>::deserialize(de)?;
                Ok(variant as i32)
            }
        }
    };
}

graph_enum_serde!(serde_runtime, AdapterRuntime);
graph_enum_serde!(serde_node_kind, NodeKind);
graph_enum_serde!(serde_edge_kind, EdgeKind);
graph_enum_serde!(serde_edge_confidence, EdgeConfidence);

mod serde_capabilities {
    use super::AdapterCapability;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(vals: &[i32], ser: S) -> Result<S::Ok, S::Error> {
        let mut out = Vec::with_capacity(vals.len());
        for &v in vals {
            out.push(
                AdapterCapability::try_from(v)
                    .map_err(|_| serde::ser::Error::custom(format!("invalid capability {v}")))?,
            );
        }
        out.serialize(ser)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<i32>, D::Error> {
        let vals = Vec::<AdapterCapability>::deserialize(de)?;
        Ok(vals.into_iter().map(|c| c as i32).collect())
    }
}

#[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterManifest {
    #[prost(uint32, tag = "1")]
    pub schema_version: u32,
    #[prost(string, tag = "2")]
    pub id: String,
    #[prost(string, tag = "3")]
    pub version: String,
    #[prost(string, tag = "4")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub contract_req: String,
    #[prost(enumeration = "AdapterRuntime", tag = "5")]
    #[serde(with = "serde_runtime")]
    pub runtime: i32,
    #[prost(uint32, tag = "6")]
    #[serde(default)]
    pub priority: u32,
    #[prost(enumeration = "AdapterCapability", repeated, tag = "7")]
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "serde_capabilities"
    )]
    pub capabilities: Vec<i32>,
    #[prost(string, repeated, tag = "8")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    #[prost(string, repeated, tag = "9")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[prost(string, tag = "10")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub command: String,
    #[prost(string, repeated, tag = "11")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[prost(string, repeated, tag = "12")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pass_env: Vec<String>,
    #[prost(uint32, tag = "13")]
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub timeout_ms: u32,
    #[prost(uint32, tag = "14")]
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub max_output_bytes: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallableMetrics {
    #[prost(uint32, tag = "1")]
    pub line: u32,
    #[prost(uint32, tag = "2")]
    #[serde(default)]
    pub span_lines: u32,
    #[prost(uint32, tag = "3")]
    #[serde(default)]
    pub params: u32,
    #[prost(uint32, tag = "4")]
    #[serde(default)]
    pub body_nonblank_lines: u32,
    #[prost(uint32, tag = "5")]
    #[serde(default)]
    pub stmt_count: u32,
    #[prost(uint32, tag = "6")]
    #[serde(default)]
    pub branch_complexity: u32,
    #[prost(uint32, tag = "7")]
    #[serde(default)]
    pub max_control_nesting: u32,
    #[prost(uint32, tag = "8")]
    #[serde(default)]
    pub call_count: u32,
    #[prost(bool, tag = "9")]
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_concrete: bool,
    #[prost(bool, tag = "10")]
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_trait_or_interface: bool,
    #[prost(bool, tag = "11")]
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_test: bool,
}

#[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileComplexityMetrics {
    #[prost(string, tag = "1")]
    pub language: String,
    #[prost(enumeration = "AdapterRuntime", tag = "2")]
    #[serde(default, skip_serializing_if = "is_zero_i32", with = "serde_runtime")]
    pub mode: i32,
    #[prost(bool, tag = "3")]
    #[serde(default)]
    pub has_syntax_errors: bool,
    #[prost(uint32, tag = "4")]
    #[serde(default)]
    pub total_lines: u32,
    #[prost(uint32, tag = "5")]
    #[serde(default)]
    pub code_lines: u32,
    #[prost(uint32, tag = "6")]
    #[serde(default)]
    pub blank_lines: u32,
    #[prost(uint32, tag = "7")]
    #[serde(default)]
    pub comment_lines: u32,
    #[prost(uint32, tag = "8")]
    #[serde(default)]
    pub ast_nodes: u32,
    #[prost(uint32, tag = "9")]
    #[serde(default)]
    pub max_ast_depth: u32,
    #[prost(uint32, tag = "10")]
    #[serde(default)]
    pub imports_count: u32,
    #[prost(uint32, tag = "11")]
    #[serde(default)]
    pub unwrap_or_panic_count: u32,
    #[prost(uint32, tag = "12")]
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub unwrap_first_line: u32,
    #[prost(uint32, repeated, tag = "13")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banner_comment_lines: Vec<u32>,
    #[prost(uint32, repeated, tag = "14")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub empty_catch_lines: Vec<u32>,
    #[prost(uint32, repeated, tag = "15")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub single_method_interface_lines: Vec<u32>,
    #[prost(message, repeated, tag = "16")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub callables: Vec<CallableMetrics>,
}

#[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractedNode {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(string, tag = "2")]
    pub label: String,
    #[prost(enumeration = "NodeKind", tag = "3")]
    #[serde(with = "serde_node_kind")]
    pub kind: i32,
    #[prost(string, tag = "4")]
    pub language: String,
    #[prost(string, tag = "5")]
    pub source_file: String,
    #[prost(uint32, tag = "6")]
    pub line: u32,
    #[prost(uint32, tag = "7")]
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub end_line: u32,
    #[prost(string, tag = "8")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub signature: String,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractedEdge {
    #[prost(string, tag = "1")]
    pub source: String,
    #[prost(string, tag = "2")]
    pub target: String,
    #[prost(enumeration = "EdgeKind", tag = "3")]
    #[serde(with = "serde_edge_kind")]
    pub relation: i32,
    #[prost(enumeration = "EdgeConfidence", tag = "4")]
    #[serde(with = "serde_edge_confidence")]
    pub confidence: i32,
    #[prost(float, tag = "5")]
    pub confidence_score: f32,
    #[prost(string, tag = "6")]
    pub source_file: String,
    #[prost(uint32, tag = "7")]
    pub line: u32,
}

#[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingReference {
    #[prost(string, tag = "1")]
    pub from_id: String,
    #[prost(string, tag = "2")]
    pub target_name: String,
    #[prost(enumeration = "EdgeKind", tag = "3")]
    #[serde(with = "serde_edge_kind")]
    pub relation: i32,
    #[prost(string, tag = "4")]
    pub source_file: String,
    #[prost(uint32, tag = "5")]
    pub line: u32,
}

#[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileAnalysisRequest {
    #[prost(string, tag = "1")]
    pub rel_path: String,
    #[prost(string, tag = "2")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content_hash: String,
    #[prost(string, tag = "3")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language_hint: String,
    #[prost(string, tag = "4")]
    pub source_utf8: String,
    #[prost(enumeration = "AdapterCapability", repeated, tag = "5")]
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "serde_capabilities"
    )]
    pub requested: Vec<i32>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileAnalysis {
    #[prost(string, tag = "1")]
    pub source_file: String,
    #[prost(string, tag = "2")]
    pub language: String,
    #[prost(string, tag = "3")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content_hash: String,
    #[prost(string, tag = "4")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adapter_id: String,
    #[prost(string, tag = "5")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adapter_version: String,
    #[prost(enumeration = "AdapterRuntime", tag = "6")]
    #[serde(default, skip_serializing_if = "is_zero_i32", with = "serde_runtime")]
    pub mode: i32,
    #[prost(message, repeated, tag = "7")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<ExtractedNode>,
    #[prost(message, repeated, tag = "8")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<ExtractedEdge>,
    #[prost(message, repeated, tag = "9")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_refs: Vec<PendingReference>,
    #[prost(message, repeated, tag = "10")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_edges: Vec<UnknownEdgeMarker>,
    #[prost(message, optional, tag = "11")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complexity: Option<FileComplexityMetrics>,
}

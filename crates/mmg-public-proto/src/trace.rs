//! Wire-compatible Rust types for `proto/mmg/trace/v1/trace.proto`.

pub mod v1 {
    use prost::{Enumeration, Message, Oneof};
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
    #[serde(rename_all = "snake_case")]
    #[repr(i32)]
    pub enum TerminalOutcome {
        Unspecified = 0,
        InProgress = 1,
        Completed = 2,
        Failed = 3,
        Canceled = 4,
    }

    mod serde_terminal_outcome {
        use super::TerminalOutcome;
        use serde::{Deserialize, Deserializer, Serialize, Serializer};

        pub fn serialize<S: Serializer>(val: &i32, ser: S) -> Result<S::Ok, S::Error> {
            let variant = TerminalOutcome::try_from(*val).map_err(|_| {
                serde::ser::Error::custom(format!("invalid TerminalOutcome value {val}"))
            })?;
            variant.serialize(ser)
        }

        pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<i32, D::Error> {
            let variant = TerminalOutcome::deserialize(de)?;
            Ok(variant as i32)
        }
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct TerminalEvent {
        #[prost(string, tag = "1")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub session_id: String,
        #[prost(string, tag = "2")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub step_id: String,
        #[prost(string, tag = "3")]
        pub command: String,
        #[prost(enumeration = "TerminalOutcome", tag = "4")]
        #[serde(with = "serde_terminal_outcome")]
        pub outcome: i32,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ToolEvent {
        #[prost(string, tag = "1")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub session_id: String,
        #[prost(string, tag = "2")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub step_id: String,
        #[prost(string, tag = "3")]
        pub tool: String,
        #[prost(bool, tag = "4")]
        #[serde(default)]
        pub completed: bool,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct UsageEvent {
        #[prost(string, tag = "1")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub session_id: String,
        #[prost(uint64, tag = "2")]
        #[serde(default)]
        pub input_tokens: u64,
        #[prost(uint64, tag = "3")]
        #[serde(default)]
        pub output_tokens: u64,
        #[prost(uint64, tag = "4")]
        #[serde(default)]
        pub cache_input_tokens: u64,
        #[prost(uint64, tag = "5")]
        #[serde(default)]
        pub cache_create_tokens: u64,
        #[prost(uint64, tag = "6")]
        #[serde(default)]
        pub assist_tokens: u64,
        #[prost(double, tag = "7")]
        #[serde(default)]
        pub cost_usd: f64,
    }

    #[derive(Clone, PartialEq, Oneof, Serialize, Deserialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    pub enum TracePayload {
        #[prost(message, tag = "1")]
        Terminal(TerminalEvent),
        #[prost(message, tag = "2")]
        Tool(ToolEvent),
        #[prost(message, tag = "3")]
        Usage(UsageEvent),
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    pub struct TraceEvent {
        #[prost(oneof = "TracePayload", tags = "1, 2, 3")]
        #[serde(flatten)]
        pub payload: Option<TracePayload>,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SessionSummary {
        #[prost(string, tag = "1")]
        pub session_id: String,
        #[prost(string, tag = "2")]
        #[serde(default)]
        pub project_dir: String,
        #[prost(uint32, tag = "3")]
        #[serde(default)]
        pub model_usage_count: u32,
        #[prost(uint64, tag = "4")]
        #[serde(default)]
        pub total_input_tokens: u64,
        #[prost(uint64, tag = "5")]
        #[serde(default)]
        pub total_output_tokens: u64,
        #[prost(uint64, tag = "6")]
        #[serde(default)]
        pub total_cache_input_tokens: u64,
        #[prost(uint64, tag = "7")]
        #[serde(default)]
        pub total_cache_create_tokens: u64,
        #[prost(uint64, tag = "8")]
        #[serde(default)]
        pub total_assist_tokens: u64,
        #[prost(double, tag = "9")]
        #[serde(default)]
        pub total_cost_usd: f64,
    }
}

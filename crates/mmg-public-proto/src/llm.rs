//! Wire-compatible Rust types for `proto/mmg/llm/v1/routes.proto`.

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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum VendorKind {
        Unspecified = 0,
        Antigravity = 1,
        Grok = 2,
        #[serde(alias = "openai")]
        OpenAi = 3,
        Junie = 4,
        LocalOpenaiCompat = 5,
        McpHost = 6,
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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum Locality {
        Unspecified = 0,
        Local = 1,
        Cloud = 2,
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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum TransportKind {
        Unspecified = 0,
        Cli = 1,
        Api = 2,
        McpSampling = 3,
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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum ModelTier {
        Unspecified = 0,
        Nano = 1,
        Fast = 2,
        Reasoning = 3,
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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum DataClass {
        Unspecified = 0,
        Public = 1,
        Internal = 2,
        Restricted = 3,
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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum LocalityPolicy {
        Unspecified = 0,
        LocalOnly = 1,
        LocalFirst = 2,
        CloudAllowed = 3,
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
    #[serde(rename_all = "kebab-case")]
    #[repr(i32)]
    pub enum FallbackMode {
        Unspecified = 0,
        Off = 1,
        DossierOnly = 2,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ProviderSpec {
        #[prost(string, tag = "1")]
        pub id: String,
        #[prost(enumeration = "VendorKind", tag = "2")]
        pub vendor: i32,
        #[prost(enumeration = "Locality", tag = "3")]
        pub locality: i32,
        #[prost(enumeration = "TransportKind", tag = "4")]
        pub transport: i32,
        #[prost(enumeration = "ModelTier", tag = "5")]
        #[serde(default)]
        pub tier: i32,
        #[prost(enumeration = "DataClass", tag = "6")]
        #[serde(default)]
        pub max_classification: i32,
        #[prost(string, tag = "7")]
        #[serde(default)]
        pub command: String,
        #[prost(string, repeated, tag = "8")]
        #[serde(default)]
        pub args: Vec<String>,
        #[prost(string, repeated, tag = "9")]
        #[serde(default)]
        pub pass_env: Vec<String>,
        #[prost(string, tag = "10")]
        #[serde(default)]
        pub base_url: String,
        #[prost(string, tag = "11")]
        #[serde(default)]
        pub api_key_env: String,
        #[prost(string, tag = "12")]
        #[serde(default)]
        pub model: String,
        #[prost(uint32, tag = "13")]
        #[serde(default)]
        pub timeout_ms: u32,
        #[prost(uint32, tag = "14")]
        #[serde(default)]
        pub max_output_tokens: u32,
    }

    #[derive(Clone, Copy, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct CircuitBreakerPolicy {
        #[prost(uint32, tag = "1")]
        #[serde(default)]
        pub max_tokens_per_call: u32,
        #[prost(uint32, tag = "2")]
        #[serde(default)]
        pub max_calls_per_turn: u32,
        #[prost(uint32, tag = "3")]
        #[serde(default)]
        pub max_spend_ratio_bps: u32,
        #[prost(uint32, tag = "4")]
        #[serde(default)]
        pub friction_session_threshold: u32,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct RouteRule {
        #[prost(string, tag = "1")]
        pub service: String,
        #[prost(string, tag = "2")]
        pub capability: String,
        #[prost(bool, tag = "3")]
        #[serde(default)]
        pub enabled: bool,
        #[prost(enumeration = "LocalityPolicy", tag = "4")]
        #[serde(default)]
        pub locality_policy: i32,
        #[prost(enumeration = "FallbackMode", tag = "5")]
        #[serde(default)]
        pub fallback_mode: i32,
        #[prost(string, repeated, tag = "6")]
        #[serde(default)]
        pub allowed_providers: Vec<String>,
        #[prost(message, optional, tag = "7")]
        #[serde(default)]
        pub budget: Option<CircuitBreakerPolicy>,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct LlmRoutesConfig {
        #[prost(uint32, tag = "1")]
        pub routes_version: u32,
        #[prost(message, repeated, tag = "2")]
        #[serde(default)]
        pub providers: Vec<ProviderSpec>,
        #[prost(message, repeated, tag = "3")]
        #[serde(default)]
        pub routes: Vec<RouteRule>,
    }
}

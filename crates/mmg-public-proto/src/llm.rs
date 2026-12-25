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
        #[serde(rename = "openai", alias = "open-ai")]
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

    fn is_zero_i32(v: &i32) -> bool {
        *v == 0
    }

    fn is_zero_u32(v: &u32) -> bool {
        *v == 0
    }

    macro_rules! prost_enum_serde {
        ($mod_name:ident, $enum_ty:ident) => {
            mod $mod_name {
                use super::$enum_ty;
                use serde::{Deserialize, Deserializer, Serialize, Serializer};

                pub fn serialize<S: Serializer>(val: &i32, ser: S) -> Result<S::Ok, S::Error> {
                    let variant = <$enum_ty>::try_from(*val).map_err(|_| {
                        serde::ser::Error::custom(format!("invalid enum value {val}"))
                    })?;
                    variant.serialize(ser)
                }

                pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<i32, D::Error> {
                    let variant = <$enum_ty>::deserialize(de)?;
                    Ok(variant as i32)
                }
            }
        };
    }

    prost_enum_serde!(serde_vendor_kind, VendorKind);
    prost_enum_serde!(serde_locality, Locality);
    prost_enum_serde!(serde_transport_kind, TransportKind);
    prost_enum_serde!(serde_model_tier, ModelTier);
    prost_enum_serde!(serde_data_class, DataClass);
    prost_enum_serde!(serde_locality_policy, LocalityPolicy);
    prost_enum_serde!(serde_fallback_mode, FallbackMode);

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ProviderSpec {
        #[prost(string, tag = "1")]
        pub id: String,
        #[prost(enumeration = "VendorKind", tag = "2")]
        #[serde(with = "serde_vendor_kind")]
        pub vendor: i32,
        #[prost(enumeration = "Locality", tag = "3")]
        #[serde(with = "serde_locality")]
        pub locality: i32,
        #[prost(enumeration = "TransportKind", tag = "4")]
        #[serde(with = "serde_transport_kind")]
        pub transport: i32,
        #[prost(enumeration = "ModelTier", tag = "5")]
        #[serde(
            default,
            skip_serializing_if = "is_zero_i32",
            with = "serde_model_tier"
        )]
        pub tier: i32,
        #[prost(enumeration = "DataClass", tag = "6")]
        #[serde(
            default,
            skip_serializing_if = "is_zero_i32",
            with = "serde_data_class"
        )]
        pub max_classification: i32,
        #[prost(string, tag = "7")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub command: String,
        #[prost(string, repeated, tag = "8")]
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub args: Vec<String>,
        #[prost(string, repeated, tag = "9")]
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub pass_env: Vec<String>,
        #[prost(string, tag = "10")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub base_url: String,
        #[prost(string, tag = "11")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub api_key_env: String,
        #[prost(string, tag = "12")]
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub model: String,
        #[prost(uint32, tag = "13")]
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        pub timeout_ms: u32,
        #[prost(uint32, tag = "14")]
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        pub max_output_tokens: u32,
    }

    #[derive(Clone, Copy, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct CircuitBreakerPolicy {
        #[prost(uint32, tag = "1")]
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        pub max_tokens_per_call: u32,
        #[prost(uint32, tag = "2")]
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        pub max_calls_per_turn: u32,
        #[prost(uint32, tag = "3")]
        #[serde(default)]
        pub max_spend_ratio_bps: u32,
        #[prost(uint32, tag = "4")]
        #[serde(default, skip_serializing_if = "is_zero_u32")]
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
        #[serde(
            default,
            skip_serializing_if = "is_zero_i32",
            with = "serde_locality_policy"
        )]
        pub locality_policy: i32,
        #[prost(enumeration = "FallbackMode", tag = "5")]
        #[serde(
            default,
            skip_serializing_if = "is_zero_i32",
            with = "serde_fallback_mode"
        )]
        pub fallback_mode: i32,
        #[prost(string, repeated, tag = "6")]
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub allowed_providers: Vec<String>,
        #[prost(message, optional, tag = "7")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub budget: Option<CircuitBreakerPolicy>,
    }

    #[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct LlmRoutesConfig {
        #[prost(uint32, tag = "1")]
        pub routes_version: u32,
        #[prost(message, repeated, tag = "2")]
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub providers: Vec<ProviderSpec>,
        #[prost(message, repeated, tag = "3")]
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub routes: Vec<RouteRule>,
    }
}

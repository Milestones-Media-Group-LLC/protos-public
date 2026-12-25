//! Wire-compatible Rust types for `proto/mmg/graph/v1/fingerprint.proto`.

use prost::{Enumeration, Message};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum RidgeKind {
    Unspecified = 0,
    BoundaryPrior = 1,
    LexicalKeywords = 2,
    OperatorBigrams = 3,
    StructuralGeometry = 4,
    DeclarationSyntax = 5,
    ImportErrorIdioms = 6,
    Custom = 7,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum CommentStyle {
    Unspecified = 0,
    CStyle = 1,
    Hash = 2,
    DoubleDash = 3,
    Xml = 4,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum StringDelimiterStyle {
    Unspecified = 0,
    DoubleAndSingle = 1,
    DoubleWithCharSingle = 2,
    TripleQuoted = 3,
    BacktickRaw = 4,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum BlockDelimiterStyle {
    Unspecified = 0,
    Braces = 1,
    IndentColon = 2,
    KeywordEnd = 3,
    ShellFi = 4,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum ParamSyntaxStyle {
    Unspecified = 0,
    NameColonType = 1,
    TypeName = 2,
    NameType = 3,
    Untyped = 4,
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

fn is_false(v: &bool) -> bool {
    !*v
}

macro_rules! fp_enum_serde {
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

fp_enum_serde!(serde_ridge_kind, RidgeKind);
fp_enum_serde!(serde_comment_style, CommentStyle);
fp_enum_serde!(serde_string_style, StringDelimiterStyle);
fp_enum_serde!(serde_block_style, BlockDelimiterStyle);
fp_enum_serde!(serde_param_style, ParamSyntaxStyle);

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RidgeFeature {
    #[prost(string, tag = "1")]
    pub key: String,
    #[prost(float, tag = "2")]
    #[serde(default)]
    pub weight: f32,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RidgeVector {
    #[prost(enumeration = "RidgeKind", tag = "1")]
    #[serde(with = "serde_ridge_kind")]
    pub kind: i32,
    #[prost(string, tag = "2")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub custom_name: String,
    #[prost(float, tag = "3")]
    #[serde(default)]
    pub precision_weight: f32,
    #[prost(message, repeated, tag = "4")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<RidgeFeature>,
}

#[derive(Clone, PartialEq, Eq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageProfile {
    #[prost(enumeration = "CommentStyle", tag = "1")]
    #[serde(
        default,
        skip_serializing_if = "is_zero_i32",
        with = "serde_comment_style"
    )]
    pub comment_style: i32,
    #[prost(bool, tag = "2")]
    #[serde(default, skip_serializing_if = "is_false")]
    pub preprocessor_hash: bool,
    #[prost(enumeration = "StringDelimiterStyle", tag = "3")]
    #[serde(
        default,
        skip_serializing_if = "is_zero_i32",
        with = "serde_string_style"
    )]
    pub string_style: i32,
    #[prost(enumeration = "BlockDelimiterStyle", tag = "4")]
    #[serde(
        default,
        skip_serializing_if = "is_zero_i32",
        with = "serde_block_style"
    )]
    pub block_style: i32,
    #[prost(enumeration = "ParamSyntaxStyle", tag = "5")]
    #[serde(
        default,
        skip_serializing_if = "is_zero_i32",
        with = "serde_param_style"
    )]
    pub param_style: i32,
    #[prost(string, repeated, tag = "6")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub catch_keywords: Vec<String>,
    #[prost(string, repeated, tag = "7")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fn_keywords: Vec<String>,
    #[prost(string, repeated, tag = "8")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub type_keywords: Vec<String>,
    #[prost(string, repeated, tag = "9")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub import_prefixes: Vec<String>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageFingerprint {
    #[prost(uint32, tag = "1")]
    pub schema_version: u32,
    #[prost(string, tag = "2")]
    pub language: String,
    #[prost(string, repeated, tag = "3")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    #[prost(string, repeated, tag = "4")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ambiguous_extensions: Vec<String>,
    #[prost(string, repeated, tag = "5")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filenames: Vec<String>,
    #[prost(string, repeated, tag = "6")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shebang_interpreters: Vec<String>,
    #[prost(message, repeated, tag = "7")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ridges: Vec<RidgeVector>,
    #[prost(message, optional, tag = "8")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<LanguageProfile>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RidgeScoreCard {
    #[prost(enumeration = "RidgeKind", tag = "1")]
    #[serde(with = "serde_ridge_kind")]
    pub kind: i32,
    #[prost(string, tag = "2")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub custom_name: String,
    #[prost(float, tag = "3")]
    #[serde(default)]
    pub similarity: f32,
    #[prost(float, tag = "4")]
    #[serde(default)]
    pub observability: f32,
    #[prost(float, tag = "5")]
    #[serde(default)]
    pub weighted_contribution: f32,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignalFusionResult {
    #[prost(string, tag = "1")]
    pub language: String,
    #[prost(float, tag = "2")]
    #[serde(default)]
    pub belief: f32,
    #[prost(float, tag = "3")]
    #[serde(default)]
    pub plausibility: f32,
    #[prost(float, tag = "4")]
    #[serde(default)]
    pub conflict_k: f32,
    #[prost(float, tag = "5")]
    #[serde(default)]
    pub margin: f32,
    #[prost(uint32, tag = "6")]
    #[serde(default)]
    pub quorum_count: u32,
    #[prost(uint32, tag = "7")]
    #[serde(default)]
    pub active_ridges: u32,
    #[prost(bool, tag = "8")]
    #[serde(default, skip_serializing_if = "is_false")]
    pub abstained: bool,
    #[prost(string, tag = "9")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub runner_up_language: String,
    #[prost(float, tag = "10")]
    #[serde(default)]
    pub runner_up_score: f32,
    #[prost(message, repeated, tag = "11")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ridges: Vec<RidgeScoreCard>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FingerprintBundle {
    #[prost(uint32, tag = "1")]
    pub schema_version: u32,
    #[prost(message, repeated, tag = "2")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fingerprints: Vec<LanguageFingerprint>,
}

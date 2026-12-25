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

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Enumeration, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
#[repr(i32)]
pub enum SignalLayer {
    Unspecified = 0,
    Coarse = 1,
    Medium = 2,
    Fine = 3,
}

macro_rules! proto_enum_names {
    ($enum_ty:ident { $($variant:ident => $proto_name:literal),+ $(,)? }) => {
        impl $enum_ty {
            /// Canonical `.proto` / `.textproto` enum identifier.
            pub const fn as_str_name(&self) -> &'static str {
                match self {
                    $(Self::$variant => $proto_name,)+
                }
            }

            /// Parse a canonical `.proto` / `.textproto` enum identifier.
            pub fn from_str_name(value: &str) -> Option<Self> {
                match value {
                    $($proto_name => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

proto_enum_names!(RidgeKind {
    Unspecified => "RIDGE_KIND_UNSPECIFIED",
    BoundaryPrior => "RIDGE_KIND_BOUNDARY_PRIOR",
    LexicalKeywords => "RIDGE_KIND_LEXICAL_KEYWORDS",
    OperatorBigrams => "RIDGE_KIND_OPERATOR_BIGRAMS",
    StructuralGeometry => "RIDGE_KIND_STRUCTURAL_GEOMETRY",
    DeclarationSyntax => "RIDGE_KIND_DECLARATION_SYNTAX",
    ImportErrorIdioms => "RIDGE_KIND_IMPORT_ERROR_IDIOMS",
    Custom => "RIDGE_KIND_CUSTOM",
});

proto_enum_names!(CommentStyle {
    Unspecified => "COMMENT_STYLE_UNSPECIFIED",
    CStyle => "COMMENT_STYLE_C_STYLE",
    Hash => "COMMENT_STYLE_HASH",
    DoubleDash => "COMMENT_STYLE_DOUBLE_DASH",
    Xml => "COMMENT_STYLE_XML",
});

proto_enum_names!(StringDelimiterStyle {
    Unspecified => "STRING_DELIMITER_STYLE_UNSPECIFIED",
    DoubleAndSingle => "STRING_DELIMITER_STYLE_DOUBLE_AND_SINGLE",
    DoubleWithCharSingle => "STRING_DELIMITER_STYLE_DOUBLE_WITH_CHAR_SINGLE",
    TripleQuoted => "STRING_DELIMITER_STYLE_TRIPLE_QUOTED",
    BacktickRaw => "STRING_DELIMITER_STYLE_BACKTICK_RAW",
});

proto_enum_names!(BlockDelimiterStyle {
    Unspecified => "BLOCK_DELIMITER_STYLE_UNSPECIFIED",
    Braces => "BLOCK_DELIMITER_STYLE_BRACES",
    IndentColon => "BLOCK_DELIMITER_STYLE_INDENT_COLON",
    KeywordEnd => "BLOCK_DELIMITER_STYLE_KEYWORD_END",
    ShellFi => "BLOCK_DELIMITER_STYLE_SHELL_FI",
});

proto_enum_names!(ParamSyntaxStyle {
    Unspecified => "PARAM_SYNTAX_STYLE_UNSPECIFIED",
    NameColonType => "PARAM_SYNTAX_STYLE_NAME_COLON_TYPE",
    TypeName => "PARAM_SYNTAX_STYLE_TYPE_NAME",
    NameType => "PARAM_SYNTAX_STYLE_NAME_TYPE",
    Untyped => "PARAM_SYNTAX_STYLE_UNTYPED",
});

proto_enum_names!(SignalLayer {
    Unspecified => "SIGNAL_LAYER_UNSPECIFIED",
    Coarse => "SIGNAL_LAYER_COARSE",
    Medium => "SIGNAL_LAYER_MEDIUM",
    Fine => "SIGNAL_LAYER_FINE",
});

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
fp_enum_serde!(serde_signal_layer, SignalLayer);

mod serde_signal_layers {
    use super::SignalLayer;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(vals: &[i32], ser: S) -> Result<S::Ok, S::Error> {
        let mut variants = Vec::with_capacity(vals.len());
        for &v in vals {
            let variant = SignalLayer::try_from(v)
                .map_err(|_| serde::ser::Error::custom(format!("invalid enum value {v}")))?;
            variants.push(variant);
        }
        variants.serialize(ser)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<i32>, D::Error> {
        let variants = Vec::<SignalLayer>::deserialize(de)?;
        Ok(variants.into_iter().map(|v| v as i32).collect())
    }
}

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
pub struct TieBreakerRule {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(string, repeated, tag = "2")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub competitor_languages: Vec<String>,
    #[prost(string, repeated, tag = "3")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_patterns: Vec<String>,
    #[prost(string, repeated, tag = "4")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any_patterns: Vec<String>,
    #[prost(string, repeated, tag = "5")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forbidden_patterns: Vec<String>,
    #[prost(float, tag = "6")]
    #[serde(default)]
    pub boost: f32,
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
    #[prost(message, repeated, tag = "9")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tie_breakers: Vec<TieBreakerRule>,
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
    #[prost(enumeration = "SignalLayer", tag = "12")]
    #[serde(
        default,
        skip_serializing_if = "is_zero_i32",
        with = "serde_signal_layer"
    )]
    pub decided_layer: i32,
    #[prost(enumeration = "SignalLayer", repeated, tag = "13")]
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "serde_signal_layers"
    )]
    pub layers_executed: Vec<i32>,
    #[prost(string, repeated, tag = "14")]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_tie_breakers: Vec<String>,
    #[prost(string, tag = "15")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub coarse_candidate: String,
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

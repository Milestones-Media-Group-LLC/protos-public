//! Canonical `.textproto` encoding and decoding for `mmg.graph.v1.FingerprintBundle` and
//! `LanguageFingerprint`, matching `protoc --encode` / `protoc --decode` verbatim.

use crate::graph::v1::{
    BlockDelimiterStyle, CommentStyle, FingerprintBundle, LanguageFingerprint, LanguageProfile,
    ParamSyntaxStyle, RidgeFeature, RidgeKind, RidgeVector, StringDelimiterStyle, TieBreakerRule,
};
use crate::textproto::{
    format_string_literal, parse_textproto, write_scalar_field, write_string_field, TextProtoError,
    TextProtoMessage, TextProtoValue,
};
use std::fmt::Write as _;

trait ProtoEnumCodec: Sized {
    const PREFIX: &'static str;
    fn parse_canonical(name: &str) -> Option<Self>;
    fn parse_i32(raw: i32) -> Option<Self>;
    fn into_i32(self) -> i32;
}

macro_rules! impl_enum_codec {
    ($ty:ty, $prefix:literal) => {
        impl ProtoEnumCodec for $ty {
            const PREFIX: &'static str = $prefix;
            fn parse_canonical(name: &str) -> Option<Self> {
                Self::from_str_name(name)
            }
            fn parse_i32(raw: i32) -> Option<Self> {
                Self::try_from(raw).ok()
            }
            fn into_i32(self) -> i32 {
                self as i32
            }
        }
    };
}

impl_enum_codec!(RidgeKind, "RIDGE_KIND_");
impl_enum_codec!(CommentStyle, "COMMENT_STYLE_");
impl_enum_codec!(StringDelimiterStyle, "STRING_DELIMITER_STYLE_");
impl_enum_codec!(BlockDelimiterStyle, "BLOCK_DELIMITER_STYLE_");
impl_enum_codec!(ParamSyntaxStyle, "PARAM_SYNTAX_STYLE_");

fn decode_enum<E: ProtoEnumCodec>(
    val: &TextProtoValue,
    field: &str,
) -> Result<i32, TextProtoError> {
    let raw = val
        .as_ident()
        .ok_or_else(|| TextProtoError::new(1, 1, format!("field '{field}' expects enum")))?;
    if let Some(v) = E::parse_canonical(raw)
        .or_else(|| E::parse_canonical(&format!("{}{raw}", E::PREFIX)))
        .or_else(|| raw.parse::<i32>().ok().and_then(E::parse_i32))
    {
        return Ok(v.into_i32());
    }
    Err(TextProtoError::new(
        1,
        1,
        format!("unknown enum value '{raw}' for '{field}'"),
    ))
}

fn push_strings(
    val: &TextProtoValue,
    out: &mut Vec<String>,
    field: &str,
) -> Result<(), TextProtoError> {
    match val {
        TextProtoValue::String(s) => out.push(s.clone()),
        TextProtoValue::List(items) => {
            for item in items {
                let s = item.as_str().ok_or_else(|| {
                    TextProtoError::new(1, 1, format!("'{field}' expects string"))
                })?;
                out.push(s.to_string());
            }
        }
        _ => {
            return Err(TextProtoError::new(
                1,
                1,
                format!("'{field}' expects string"),
            ))
        }
    }
    Ok(())
}

fn req_str<'a>(val: &'a TextProtoValue, field: &str) -> Result<&'a str, TextProtoError> {
    val.as_str()
        .ok_or_else(|| TextProtoError::new(1, 1, format!("'{field}' must be string")))
}

fn req_f32(val: &TextProtoValue, field: &str) -> Result<f32, TextProtoError> {
    val.as_f32()
        .ok_or_else(|| TextProtoError::new(1, 1, format!("'{field}' must be float")))
}

fn req_msg<'a>(
    val: &'a TextProtoValue,
    field: &str,
) -> Result<&'a TextProtoMessage, TextProtoError> {
    val.as_message()
        .ok_or_else(|| TextProtoError::new(1, 1, format!("'{field}' must be message")))
}

fn decode_feature(msg: &TextProtoMessage) -> Result<RidgeFeature, TextProtoError> {
    let mut feat = RidgeFeature::default();
    for (k, v) in &msg.fields {
        match k.as_str() {
            "key" => feat.key = req_str(v, "feature.key")?.into(),
            "weight" => feat.weight = req_f32(v, "feature.weight")?,
            other => {
                return Err(TextProtoError::new(
                    1,
                    1,
                    format!("unknown RidgeFeature '{other}'"),
                ))
            }
        }
    }
    Ok(feat)
}

fn decode_ridge(msg: &TextProtoMessage) -> Result<RidgeVector, TextProtoError> {
    let mut ridge = RidgeVector::default();
    for (k, v) in &msg.fields {
        match k.as_str() {
            "kind" => ridge.kind = decode_enum::<RidgeKind>(v, "ridges.kind")?,
            "custom_name" => ridge.custom_name = req_str(v, "custom_name")?.into(),
            "precision_weight" => ridge.precision_weight = req_f32(v, "precision_weight")?,
            "features" => ridge
                .features
                .push(decode_feature(req_msg(v, "features")?)?),
            other => {
                return Err(TextProtoError::new(
                    1,
                    1,
                    format!("unknown RidgeVector '{other}'"),
                ))
            }
        }
    }
    Ok(ridge)
}

fn apply_profile_style(
    p: &mut LanguageProfile,
    key: &str,
    val: &TextProtoValue,
) -> Result<bool, TextProtoError> {
    match key {
        "comment_style" => p.comment_style = decode_enum::<CommentStyle>(val, key)?,
        "preprocessor_hash" => {
            p.preprocessor_hash = val
                .as_bool()
                .ok_or_else(|| TextProtoError::new(1, 1, "'preprocessor_hash' must be bool"))?;
        }
        "string_style" => p.string_style = decode_enum::<StringDelimiterStyle>(val, key)?,
        "block_style" => p.block_style = decode_enum::<BlockDelimiterStyle>(val, key)?,
        "param_style" => p.param_style = decode_enum::<ParamSyntaxStyle>(val, key)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn decode_profile(msg: &TextProtoMessage) -> Result<LanguageProfile, TextProtoError> {
    let mut p = LanguageProfile::default();
    for (k, v) in &msg.fields {
        if apply_profile_style(&mut p, k, v)? {
            continue;
        }
        match k.as_str() {
            "catch_keywords" => push_strings(v, &mut p.catch_keywords, k)?,
            "fn_keywords" => push_strings(v, &mut p.fn_keywords, k)?,
            "type_keywords" => push_strings(v, &mut p.type_keywords, k)?,
            "import_prefixes" => push_strings(v, &mut p.import_prefixes, k)?,
            other => {
                return Err(TextProtoError::new(
                    1,
                    1,
                    format!("unknown LanguageProfile '{other}'"),
                ));
            }
        }
    }
    Ok(p)
}

fn decode_tie_breaker(msg: &TextProtoMessage) -> Result<TieBreakerRule, TextProtoError> {
    let mut tb = TieBreakerRule::default();
    for (k, v) in &msg.fields {
        match k.as_str() {
            "id" => tb.id = req_str(v, "tie_breaker.id")?.into(),
            "competitor_languages" => push_strings(v, &mut tb.competitor_languages, k)?,
            "required_patterns" => push_strings(v, &mut tb.required_patterns, k)?,
            "any_patterns" => push_strings(v, &mut tb.any_patterns, k)?,
            "forbidden_patterns" => push_strings(v, &mut tb.forbidden_patterns, k)?,
            "boost" => tb.boost = req_f32(v, "tie_breaker.boost")?,
            other => {
                return Err(TextProtoError::new(
                    1,
                    1,
                    format!("unknown TieBreakerRule '{other}'"),
                ))
            }
        }
    }
    Ok(tb)
}

fn apply_fp_boundary(
    fp: &mut LanguageFingerprint,
    key: &str,
    val: &TextProtoValue,
) -> Result<bool, TextProtoError> {
    match key {
        "schema_version" => {
            fp.schema_version = val
                .as_u32()
                .ok_or_else(|| TextProtoError::new(1, 1, "'schema_version' must be uint32"))?;
        }
        "language" => fp.language = req_str(val, key)?.into(),
        "extensions" => push_strings(val, &mut fp.extensions, key)?,
        "ambiguous_extensions" => push_strings(val, &mut fp.ambiguous_extensions, key)?,
        "filenames" => push_strings(val, &mut fp.filenames, key)?,
        "shebang_interpreters" => push_strings(val, &mut fp.shebang_interpreters, key)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn decode_fingerprint(msg: &TextProtoMessage) -> Result<LanguageFingerprint, TextProtoError> {
    let mut fp = LanguageFingerprint::default();
    for (k, v) in &msg.fields {
        if apply_fp_boundary(&mut fp, k, v)? {
            continue;
        }
        match k.as_str() {
            "ridges" => fp.ridges.push(decode_ridge(req_msg(v, k)?)?),
            "profile" => fp.profile = Some(decode_profile(req_msg(v, k)?)?),
            "tie_breakers" => fp.tie_breakers.push(decode_tie_breaker(req_msg(v, k)?)?),
            other => {
                return Err(TextProtoError::new(
                    1,
                    1,
                    format!("unknown LanguageFingerprint '{other}'"),
                ));
            }
        }
    }
    Ok(fp)
}

fn write_string_list(out: &mut String, indent: usize, name: &str, items: &[String]) {
    for item in items {
        write_string_field(out, indent, name, item);
    }
}

fn format_profile(out: &mut String, indent: usize, p: &LanguageProfile) {
    let pad = " ".repeat(indent);
    let _ = writeln!(out, "{pad}profile {{");
    let inner = indent + 2;
    if let Some(v) = CommentStyle::try_from(p.comment_style)
        .ok()
        .filter(|&v| v != CommentStyle::Unspecified)
    {
        write_scalar_field(out, inner, "comment_style", v.as_str_name());
    }
    if p.preprocessor_hash {
        write_scalar_field(out, inner, "preprocessor_hash", "true");
    }
    if let Some(v) = StringDelimiterStyle::try_from(p.string_style)
        .ok()
        .filter(|&v| v != StringDelimiterStyle::Unspecified)
    {
        write_scalar_field(out, inner, "string_style", v.as_str_name());
    }
    if let Some(v) = BlockDelimiterStyle::try_from(p.block_style)
        .ok()
        .filter(|&v| v != BlockDelimiterStyle::Unspecified)
    {
        write_scalar_field(out, inner, "block_style", v.as_str_name());
    }
    if let Some(v) = ParamSyntaxStyle::try_from(p.param_style)
        .ok()
        .filter(|&v| v != ParamSyntaxStyle::Unspecified)
    {
        write_scalar_field(out, inner, "param_style", v.as_str_name());
    }
    write_string_list(out, inner, "catch_keywords", &p.catch_keywords);
    write_string_list(out, inner, "fn_keywords", &p.fn_keywords);
    write_string_list(out, inner, "type_keywords", &p.type_keywords);
    write_string_list(out, inner, "import_prefixes", &p.import_prefixes);
    let _ = writeln!(out, "{pad}}}");
}

fn format_ridge(out: &mut String, indent: usize, r: &RidgeVector) {
    let pad = " ".repeat(indent);
    let _ = writeln!(out, "{pad}ridges {{");
    let ri = indent + 2;
    if let Ok(k) = RidgeKind::try_from(r.kind) {
        write_scalar_field(out, ri, "kind", k.as_str_name());
    }
    if !r.custom_name.is_empty() {
        write_string_field(out, ri, "custom_name", &r.custom_name);
    }
    write_scalar_field(out, ri, "precision_weight", r.precision_weight);
    for f in &r.features {
        let _ = writeln!(
            out,
            "{}features {{ key: {} weight: {} }}",
            " ".repeat(ri),
            format_string_literal(&f.key),
            f.weight
        );
    }
    let _ = writeln!(out, "{pad}}}");
}

fn format_tie_breaker(out: &mut String, indent: usize, tb: &TieBreakerRule) {
    let pad = " ".repeat(indent);
    let _ = writeln!(out, "{pad}tie_breakers {{");
    let inner = indent + 2;
    write_string_field(out, inner, "id", &tb.id);
    write_string_list(out, inner, "competitor_languages", &tb.competitor_languages);
    write_string_list(out, inner, "required_patterns", &tb.required_patterns);
    write_string_list(out, inner, "any_patterns", &tb.any_patterns);
    write_string_list(out, inner, "forbidden_patterns", &tb.forbidden_patterns);
    write_scalar_field(out, inner, "boost", tb.boost);
    let _ = writeln!(out, "{pad}}}");
}

fn format_fingerprint_body(out: &mut String, inner: usize, fp: &LanguageFingerprint) {
    write_scalar_field(out, inner, "schema_version", fp.schema_version);
    write_string_field(out, inner, "language", &fp.language);
    write_string_list(out, inner, "extensions", &fp.extensions);
    write_string_list(out, inner, "ambiguous_extensions", &fp.ambiguous_extensions);
    write_string_list(out, inner, "filenames", &fp.filenames);
    write_string_list(out, inner, "shebang_interpreters", &fp.shebang_interpreters);
    for r in &fp.ridges {
        format_ridge(out, inner, r);
    }
    if let Some(prof) = &fp.profile {
        format_profile(out, inner, prof);
    }
    for tb in &fp.tie_breakers {
        format_tie_breaker(out, inner, tb);
    }
}

impl LanguageFingerprint {
    /// Parse a canonical `.textproto` `mmg.graph.v1.LanguageFingerprint`.
    pub fn from_textproto(input: &str) -> Result<Self, TextProtoError> {
        let msg = parse_textproto(input)?;
        decode_fingerprint(&msg)
    }

    /// Format this fingerprint as canonical `.textproto` accepted by `protoc --encode`.
    pub fn to_textproto(&self) -> String {
        let mut out = String::from(
            "# proto-file: mmg/graph/v1/fingerprint.proto\n# proto-message: mmg.graph.v1.LanguageFingerprint\n\n",
        );
        format_fingerprint_body(&mut out, 0, self);
        out
    }
}

impl FingerprintBundle {
    /// Parse a canonical Protobuf Text Format (`.textproto`) `mmg.graph.v1.FingerprintBundle`.
    pub fn from_textproto(input: &str) -> Result<Self, TextProtoError> {
        let msg = parse_textproto(input)?;
        let mut bundle = Self::default();
        for (k, v) in &msg.fields {
            match k.as_str() {
                "schema_version" => {
                    bundle.schema_version = v.as_u32().ok_or_else(|| {
                        TextProtoError::new(1, 1, "'schema_version' must be uint32")
                    })?;
                }
                "fingerprints" => {
                    bundle
                        .fingerprints
                        .push(decode_fingerprint(req_msg(v, k)?)?);
                }
                other => {
                    return Err(TextProtoError::new(
                        1,
                        1,
                        format!("unknown FingerprintBundle '{other}'"),
                    ));
                }
            }
        }
        Ok(bundle)
    }

    /// Format this bundle as canonical Protobuf Text Format (`.textproto`) accepted directly
    /// by `protoc --encode=mmg.graph.v1.FingerprintBundle`.
    pub fn to_textproto(&self) -> String {
        let mut out = String::from(
            "# proto-file: mmg/graph/v1/fingerprint.proto\n# proto-message: mmg.graph.v1.FingerprintBundle\n\n",
        );
        write_scalar_field(&mut out, 0, "schema_version", self.schema_version);
        for fp in &self.fingerprints {
            out.push_str("fingerprints {\n");
            format_fingerprint_body(&mut out, 2, fp);
            out.push_str("}\n");
        }
        out
    }
}

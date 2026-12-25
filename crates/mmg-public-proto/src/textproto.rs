//! Zero-`protoc`, `#![forbid(unsafe_code)]` Protobuf Text Format (`.textproto`) parser and
//! canonical formatter for `mmg-public-proto` contracts.

use std::fmt::{self, Write as _};

/// Error returned when lexing, parsing, or decoding a `.textproto` document fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextProtoError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl TextProtoError {
    pub fn new(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            column,
            message: message.into(),
        }
    }
}

impl fmt::Display for TextProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "textproto error at {}:{}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for TextProtoError {}

/// Parsed Protobuf Text Format message with ordered `(field_name, value)` entries.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextProtoMessage {
    pub fields: Vec<(String, TextProtoValue)>,
}

/// Scalar, enum identifier, nested message, or list value in a `.textproto` document.
#[derive(Debug, Clone, PartialEq)]
pub enum TextProtoValue {
    String(String),
    Number(String),
    Bool(bool),
    Ident(String),
    Message(TextProtoMessage),
    List(Vec<TextProtoValue>),
}

impl TextProtoValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> Option<u32> {
        match self {
            Self::Number(s) => s.parse::<u32>().ok(),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Number(s) => s.parse::<f32>().ok().filter(|v| v.is_finite()),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_ident(&self) -> Option<&str> {
        match self {
            Self::Ident(s) | Self::Number(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_message(&self) -> Option<&TextProtoMessage> {
        match self {
            Self::Message(m) => Some(m),
            _ => None,
        }
    }
}

/// Format a string as a canonical double-quoted `.textproto` literal.
pub fn format_string_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Append an indented string field (`name: "escaped"\n`) to `out`.
pub fn write_string_field(out: &mut String, indent: usize, name: &str, value: &str) {
    for _ in 0..indent {
        out.push(' ');
    }
    let _ = writeln!(out, "{name}: {}", format_string_literal(value));
}

/// Append an indented scalar or enum field (`name: value\n`) to `out`.
pub fn write_scalar_field(out: &mut String, indent: usize, name: &str, value: impl fmt::Display) {
    for _ in 0..indent {
        out.push(' ');
    }
    let _ = writeln!(out, "{name}: {value}");
}

/// Parse a Protobuf Text Format document into a [`TextProtoMessage`].
pub fn parse_textproto(input: &str) -> Result<TextProtoMessage, TextProtoError> {
    let mut p = Parser {
        src: input,
        bytes: input.as_bytes(),
        pos: 0,
        line: 1,
        col: 1,
    };
    let msg = p.parse_message(false)?;
    p.skip_ws_and_comments();
    if p.pos < p.bytes.len() {
        return Err(TextProtoError::new(
            p.line,
            p.col,
            "unexpected trailing token",
        ));
    }
    Ok(msg)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Parser<'a> {
    fn bump(&mut self) -> Option<u8> {
        let b = *self.bytes.get(self.pos)?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(b)
    }

    fn skip_ws_and_comments(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_whitespace() {
                self.bump();
            } else if b == b'#' {
                while let Some(c) = self.bump() {
                    if c == b'\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn parse_ident(&mut self) -> Result<String, TextProtoError> {
        let start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_alphanumeric() || b == b'_' {
                self.bump();
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(TextProtoError::new(
                self.line,
                self.col,
                "expected identifier",
            ));
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn parse_string_segment(&mut self) -> Result<String, TextProtoError> {
        let quote = self
            .bump()
            .ok_or_else(|| TextProtoError::new(self.line, self.col, "expected string literal"))?;
        let mut out = String::new();
        while let Some(b) = self.bump() {
            if b == quote {
                return Ok(out);
            }
            if b == b'\\' {
                out.push(self.parse_escape()?);
                continue;
            }
            if b == b'\n' {
                return Err(TextProtoError::new(
                    self.line,
                    self.col,
                    "unterminated string literal",
                ));
            }
            out.push(b as char);
        }
        Err(TextProtoError::new(
            self.line,
            self.col,
            "unterminated string literal",
        ))
    }

    fn parse_escape(&mut self) -> Result<char, TextProtoError> {
        match self.bump() {
            Some(b'n') => Ok('\n'),
            Some(b'r') => Ok('\r'),
            Some(b't') => Ok('\t'),
            Some(b'\\') => Ok('\\'),
            Some(b'"') => Ok('"'),
            Some(b'\'') => Ok('\''),
            Some(other) => Err(TextProtoError::new(
                self.line,
                self.col,
                format!("unsupported escape \\{}", other as char),
            )),
            None => Err(TextProtoError::new(
                self.line,
                self.col,
                "unterminated string escape",
            )),
        }
    }

    fn parse_string(&mut self) -> Result<String, TextProtoError> {
        let mut full = self.parse_string_segment()?;
        loop {
            self.skip_ws_and_comments();
            if matches!(self.bytes.get(self.pos).copied(), Some(b'"' | b'\'')) {
                full.push_str(&self.parse_string_segment()?);
            } else {
                break;
            }
        }
        Ok(full)
    }

    fn parse_number(&mut self) -> Result<String, TextProtoError> {
        let start = self.pos;
        if matches!(self.bytes.get(self.pos).copied(), Some(b'-' | b'+')) {
            self.bump();
        }
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-') {
                self.bump();
            } else {
                break;
            }
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn parse_list(&mut self) -> Result<TextProtoValue, TextProtoError> {
        self.bump();
        let mut items = Vec::new();
        loop {
            self.skip_ws_and_comments();
            if self.bytes.get(self.pos).copied() == Some(b']') {
                self.bump();
                return Ok(TextProtoValue::List(items));
            }
            items.push(self.parse_value()?);
            self.skip_ws_and_comments();
            if self.bytes.get(self.pos).copied() == Some(b',') {
                self.bump();
            } else if self.bytes.get(self.pos).copied() != Some(b']') {
                return Err(TextProtoError::new(
                    self.line,
                    self.col,
                    "expected ',' or ']' in list",
                ));
            }
        }
    }

    fn parse_ident_or_bool(&mut self) -> Result<TextProtoValue, TextProtoError> {
        let ident = self.parse_ident()?;
        Ok(match ident.as_str() {
            "true" => TextProtoValue::Bool(true),
            "false" => TextProtoValue::Bool(false),
            _ => TextProtoValue::Ident(ident),
        })
    }

    fn parse_value(&mut self) -> Result<TextProtoValue, TextProtoError> {
        self.skip_ws_and_comments();
        match self.bytes.get(self.pos).copied() {
            Some(b'"' | b'\'') => Ok(TextProtoValue::String(self.parse_string()?)),
            Some(b'{') => {
                self.bump();
                Ok(TextProtoValue::Message(self.parse_message(true)?))
            }
            Some(b'[') => self.parse_list(),
            Some(b) if b.is_ascii_digit() || matches!(b, b'-' | b'+') => {
                Ok(TextProtoValue::Number(self.parse_number()?))
            }
            Some(b) if b.is_ascii_alphabetic() || b == b'_' => self.parse_ident_or_bool(),
            _ => Err(TextProtoError::new(self.line, self.col, "expected value")),
        }
    }

    fn parse_message(&mut self, delimited: bool) -> Result<TextProtoMessage, TextProtoError> {
        let mut msg = TextProtoMessage::default();
        loop {
            self.skip_ws_and_comments();
            let cur = self.bytes.get(self.pos).copied();
            if delimited && cur == Some(b'}') {
                self.bump();
                return Ok(msg);
            }
            if !delimited && cur.is_none() {
                return Ok(msg);
            }
            let name = self.parse_ident()?;
            self.skip_ws_and_comments();
            let val = match self.bytes.get(self.pos).copied() {
                Some(b':') => {
                    self.bump();
                    self.parse_value()?
                }
                Some(b'{') => {
                    self.bump();
                    TextProtoValue::Message(self.parse_message(true)?)
                }
                _ => {
                    return Err(TextProtoError::new(
                        self.line,
                        self.col,
                        format!("expected ':' or '{{' after field '{name}'"),
                    ));
                }
            };
            msg.fields.push((name, val));
            self.skip_ws_and_comments();
            if matches!(self.bytes.get(self.pos).copied(), Some(b',' | b';')) {
                self.bump();
            }
        }
    }
}

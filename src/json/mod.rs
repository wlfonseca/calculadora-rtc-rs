//! Minimal JSON reader and writer with no dependencies and no floating point.
//!
//! * The reader keeps object field order and keeps numbers as their original text.
//! * The compact writer reproduces what Jackson writes for the service responses:
//!   no whitespace, `"` `\` and control characters escaped, `/` and non-ASCII left alone,
//!   numbers exactly as stored (`Json::dec` stores `Decimal::to_string()`, Java's `toString()`).
//! * `to_string_indented` (2 or 4 spaces, `"k": v`) exists only to round-trip the hand-written request fixtures.

mod parse;
mod write;

use crate::decimal::Decimal;

pub use parse::{parse, JsonError};

/// Maximum nesting of arrays/objects accepted by the reader.
pub const MAX_DEPTH: usize = 512;

/// A JSON value. `Num` holds the original number text.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

/// What an object builder does with absent (`None`) optional fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NullMode {
    /// Jackson `NON_NULL`: the field does not appear.
    Omit,
    /// The field appears as `null`.
    Write,
}

/// Builds an object field by field, honouring the chosen null mode.
pub struct ObjBuilder {
    fields: Vec<(String, Json)>,
    mode: NullMode,
}

impl ObjBuilder {
    pub fn new(mode: NullMode) -> ObjBuilder {
        ObjBuilder { fields: Vec::new(), mode }
    }

    /// Adds a field that is always present.
    pub fn put(mut self, key: &str, v: Json) -> ObjBuilder {
        self.fields.push((key.to_string(), v));
        self
    }

    /// Adds a field that is omitted or written as `null` when `None`, per the null mode.
    pub fn opt(self, key: &str, v: Option<Json>) -> ObjBuilder {
        match v {
            Some(v) => self.put(key, v),
            None if self.mode == NullMode::Write => self.put(key, Json::Null),
            None => self,
        }
    }

    pub fn build(self) -> Json {
        Json::Obj(self.fields)
    }
}

impl Json {
    /// Object builder that omits `None` fields.
    pub fn obj() -> ObjBuilder {
        ObjBuilder::new(NullMode::Omit)
    }

    /// Object builder with an explicit null mode.
    pub fn obj_with(mode: NullMode) -> ObjBuilder {
        ObjBuilder::new(mode)
    }

    pub fn str(s: &str) -> Json {
        Json::Str(s.to_string())
    }

    /// Integer as number text.
    pub fn int(v: i64) -> Json {
        Json::Num(v.to_string())
    }

    /// Decimal as Java's `BigDecimal.toString()` text (scientific notation when Java uses it).
    pub fn dec(d: &Decimal) -> Json {
        Json::Num(d.to_string())
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The original number text.
    pub fn as_num_text(&self) -> Option<&str> {
        match self {
            Json::Num(s) => Some(s),
            _ => None,
        }
    }

    /// Number converted to `Decimal` (keeps scale: `0.10` has scale 2). `None` if not a number.
    pub fn as_decimal(&self) -> Option<Decimal> {
        match self {
            Json::Num(s) => Decimal::parse(s).ok(),
            _ => None,
        }
    }

    /// Number as `i64`, only when the text is a plain integer (no fraction or exponent).
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(s) => s.parse::<i64>().ok(),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_obj(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(o) => Some(o),
            _ => None,
        }
    }

    /// First field with this name (duplicates are kept in the object, the first wins here).
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Compact serialization (what Jackson writes for the responses).
    pub fn to_string_compact(&self) -> String {
        let mut out = String::new();
        write::compact(self, &mut out);
        out
    }

    /// Appends the compact serialization to `out`.
    pub fn write_compact(&self, out: &mut String) {
        write::compact(self, out);
    }

    /// Indented serialization (2 spaces, `"key": value`), for the request fixtures.
    pub fn to_string_pretty(&self) -> String {
        self.to_string_indented(2)
    }

    /// Indented serialization with `width` spaces per level (`"key": value`, empty containers as `[]`/`{}`).
    pub fn to_string_indented(&self, width: usize) -> String {
        let mut out = String::new();
        write::pretty(self, &mut out, 0, width);
        out
    }
}

#[cfg(test)]
mod tests;

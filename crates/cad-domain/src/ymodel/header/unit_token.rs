#![allow(unused_imports, unused_macros)]
use super::*;

/// The token a [`Unit`] is written as.
pub fn unit_token(unit: &Unit) -> &'static str {
    match unit {
        Unit::DrawingUnits => "drawing",
        Unit::Millimeter => "mm",
        Unit::Centimeter => "cm",
        Unit::Meter => "m",
        Unit::Inch => "in",
        Unit::Foot => "ft",
    }
}
/// The [`Unit`] a token names, or the token that was not understood.
pub fn unit_from_token(token: &str) -> Result<Unit, HeaderError> {
    match token {
        "drawing" => Ok(Unit::DrawingUnits),
        "mm" => Ok(Unit::Millimeter),
        "cm" => Ok(Unit::Centimeter),
        "m" => Ok(Unit::Meter),
        "in" => Ok(Unit::Inch),
        "ft" => Ok(Unit::Foot),
        other => Err(HeaderError::UnknownUnit(other.to_string())),
    }
}
/// A header (or counter) codec failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderError {
    /// A nested value failed the shared numeric codec.
    Json(JsonError),
    /// A field that must be a non-negative integer is not one.
    NotAnInteger {
        /// Field being decoded.
        field: &'static str,
    },
    /// A counter is outside `1 ..= MAX_SEQ + 1`.
    CounterOutOfRange {
        /// Counter name as written in `document.json`.
        counter: &'static str,
        /// The offending value.
        value: u128,
    },
    /// The counter is exhausted (or was `0`): no sequence can be minted.
    CannotMint {
        /// Identifier family.
        kind: IdKind,
        /// The counter that refused.
        counter: u128,
    },
    /// The family has no per-document counter (Model, SubCategory, …).
    NotAllocated(IdKind),
    /// `units.source`/`units.display` is not one of the six tokens.
    UnknownUnit(String),
    /// `identity.kind` is not `temporary` or `sha256`.
    UnknownIdentityKind(String),
    /// `identity.value` is not 64 lowercase hex digits.
    BadSha256(String),
    /// A decimal-string integer is not a plain base-10 `u128`.
    BadDecimal {
        /// Field being decoded.
        field: &'static str,
        /// The offending text.
        text: String,
    },
    /// A field is present but has the wrong JSON shape.
    InvalidField {
        /// Field being decoded.
        field: &'static str,
        /// What was expected.
        detail: String,
    },
}
impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HeaderError::Json(error) => write!(f, "{error}"),
            HeaderError::NotAnInteger { field } => {
                write!(f, "{field}: expected a non-negative integer")
            }
            HeaderError::CounterOutOfRange { counter, value } => write!(
                f,
                "{counter}: counter {value} is outside 1..={COUNTER_CEILING}"
            ),
            HeaderError::CannotMint { kind, counter } => write!(
                f,
                "cannot mint a {:?} id: counter {counter} is outside 1..={MAX_SEQ}",
                kind
            ),
            HeaderError::NotAllocated(kind) => {
                write!(f, "{kind:?} ids are derived, not allocated")
            }
            HeaderError::UnknownUnit(token) => {
                write!(
                    f,
                    "unknown unit {token:?} (expected drawing, mm, m, in or ft)"
                )
            }
            HeaderError::UnknownIdentityKind(kind) => {
                write!(f, "unknown document identity kind {kind:?}")
            }
            HeaderError::BadSha256(text) => write!(
                f,
                "document identity {text:?} is not 64 lowercase hexadecimal digits"
            ),
            HeaderError::BadDecimal { field, text } => {
                write!(f, "{field}: {text:?} is not a decimal u128")
            }
            HeaderError::InvalidField { field, detail } => {
                write!(f, "{field}: {detail}")
            }
        }
    }
}
impl std::error::Error for HeaderError {}
impl From<JsonError> for HeaderError {
    fn from(error: JsonError) -> Self {
        HeaderError::Json(error)
    }
}
pub(crate) fn counter_value(value: u128) -> Value {
    // `COUNTER_CEILING` is 2^45, so the cast cannot truncate.
    Value::Number(Number::from(value as u64))
}
pub(crate) fn unit_to_value(unit: &Unit) -> Value {
    Value::String(unit_token(unit).to_string())
}
pub(crate) fn unit_from_value(value: &Value) -> Result<Unit, HeaderError> {
    match value {
        Value::String(token) => unit_from_token(token),
        _ => Err(HeaderError::Json(JsonError::WrongType {
            field: "units",
            expected: "a unit token string",
        })),
    }
}
pub(crate) fn database_from_value(value: &Value) -> Result<DatabaseId, HeaderError> {
    match value {
        Value::String(text) => Ok(DatabaseId(parse_u128("database", text)?)),
        _ => Err(HeaderError::Json(JsonError::WrongType {
            field: "database",
            expected: "a decimal string",
        })),
    }
}
pub(crate) fn strings_from_value(value: &Value) -> Result<Vec<String>, HeaderError> {
    let Value::Array(items) = value else {
        return Err(HeaderError::Json(JsonError::WrongType {
            field: "resource_keys",
            expected: "an array of strings",
        }));
    };
    items
        .iter()
        .map(|item| match item {
            Value::String(text) => Ok(text.clone()),
            _ => Err(HeaderError::Json(JsonError::WrongType {
                field: "resource_keys",
                expected: "an array of strings",
            })),
        })
        .collect()
}
pub(crate) fn parse_u128(field: &'static str, text: &str) -> Result<u128, HeaderError> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(HeaderError::BadDecimal {
            field,
            text: text.to_string(),
        });
    }
    text.parse::<u128>().map_err(|_| HeaderError::BadDecimal {
        field,
        text: text.to_string(),
    })
}
pub(crate) fn hex_lower(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    out
}
/// Read exactly 64 lowercase hex digits into a 32-byte array.
pub(crate) fn parse_hex(text: &str) -> Result<[u8; 32], HeaderError> {
    let bad = || HeaderError::BadSha256(text.to_string());
    if text.len() != 64 {
        return Err(bad());
    }
    let mut out = [0u8; 32];
    let chunks: &[[u8; 2]] = match text.as_bytes().as_chunks::<2>() {
        (chunks, []) => chunks,
        _ => return Err(bad()),
    };
    for (index, chunk) in chunks.iter().enumerate() {
        let mut byte = 0u8;
        for digit in chunk {
            let value = match digit {
                b'0'..=b'9' => digit - b'0',
                b'a'..=b'f' => digit - b'a' + 10,
                // Uppercase is refused: the writer emits lowercase, and one
                // canonical spelling keeps the saved bytes byte-stable.
                _ => return Err(bad()),
            };
            byte = (byte << 4) | value;
        }
        out[index] = byte;
    }
    Ok(out)
}

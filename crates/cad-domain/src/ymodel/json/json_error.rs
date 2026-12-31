#![allow(unused_imports, unused_macros)]
use super::*;

/// A numeric-codec failure.
///
/// Every variant names the field and the expected shape so a refused document
/// says which entry and which value were wrong; none of them carries a
/// recovery default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonError {
    /// A value that is neither a JSON number nor the `$f64` escape object.
    NotANumber,
    /// The `$f64` escape string is not one of `nan` / `inf` / `-inf`.
    UnknownEscape(String),
    /// An object used as a number has a key other than `$f64` (or more than one
    /// key). The payload lists what was found, sorted.
    UnknownEscapeKey(String),
    /// `$f64` maps to something that is not a string.
    EscapeNotAString,
    /// A value that had to be a JSON object is not one.
    ExpectedObject {
        /// Field being decoded.
        field: &'static str,
    },
    /// A required field is absent.
    MissingField {
        /// Field being decoded.
        field: &'static str,
    },
    /// An object carries a key this codec does not model. Phase 1 refuses it:
    /// the writer re-serializes whole entries and cannot preserve fields it does
    /// not model (ADR-0037 D11).
    UnknownField {
        /// Object being decoded.
        field: &'static str,
        /// The first unexpected key, in sorted order.
        found: String,
    },
    /// A value has the wrong JSON type.
    WrongType {
        /// Field being decoded.
        field: &'static str,
        /// The expected shape, for diagnostics.
        expected: &'static str,
    },
}
impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::NotANumber => write!(f, "expected a JSON number or the $f64 escape"),
            JsonError::UnknownEscape(tag) => {
                write!(f, "unknown $f64 escape {tag:?} (expected nan, inf or -inf)")
            }
            JsonError::UnknownEscapeKey(keys) => write!(
                f,
                "a number escape must be the single key \"$f64\"; found object keys [{keys}]"
            ),
            JsonError::EscapeNotAString => write!(f, "\"$f64\" must map to a string"),
            JsonError::ExpectedObject { field } => {
                write!(f, "{field}: expected a JSON object")
            }
            JsonError::MissingField { field } => write!(f, "{field}: required field is missing"),
            JsonError::UnknownField { field, found } => write!(
                f,
                "{field}: unknown field {found:?} (this writer cannot preserve it)"
            ),
            JsonError::WrongType { field, expected } => {
                write!(f, "{field}: expected {expected}")
            }
        }
    }
}
impl std::error::Error for JsonError {}
/// Encode a finite `f64` as a JSON number, or a non-finite one as the `$f64`
/// escape.
pub fn encode_f64(value: f64) -> Value {
    match Number::from_f64(value) {
        Some(number) => Value::Number(number),
        None => {
            let tag = if value.is_nan() {
                "nan"
            } else if value > 0.0 {
                "inf"
            } else {
                "-inf"
            };
            let mut map = Map::new();
            map.insert("$f64".to_string(), Value::String(tag.to_string()));
            Value::Object(map)
        }
    }
}
/// Decode a value written by [`encode_f64`].
///
/// A JSON number decodes to `f64`. The escape object must be exactly
/// `{"$f64": "nan" | "inf" | "-inf"}`; everything else is refused, including an
/// unknown escape string and an object with another key.
pub fn decode_f64(value: &Value) -> Result<f64, JsonError> {
    if let Some(number) = value.as_f64() {
        return Ok(number);
    }
    let Value::Object(map) = value else {
        return Err(JsonError::NotANumber);
    };
    if map.len() != 1 {
        return Err(JsonError::UnknownEscapeKey(joined_keys(map)));
    }
    match map.get("$f64") {
        Some(Value::String(tag)) => match tag.as_str() {
            "nan" => Ok(f64::NAN),
            "inf" => Ok(f64::INFINITY),
            "-inf" => Ok(f64::NEG_INFINITY),
            other => Err(JsonError::UnknownEscape(other.to_string())),
        },
        Some(_) => Err(JsonError::EscapeNotAString),
        None => Err(JsonError::UnknownEscapeKey(joined_keys(map))),
    }
}
/// Encode a point as `{"x": …, "y": …, "z": …}`.
pub fn encode_point3(point: Point3) -> Value {
    let mut map = Map::new();
    map.insert("x".to_string(), encode_f64(point.x));
    map.insert("y".to_string(), encode_f64(point.y));
    map.insert("z".to_string(), encode_f64(point.z));
    Value::Object(map)
}
/// Decode a point written by [`encode_point3`].
///
/// The object must carry exactly `x`, `y` and `z`; a missing component and an
/// extra key are both errors.
pub fn decode_point3(value: &Value) -> Result<Point3, JsonError> {
    let Value::Object(map) = value else {
        return Err(JsonError::ExpectedObject { field: "point3" });
    };
    let mut map = map.clone();
    let x = take(map.remove("x"), "point3.x")?;
    let y = take(map.remove("y"), "point3.y")?;
    let z = take(map.remove("z"), "point3.z")?;
    finish_map(&map, "point3")?;
    Ok(Point3 { x, y, z })
}
/// Encode a two-component vector as a JSON array `[a, b]`.
pub fn encode_f64x2(value: [f64; 2]) -> Value {
    Value::Array(vec![encode_f64(value[0]), encode_f64(value[1])])
}
/// Decode a two-component vector written by [`encode_f64x2`].
pub fn decode_f64x2(value: &Value) -> Result<[f64; 2], JsonError> {
    let Value::Array(items) = value else {
        return Err(JsonError::WrongType {
            field: "f64x2",
            expected: "an array of two numbers",
        });
    };
    if items.len() != 2 {
        return Err(JsonError::WrongType {
            field: "f64x2",
            expected: "an array of two numbers",
        });
    }
    Ok([decode_f64(&items[0])?, decode_f64(&items[1])?])
}
/// Encode an optional scalar: `null` for `None`, the number codec otherwise.
pub fn encode_opt_f64(value: Option<f64>) -> Value {
    value.map_or(Value::Null, encode_f64)
}
/// Decode an optional scalar written by [`encode_opt_f64`].
pub fn decode_opt_f64(value: &Value) -> Result<Option<f64>, JsonError> {
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(decode_f64(value)?))
}
/// Encode an optional point: `null` for `None`, the point codec otherwise.
pub fn encode_opt_point3(value: Option<Point3>) -> Value {
    value.map_or(Value::Null, encode_point3)
}
/// Decode an optional point written by [`encode_opt_point3`].
pub fn decode_opt_point3(value: &Value) -> Result<Option<Point3>, JsonError> {
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(decode_point3(value)?))
}
pub(crate) fn take(value: Option<Value>, field: &'static str) -> Result<f64, JsonError> {
    match value {
        // The inner error already names the offending value (an unknown escape
        // string, a wrong key set); only the "key absent" case needs the path.
        Some(value) => decode_f64(&value),
        None => Err(JsonError::MissingField { field }),
    }
}
pub(crate) fn joined_keys(map: &Map<String, Value>) -> String {
    map.keys().cloned().collect::<Vec<_>>().join(", ")
}
pub(crate) fn finish_map(map: &Map<String, Value>, field: &'static str) -> Result<(), JsonError> {
    match map.keys().next() {
        Some(key) => Err(JsonError::UnknownField {
            field,
            found: key.clone(),
        }),
        None => Ok(()),
    }
}
/// A strict reader for one JSON object.
///
/// Fields are *taken* by name: a required field that is absent is
/// [`JsonError::MissingField`], and [`ObjectReader::finish`] refuses the object
/// if anything is left over. That is the whole "unknown fields are refused"
/// rule of ADR-0037 D11 — the writer re-serializes whole entries, so a field it
/// does not model would be dropped on the next save.
///
/// The reader is generic over the value types: [`json`](self) supplies the
/// numeric codecs, `ymodel::payload` extends it with the geometry-shaped takes.
pub(crate) struct ObjectReader {
    map: Map<String, Value>,
    context: &'static str,
}
impl ObjectReader {
    /// Start reading `value`, which must be a JSON object.
    pub(crate) fn new(value: &Value, context: &'static str) -> Result<Self, JsonError> {
        match value {
            Value::Object(map) => Ok(ObjectReader {
                map: map.clone(),
                context,
            }),
            _ => Err(JsonError::ExpectedObject { field: context }),
        }
    }

    /// Read the `class` discriminator without consuming it.
    pub(crate) fn class(&self) -> Result<&str, JsonError> {
        match self.map.get("class") {
            Some(Value::String(class)) => Ok(class),
            Some(_) => Err(JsonError::WrongType {
                field: "class",
                expected: "a string",
            }),
            None => Err(JsonError::MissingField { field: "class" }),
        }
    }

    /// Remove a field's raw value if present, leaving the rest for [`Self::finish`].
    pub(crate) fn opt_value(&mut self, field: &'static str) -> Option<Value> {
        self.map.remove(field)
    }

    /// Take a required field's raw value, leaving the rest for [`Self::finish`].
    pub(crate) fn take(&mut self, field: &'static str) -> Result<Value, JsonError> {
        self.map
            .remove(field)
            .ok_or(JsonError::MissingField { field })
    }

    /// Refuse the object if any field was not taken.
    pub(crate) fn finish(self) -> Result<(), JsonError> {
        finish_map(&self.map, self.context)
    }

    /// A required scalar.
    pub(crate) fn f64(&mut self, field: &'static str) -> Result<f64, JsonError> {
        decode_f64(&self.take(field)?)
    }

    /// A scalar that is `null` or a number.
    ///
    /// The key itself is required: a payload object always writes every
    /// descriptor field (`null` for `None`), so an absent key means the entry
    /// was not produced by this writer.
    pub(crate) fn opt_f64(&mut self, field: &'static str) -> Result<Option<f64>, JsonError> {
        decode_opt_f64(&self.take(field)?)
    }

    /// A required point.
    pub(crate) fn point3(&mut self, field: &'static str) -> Result<Point3, JsonError> {
        decode_point3(&self.take(field)?)
    }

    /// A point that is `null` or an object (the key is required; see
    /// [`Self::opt_f64`]).
    pub(crate) fn opt_point3(&mut self, field: &'static str) -> Result<Option<Point3>, JsonError> {
        decode_opt_point3(&self.take(field)?)
    }

    /// A boolean whose **key may be absent** (absent → `false`).
    ///
    /// This is the documented absent-means-`false` exception for
    /// `cad:Text.mirrored` (minor 15) and the attribute text generation flags
    /// (`backwards`/`upside_down`, minor 68): an older payload has no key at all,
    /// and the writer omits it when the flag is false so an ordinary document
    /// keeps the older minor. Any present non-boolean value is still an error.
    pub(crate) fn boolean_if_present(&mut self, field: &'static str) -> Result<bool, JsonError> {
        match self.map.remove(field) {
            None => Ok(false),
            Some(Value::Bool(value)) => Ok(value),
            Some(_) => Err(JsonError::WrongType {
                field,
                expected: "a boolean",
            }),
        }
    }

    /// A required two-component vector.
    pub(crate) fn f64x2(&mut self, field: &'static str) -> Result<[f64; 2], JsonError> {
        decode_f64x2(&self.take(field)?)
    }

    /// A two-number-array list whose **key may be absent** (absent → empty).
    ///
    /// This is not a general relaxation: the format writes every descriptor
    /// field, so an absent key normally means the entry was not produced by this
    /// writer. ADR-0038 D4 makes exactly two `cad:Mesh` fields (`uvs`,
    /// `texture`) optional so a minor-2 archive stays readable, and ADR-0039 D2
    /// adds the third (`pbr`, absent → `None`); those takes are their only
    /// callers. Keep it that way — the payload tests pin a missing `vertices` as
    /// an error to stop the exception spreading.
    pub(crate) fn vec_f64x2_if_present(
        &mut self,
        field: &'static str,
    ) -> Result<Vec<[f64; 2]>, JsonError> {
        if self.map.contains_key(field) {
            self.vec_f64x2(field)
        } else {
            Ok(Vec::new())
        }
    }

    /// A `string-or-null` field whose **key may also be absent** (absent → `None`).
    ///
    /// The second use of the ADR-0038 D4 exception; see
    /// [`Self::vec_f64x2_if_present`]. A present key still goes through the
    /// strict [`Self::opt_string`] type check.
    pub(crate) fn string_if_present(
        &mut self,
        field: &'static str,
    ) -> Result<Option<String>, JsonError> {
        if self.map.contains_key(field) {
            self.opt_string(field)
        } else {
            Ok(None)
        }
    }

    /// An integer whose **key may be absent** (absent → `default`).
    ///
    /// Used for the minor-126 additions to a `cad:Dimension`'s sparse
    /// `style.text_format` object (`tolerance_vertical`/`fraction_format`): a
    /// minor-123..=125 text-format object was written before those keys
    /// existed, and the sparse writer omits each key at its default. A present
    /// non-integer value is still refused, and the older required fields of the
    /// object stay mandatory.
    pub(crate) fn i16_if_present(
        &mut self,
        field: &'static str,
        default: i16,
    ) -> Result<i16, JsonError> {
        match self.map.remove(field) {
            None => Ok(default),
            Some(value) => {
                let raw = value.as_i64().ok_or(JsonError::WrongType {
                    field,
                    expected: "an integer",
                })?;
                i16::try_from(raw).map_err(|_| JsonError::WrongType {
                    field,
                    expected: "an i16",
                })
            }
        }
    }

    /// A raw nested value whose **key may be absent** (`None` only when absent).
    ///
    /// The third use of the ADR-0038 D4 exception, extended by ADR-0039 D2 for
    /// `cad:Mesh.pbr`: a minor-3 archive has no `pbr` key at all. The caller
    /// still distinguishes a present `null` from a present object and applies its
    /// own strict shape check, so this take only decides "was the key written?".
    pub(crate) fn raw_if_present(&mut self, field: &'static str) -> Option<Value> {
        self.map.remove(field)
    }
}

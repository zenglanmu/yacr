#![allow(unused_imports, unused_macros)]
use super::*;

impl ObjectReader {
    /// Start reading an element payload: the `class` discriminator is consumed
    /// here, so a field loop only sees the descriptor's fields.
    ///
    /// [`decode`] has already validated that the key exists and is a string.
    pub(crate) fn payload(value: &Value, context: &'static str) -> Result<Self, JsonError> {
        let mut reader = ObjectReader::new(value, context)?;
        let _ = reader.take("class")?;
        Ok(reader)
    }

    pub(crate) fn u32(&mut self, field: &'static str) -> Result<u32, JsonError> {
        let value = self.take(field)?;
        let raw = value.as_u64().ok_or(JsonError::WrongType {
            field,
            expected: "a non-negative integer",
        })?;
        u32::try_from(raw).map_err(|_| JsonError::WrongType {
            field,
            expected: "a u32",
        })
    }

    pub(crate) fn u64(&mut self, field: &'static str) -> Result<u64, JsonError> {
        let value = self.take(field)?;
        value.as_u64().ok_or(JsonError::WrongType {
            field,
            expected: "a non-negative integer",
        })
    }

    pub(crate) fn usize(&mut self, field: &'static str) -> Result<usize, JsonError> {
        let value = self.take(field)?;
        let raw = value.as_u64().ok_or(JsonError::WrongType {
            field,
            expected: "a non-negative integer",
        })?;
        usize::try_from(raw).map_err(|_| JsonError::WrongType {
            field,
            expected: "a usize",
        })
    }

    pub(crate) fn u8(&mut self, field: &'static str) -> Result<u8, JsonError> {
        let value = self.take(field)?;
        let raw = value.as_u64().ok_or(JsonError::WrongType {
            field,
            expected: "a byte",
        })?;
        u8::try_from(raw).map_err(|_| JsonError::WrongType {
            field,
            expected: "a byte",
        })
    }

    pub(crate) fn i16(&mut self, field: &'static str) -> Result<i16, JsonError> {
        let value = self.take(field)?;
        let raw = value.as_i64().ok_or(JsonError::WrongType {
            field,
            expected: "an integer",
        })?;
        i16::try_from(raw).map_err(|_| JsonError::WrongType {
            field,
            expected: "an i16",
        })
    }

    pub(crate) fn i32(&mut self, field: &'static str) -> Result<i32, JsonError> {
        let value = self.take(field)?;
        let raw = value.as_i64().ok_or(JsonError::WrongType {
            field,
            expected: "an integer",
        })?;
        i32::try_from(raw).map_err(|_| JsonError::WrongType {
            field,
            expected: "an i32",
        })
    }

    /// An integer that is `null` or a number.
    pub(crate) fn opt_i32(&mut self, field: &'static str) -> Result<Option<i32>, JsonError> {
        let value = self.take(field)?;
        if value.is_null() {
            return Ok(None);
        }
        let raw = value.as_i64().ok_or(JsonError::WrongType {
            field,
            expected: "an integer or null",
        })?;
        i32::try_from(raw)
            .map(Some)
            .map_err(|_| JsonError::WrongType {
                field,
                expected: "an i32 or null",
            })
    }

    /// A `u16` that is `null` or a number.
    pub(crate) fn opt_u16(&mut self, field: &'static str) -> Result<Option<u16>, JsonError> {
        let value = self.take(field)?;
        if value.is_null() {
            return Ok(None);
        }
        let raw = value.as_u64().ok_or(JsonError::WrongType {
            field,
            expected: "a non-negative integer or null",
        })?;
        u16::try_from(raw)
            .map(Some)
            .map_err(|_| JsonError::WrongType {
                field,
                expected: "a u16 or null",
            })
    }

    /// A `u64` that is `null` or a number.
    pub(crate) fn opt_u64(&mut self, field: &'static str) -> Result<Option<u64>, JsonError> {
        let value = self.take(field)?;
        if value.is_null() {
            return Ok(None);
        }
        value.as_u64().map(Some).ok_or(JsonError::WrongType {
            field,
            expected: "a non-negative integer or null",
        })
    }

    pub(crate) fn bool(&mut self, field: &'static str) -> Result<bool, JsonError> {
        let value = self.take(field)?;
        value.as_bool().ok_or(JsonError::WrongType {
            field,
            expected: "a boolean",
        })
    }

    pub(crate) fn string(&mut self, field: &'static str) -> Result<String, JsonError> {
        let value = self.take(field)?;
        match value {
            Value::String(text) => Ok(text),
            _ => Err(JsonError::WrongType {
                field,
                expected: "a string",
            }),
        }
    }

    /// A string that is `null` or a value.
    pub(crate) fn opt_string(&mut self, field: &'static str) -> Result<Option<String>, JsonError> {
        let value = self.take(field)?;
        match value {
            Value::Null => Ok(None),
            Value::String(text) => Ok(Some(text)),
            _ => Err(JsonError::WrongType {
                field,
                expected: "a string or null",
            }),
        }
    }

    pub(crate) fn vec_string(&mut self, field: &'static str) -> Result<Vec<String>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of strings")?;
        items
            .iter()
            .map(|item| match item {
                Value::String(text) => Ok(text.clone()),
                _ => Err(JsonError::WrongType {
                    field,
                    expected: "an array of strings",
                }),
            })
            .collect()
    }

    pub(crate) fn vec_point3(
        &mut self,
        field: &'static str,
    ) -> Result<Vec<crate::Point3>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of points")?.to_vec();
        items.iter().map(json::decode_point3).collect()
    }

    pub(crate) fn vec_f64(&mut self, field: &'static str) -> Result<Vec<f64>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of numbers")?.to_vec();
        items.iter().map(json::decode_f64).collect()
    }

    pub(crate) fn vec_f64x2(&mut self, field: &'static str) -> Result<Vec<[f64; 2]>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of two-number arrays")?.to_vec();
        items.iter().map(json::decode_f64x2).collect()
    }

    pub(crate) fn vec_f64x3(&mut self, field: &'static str) -> Result<Vec<[f64; 3]>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of three-number arrays")?.to_vec();
        items
            .iter()
            .map(|item| {
                let values = as_array(item, field, "a three-number array")?;
                if values.len() != 3 {
                    return Err(JsonError::WrongType {
                        field,
                        expected: "a three-number array",
                    });
                }
                Ok([
                    json::decode_f64(&values[0])?,
                    json::decode_f64(&values[1])?,
                    json::decode_f64(&values[2])?,
                ])
            })
            .collect()
    }

    pub(crate) fn vec_u32x3(&mut self, field: &'static str) -> Result<Vec<[u32; 3]>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of triangle index triples")?.to_vec();
        items
            .iter()
            .map(|item| {
                let values = as_array(item, field, "a three-index array")?;
                if values.len() != 3 {
                    return Err(JsonError::WrongType {
                        field,
                        expected: "a three-index array",
                    });
                }
                let index = |value: &Value| -> Result<u32, JsonError> {
                    let raw = value.as_u64().ok_or(JsonError::WrongType {
                        field,
                        expected: "a triangle index",
                    })?;
                    u32::try_from(raw).map_err(|_| JsonError::WrongType {
                        field,
                        expected: "a u32 index",
                    })
                };
                Ok([index(&values[0])?, index(&values[1])?, index(&values[2])?])
            })
            .collect()
    }

    pub(crate) fn u8x3(&mut self, field: &'static str) -> Result<[u8; 3], JsonError> {
        let value = self.take(field)?;
        decode_u8x3(&value, field)
    }

    pub(crate) fn opt_u8x3(&mut self, field: &'static str) -> Result<Option<[u8; 3]>, JsonError> {
        let value = self.take(field)?;
        if value.is_null() {
            return Ok(None);
        }
        decode_u8x3(&value, field).map(Some)
    }

    pub(crate) fn u8x3_list(&mut self, field: &'static str) -> Result<Vec<[u8; 3]>, JsonError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of byte triples")?.to_vec();
        items.iter().map(|item| decode_u8x3(item, field)).collect()
    }

    /// An array of nested geometry objects.
    pub(crate) fn vec_geometry(
        &mut self,
        field: &'static str,
    ) -> Result<Vec<SemanticGeometry>, PayloadError> {
        let value = self.take(field)?;
        let items = as_array(&value, field, "an array of geometry objects")?.to_vec();
        items
            .iter()
            .map(|item| decode(item).map_err(|error| PayloadError::with(field, error)))
            .collect()
    }

    /// An `IdRef` field: a persistent id number of the declared family.
    pub(crate) fn id_seq(
        &mut self,
        field: &'static str,
        expected: IdKind,
    ) -> Result<u128, JsonError> {
        let value = self.take(field)?;
        decode_id_value(&value, field, expected)
    }

    /// A byte string written as lowercase hexadecimal.
    pub(crate) fn hex_bytes(&mut self, field: &'static str) -> Result<Vec<u8>, JsonError> {
        let text = self.string(field)?;
        decode_hex(field, &text)
    }
}
/// Decode one persistent-id number of the declared family.
pub(crate) fn decode_id_value(
    value: &Value,
    field: &'static str,
    expected: IdKind,
) -> Result<u128, JsonError> {
    let raw = value.as_i64().ok_or(JsonError::WrongType {
        field,
        expected: "a persistent identifier number",
    })?;
    let id = PersistentId::from_raw(raw).ok_or(JsonError::WrongType {
        field,
        expected: "a persistent identifier of a known family",
    })?;
    if id.kind() != expected {
        return Err(JsonError::WrongType {
            field,
            expected: "a persistent identifier of the declared family",
        });
    }
    Ok(id.seq())
}
pub(crate) fn as_array<'a>(
    value: &'a Value,
    field: &'static str,
    expected: &'static str,
) -> Result<&'a [Value], JsonError> {
    match value {
        Value::Array(items) => Ok(items),
        _ => Err(JsonError::WrongType { field, expected }),
    }
}
pub(crate) fn decode_u8x3(value: &Value, field: &'static str) -> Result<[u8; 3], JsonError> {
    let items = as_array(value, field, "a byte triple")?;
    if items.len() != 3 {
        return Err(JsonError::WrongType {
            field,
            expected: "a byte triple",
        });
    }
    let byte = |value: &Value| -> Result<u8, JsonError> {
        let raw = value.as_u64().ok_or(JsonError::WrongType {
            field,
            expected: "a byte",
        })?;
        u8::try_from(raw).map_err(|_| JsonError::WrongType {
            field,
            expected: "a byte",
        })
    };
    Ok([byte(&items[0])?, byte(&items[1])?, byte(&items[2])?])
}
pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    out
}
pub(crate) fn decode_hex(field: &'static str, text: &str) -> Result<Vec<u8>, JsonError> {
    if !text.len().is_multiple_of(2) {
        return Err(JsonError::WrongType {
            field,
            expected: "an even number of lowercase hex digits",
        });
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    let chunks: &[[u8; 2]] = match text.as_bytes().as_chunks::<2>() {
        (chunks, []) => chunks,
        _ => {
            return Err(JsonError::WrongType {
                field,
                expected: "an even number of lowercase hex digits",
            });
        }
    };
    for chunk in chunks {
        let mut byte = 0u8;
        for digit in chunk {
            let value = match digit {
                b'0'..=b'9' => digit - b'0',
                b'a'..=b'f' => digit - b'a' + 10,
                _ => {
                    return Err(JsonError::WrongType {
                        field,
                        expected: "lowercase hex digits",
                    });
                }
            };
            byte = (byte << 4) | value;
        }
        out.push(byte);
    }
    Ok(out)
}

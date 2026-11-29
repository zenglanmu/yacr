#![allow(unused_imports, unused_macros)]
use super::*;

impl ScalarValue {
    pub(crate) fn as_f64(self) -> f64 {
        match self {
            ScalarValue::Int(value) => value as f64,
            ScalarValue::Float(value) => value,
        }
    }

    pub(crate) fn as_index(self, property: &str) -> CadResult<u32> {
        match self {
            ScalarValue::Int(value) if (0..=u32::MAX as i64).contains(&value) => Ok(value as u32),
            ScalarValue::Int(value) => Err(CadError::CorruptData(format!(
                "{ERR_INDEX_RANGE}: property '{property}' holds {value}, outside the u32 index range"
            ))),
            ScalarValue::Float(value) => Err(CadError::CorruptData(format!(
                "{ERR_INDEX_RANGE}: property '{property}' holds the non-integer value {value}"
            ))),
        }
    }
}
#[derive(Debug, Clone)]
pub(crate) enum PropertyValue {
    Scalar(ScalarValue),
    List(Vec<ScalarValue>),
}
impl PropertyValue {
    pub(crate) fn scalar(self, element: &str, property: &str) -> CadResult<ScalarValue> {
        match self {
            PropertyValue::Scalar(value) => Ok(value),
            PropertyValue::List(_) => Err(CadError::CorruptData(format!(
                "{ERR_MALFORMED_HEADER}: element '{element}' property '{property}' is a list where a scalar is required"
            ))),
        }
    }

    pub(crate) fn list(self, element: &str, property: &str) -> CadResult<Vec<ScalarValue>> {
        match self {
            PropertyValue::List(values) => Ok(values),
            PropertyValue::Scalar(_) => Err(CadError::CorruptData(format!(
                "{ERR_MALFORMED_HEADER}: element '{element}' property '{property}' is a scalar where a list is required"
            ))),
        }
    }
}
pub(crate) struct AsciiPayload<'a> {
    bytes: &'a [u8],
    pos: usize,
    tokens: Vec<&'a str>,
    cursor: usize,
    line: usize,
}
pub(crate) struct BinaryPayload<'a> {
    bytes: &'a [u8],
    pos: usize,
    little_endian: bool,
}
pub(crate) enum Payload<'a> {
    Ascii(AsciiPayload<'a>),
    Binary(BinaryPayload<'a>),
}
impl<'a> Payload<'a> {
    pub(crate) fn new(bytes: &'a [u8], encoding: Encoding) -> Self {
        match encoding {
            Encoding::Ascii => Payload::Ascii(AsciiPayload {
                bytes,
                pos: 0,
                tokens: Vec::new(),
                cursor: 0,
                line: 0,
            }),
            _ => Payload::Binary(BinaryPayload {
                bytes,
                pos: 0,
                little_endian: encoding.little_endian(),
            }),
        }
    }

    fn begin_instance(&mut self, element: &str, instance: usize) -> CadResult<()> {
        let Payload::Ascii(ascii) = self else {
            return Ok(());
        };
        if ascii.pos >= ascii.bytes.len() {
            return Err(CadError::CorruptData(format!(
                "{ERR_TRUNCATED}: payload ended before element '{element}' instance {instance}"
            )));
        }
        let rest = &ascii.bytes[ascii.pos..];
        let (line, advance) = match rest.iter().position(|byte| *byte == b'\n') {
            Some(offset) => (&rest[..offset], offset + 1),
            None => (rest, rest.len()),
        };
        ascii.pos += advance;
        ascii.line += 1;
        let text = std::str::from_utf8(line).map_err(|_| {
            CadError::CorruptData(format!(
                "{ERR_MALFORMED_HEADER}: payload line {} is not valid UTF-8 text",
                ascii.line
            ))
        })?;
        ascii.tokens = text.split_whitespace().collect();
        ascii.cursor = 0;
        Ok(())
    }

    fn end_instance(&mut self, element: &str, instance: usize) -> CadResult<()> {
        let Payload::Ascii(ascii) = self else {
            return Ok(());
        };
        if ascii.cursor < ascii.tokens.len() {
            return Err(CadError::CorruptData(format!(
                "{ERR_MALFORMED_HEADER}: element '{element}' instance {instance} has {} unexpected trailing token(s)",
                ascii.tokens.len() - ascii.cursor
            )));
        }
        Ok(())
    }

    fn read_scalar(
        &mut self,
        ty: ScalarType,
        element: &str,
        instance: usize,
        property: &str,
    ) -> CadResult<ScalarValue> {
        match self {
            Payload::Ascii(ascii) => {
                let token = ascii.tokens.get(ascii.cursor).copied().ok_or_else(|| {
                    CadError::CorruptData(format!(
                        "{ERR_TRUNCATED}: element '{element}' instance {instance} is missing property '{property}'"
                    ))
                })?;
                ascii.cursor += 1;
                parse_ascii_scalar(ty, token).map_err(|()| {
                    CadError::CorruptData(format!(
                        "{ERR_MALFORMED_HEADER}: element '{element}' instance {instance} property '{property}' value '{token}' is not a valid {ty:?}"
                    ))
                })
            }
            Payload::Binary(binary) => {
                let width = ty.width();
                let remaining = binary.bytes.len().saturating_sub(binary.pos);
                if remaining < width {
                    return Err(CadError::CorruptData(format!(
                        "{ERR_TRUNCATED}: payload ended while reading element '{element}' instance {instance} property '{property}' (needed {width} byte(s), {remaining} remain)"
                    )));
                }
                let raw = &binary.bytes[binary.pos..binary.pos + width];
                binary.pos += width;
                Ok(read_binary_scalar(ty, raw, binary.little_endian))
            }
        }
    }

    fn read_list(
        &mut self,
        count_ty: ScalarType,
        item_ty: ScalarType,
        element: &str,
        instance: usize,
        property: &str,
        retain: bool,
    ) -> CadResult<Vec<ScalarValue>> {
        let count = match self.read_scalar(count_ty, element, instance, property)? {
            ScalarValue::Int(value) if value >= 0 => value as usize,
            ScalarValue::Int(value) => {
                return Err(CadError::CorruptData(format!(
                    "{ERR_MALFORMED_HEADER}: element '{element}' instance {instance} property '{property}' declares a negative list count {value}"
                )))
            }
            ScalarValue::Float(value) => {
                return Err(CadError::CorruptData(format!(
                    "{ERR_MALFORMED_HEADER}: element '{element}' instance {instance} property '{property}' has non-integer list count {value}"
                )))
            }
        };

        let mut values = if retain {
            Vec::with_capacity(count)
        } else {
            Vec::new()
        };
        match self {
            Payload::Ascii(ascii) => {
                let remaining = ascii.tokens.len().saturating_sub(ascii.cursor);
                if count > remaining {
                    return Err(CadError::CorruptData(format!(
                        "{ERR_TRUNCATED}: element '{element}' instance {instance} property '{property}' declares {count} item(s), only {remaining} token(s) remain on the line"
                    )));
                }
                for _ in 0..count {
                    let token = ascii.tokens[ascii.cursor];
                    ascii.cursor += 1;
                    let value = parse_ascii_scalar(item_ty, token).map_err(|()| {
                        CadError::CorruptData(format!(
                            "{ERR_MALFORMED_HEADER}: element '{element}' instance {instance} property '{property}' list item '{token}' is not a valid {item_ty:?}"
                        ))
                    })?;
                    if retain {
                        values.push(value);
                    }
                }
            }
            Payload::Binary(binary) => {
                let width = item_ty.width();
                let needed = count.saturating_mul(width);
                let remaining = binary.bytes.len().saturating_sub(binary.pos);
                if needed > remaining {
                    return Err(CadError::CorruptData(format!(
                        "{ERR_TRUNCATED}: element '{element}' instance {instance} property '{property}' declares {count} item(s) of {width} byte(s), only {remaining} byte(s) remain"
                    )));
                }
                for _ in 0..count {
                    let raw = &binary.bytes[binary.pos..binary.pos + width];
                    binary.pos += width;
                    if retain {
                        values.push(read_binary_scalar(item_ty, raw, binary.little_endian));
                    }
                }
            }
        }
        Ok(values)
    }

    pub(crate) fn finish(&self) -> CadResult<()> {
        let (bytes, pos) = match self {
            Payload::Ascii(ascii) => (ascii.bytes, ascii.pos),
            Payload::Binary(binary) => (binary.bytes, binary.pos),
        };
        let trailing = &bytes[pos..];
        let extra = trailing
            .iter()
            .filter(|byte| !matches!(**byte, b' ' | b'\t' | b'\r' | b'\n'))
            .count();
        if extra > 0 {
            return Err(CadError::CorruptData(format!(
                "{ERR_TRAILING_BYTES}: {extra} non-whitespace byte(s) follow the declared element payload"
            )));
        }
        Ok(())
    }
}
pub(crate) fn parse_ascii_scalar(ty: ScalarType, token: &str) -> Result<ScalarValue, ()> {
    Ok(match ty {
        ScalarType::I8 => ScalarValue::Int(token.parse::<i8>().map_err(|_| ())? as i64),
        ScalarType::U8 => ScalarValue::Int(token.parse::<u8>().map_err(|_| ())? as i64),
        ScalarType::I16 => ScalarValue::Int(token.parse::<i16>().map_err(|_| ())? as i64),
        ScalarType::U16 => ScalarValue::Int(token.parse::<u16>().map_err(|_| ())? as i64),
        ScalarType::I32 => ScalarValue::Int(token.parse::<i32>().map_err(|_| ())? as i64),
        ScalarType::U32 => ScalarValue::Int(token.parse::<u32>().map_err(|_| ())? as i64),
        ScalarType::F32 => ScalarValue::Float(token.parse::<f32>().map_err(|_| ())? as f64),
        ScalarType::F64 => ScalarValue::Float(token.parse::<f64>().map_err(|_| ())?),
    })
}
pub(crate) fn read_binary_scalar(ty: ScalarType, raw: &[u8], little_endian: bool) -> ScalarValue {
    macro_rules! read {
        ($integer:ty) => {{
            let mut bytes = [0u8; std::mem::size_of::<$integer>()];
            bytes.copy_from_slice(raw);
            if little_endian {
                <$integer>::from_le_bytes(bytes)
            } else {
                <$integer>::from_be_bytes(bytes)
            }
        }};
    }
    match ty {
        ScalarType::I8 => ScalarValue::Int(raw[0] as i8 as i64),
        ScalarType::U8 => ScalarValue::Int(raw[0] as i64),
        ScalarType::I16 => ScalarValue::Int(read!(i16) as i64),
        ScalarType::U16 => ScalarValue::Int(read!(u16) as i64),
        ScalarType::I32 => ScalarValue::Int(read!(i32) as i64),
        ScalarType::U32 => ScalarValue::Int(read!(u32) as i64),
        ScalarType::F32 => ScalarValue::Float(read!(f32) as f64),
        ScalarType::F64 => ScalarValue::Float(read!(f64)),
    }
}
pub(crate) fn min_instance_width(element: &HeaderElement) -> usize {
    element
        .properties
        .iter()
        .map(|property| match property.kind {
            PropertyKind::Scalar(ty) => ty.width(),
            // With an empty list the instance is only the count field.
            PropertyKind::List { count, .. } => count.width(),
        })
        .sum()
}
pub(crate) fn ensure_element_fits(
    encoding: Encoding,
    element: &HeaderElement,
    remaining: usize,
) -> CadResult<()> {
    let needed = if encoding.is_binary() {
        element
            .count
            .checked_mul(min_instance_width(element))
            .ok_or_else(|| {
                CadError::CorruptData(format!(
                    "{ERR_TRUNCATED}: element '{}' declares {} instances, which overflows the payload size",
                    element.name, element.count
                ))
            })?
    } else {
        // One ASCII instance occupies at least one byte (its line ending).
        element.count
    };
    if needed > remaining {
        return Err(CadError::CorruptData(format!(
            "{ERR_TRUNCATED}: element '{}' declares {} instance(s) needing at least {needed} byte(s), only {remaining} payload byte(s) remain",
            element.name, element.count
        )));
    }
    Ok(())
}
pub(crate) fn read_instance(
    payload: &mut Payload<'_>,
    element: &HeaderElement,
    instance: usize,
    retain: bool,
    retain_list: Option<usize>,
) -> CadResult<Vec<PropertyValue>> {
    payload.begin_instance(&element.name, instance)?;
    let mut values = Vec::with_capacity(if retain { element.properties.len() } else { 0 });
    for (index, property) in element.properties.iter().enumerate() {
        match property.kind {
            PropertyKind::Scalar(ty) => {
                let value = payload.read_scalar(ty, &element.name, instance, &property.name)?;
                if retain {
                    values.push(PropertyValue::Scalar(value));
                }
            }
            PropertyKind::List { count, item } => {
                let keep = retain_list == Some(index);
                let items = payload.read_list(
                    count,
                    item,
                    &element.name,
                    instance,
                    &property.name,
                    keep,
                )?;
                if retain {
                    values.push(PropertyValue::List(items));
                }
            }
        }
    }
    payload.end_instance(&element.name, instance)?;
    Ok(values)
}

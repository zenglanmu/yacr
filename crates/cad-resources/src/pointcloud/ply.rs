//! Stanford PLY point-cloud decoding (ASCII and binary little/big endian).
//!
//! Faces and other non-vertex elements are skipped for a point-cloud decode;
//! detection only claims a PLY when the header has no non-zero `face` element.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlyFormat {
    Ascii,
    BinaryLittle,
    BinaryBig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlyType {
    Char,
    UChar,
    Short,
    UShort,
    Int,
    UInt,
    Float,
    Double,
}

impl PlyType {
    fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "char" | "int8" => PlyType::Char,
            "uchar" | "uint8" => PlyType::UChar,
            "short" | "int16" => PlyType::Short,
            "ushort" | "uint16" => PlyType::UShort,
            "int" | "int32" => PlyType::Int,
            "uint" | "uint32" => PlyType::UInt,
            "float" | "float32" => PlyType::Float,
            "double" | "float64" => PlyType::Double,
            _ => return None,
        })
    }

    fn size(self) -> usize {
        match self {
            PlyType::Char | PlyType::UChar => 1,
            PlyType::Short | PlyType::UShort => 2,
            PlyType::Int | PlyType::UInt | PlyType::Float => 4,
            PlyType::Double => 8,
        }
    }

    fn is_float(self) -> bool {
        matches!(self, PlyType::Float | PlyType::Double)
    }
}

#[derive(Debug, Clone)]
enum PropertyKind {
    Scalar(PlyType),
    List { count: PlyType, item: PlyType },
}

#[derive(Debug, Clone)]
struct Property {
    name: String,
    kind: PropertyKind,
}

#[derive(Debug, Clone)]
struct Element {
    name: String,
    count: usize,
    properties: Vec<Property>,
}

struct Header {
    format: PlyFormat,
    elements: Vec<Element>,
    body_start: usize,
}

/// Read one LF/CRLF-terminated line starting at `pos`, returning the trimmed
/// line bytes and the next position.
fn next_line(bytes: &[u8], pos: usize) -> Option<(String, usize)> {
    if pos >= bytes.len() {
        return None;
    }
    let rest = &bytes[pos..];
    let newline = rest.iter().position(|&b| b == b'\n');
    let (line_bytes, next) = match newline {
        Some(index) => (&rest[..index], pos + index + 1),
        None => (rest, bytes.len()),
    };
    let mut end = line_bytes.len();
    if end > 0 && line_bytes[end - 1] == b'\r' {
        end -= 1;
    }
    let line = std::str::from_utf8(&line_bytes[..end]).ok()?;
    Some((line.trim().to_string(), next))
}

fn parse_header(bytes: &[u8]) -> CadResult<Header> {
    let (first, mut pos) = next_line(bytes, 0)
        .filter(|(line, _)| line == "ply")
        .ok_or_else(|| err_corrupt("ply header must start with 'ply'"))?;
    let _ = first;
    let mut format = None;
    let mut elements: Vec<Element> = Vec::new();
    let mut saw_end = false;
    while let Some((line, next)) = next_line(bytes, pos) {
        pos = next;
        if line.is_empty() || line.starts_with("comment") || line.starts_with("obj_info") {
            continue;
        }
        let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
        match tokens.first().copied() {
            Some("format") => {
                if tokens.len() < 2 {
                    return Err(err_corrupt("ply format line is incomplete"));
                }
                let parsed = match tokens[1] {
                    "ascii" => PlyFormat::Ascii,
                    "binary_little_endian" => PlyFormat::BinaryLittle,
                    "binary_big_endian" => PlyFormat::BinaryBig,
                    other => {
                        return Err(err_unsupported_format(format!(
                            "ply format '{other}' is not supported"
                        )))
                    }
                };
                format = Some(parsed);
            }
            Some("element") => {
                if tokens.len() < 3 {
                    return Err(err_corrupt("ply element line is incomplete"));
                }
                let count = tokens[2].parse::<usize>().map_err(|_| {
                    err_corrupt(format!("invalid ply element count '{}'", tokens[2]))
                })?;
                elements.push(Element {
                    name: tokens[1].to_string(),
                    count,
                    properties: Vec::new(),
                });
            }
            Some("property") => {
                let element = elements
                    .last_mut()
                    .ok_or_else(|| err_corrupt("ply property before any element"))?;
                if tokens.get(1) == Some(&"list") {
                    if tokens.len() < 5 {
                        return Err(err_corrupt("ply list property line is incomplete"));
                    }
                    let count = PlyType::parse(tokens[2]).ok_or_else(|| {
                        err_unsupported_format(format!("unknown ply type '{}'", tokens[2]))
                    })?;
                    let item = PlyType::parse(tokens[3]).ok_or_else(|| {
                        err_unsupported_format(format!("unknown ply type '{}'", tokens[3]))
                    })?;
                    element.properties.push(Property {
                        name: tokens[4].to_string(),
                        kind: PropertyKind::List { count, item },
                    });
                } else {
                    if tokens.len() < 3 {
                        return Err(err_corrupt("ply property line is incomplete"));
                    }
                    let ty = PlyType::parse(tokens[1]).ok_or_else(|| {
                        err_unsupported_format(format!("unknown ply type '{}'", tokens[1]))
                    })?;
                    element.properties.push(Property {
                        name: tokens[2].to_string(),
                        kind: PropertyKind::Scalar(ty),
                    });
                }
            }
            Some("end_header") => {
                saw_end = true;
                break;
            }
            Some(other) => {
                return Err(err_corrupt(format!("unexpected ply header line '{other}'")));
            }
            None => {}
        }
    }
    if !saw_end {
        return Err(err_corrupt("ply header has no end_header"));
    }
    let format = format.ok_or_else(|| err_corrupt("ply header has no format line"))?;
    Ok(Header {
        format,
        elements,
        body_start: pos,
    })
}

pub(super) fn detect_ply(bytes: &[u8]) -> Option<PointCloudFormat> {
    let rest = bytes.strip_prefix(b"ply")?;
    if !rest.is_empty() && !matches!(rest[0], b'\n' | b'\r' | b' ' | b'\t') {
        return None;
    }
    let header = parse_header(bytes).ok()?;
    let has_faces = header
        .elements
        .iter()
        .any(|element| element.name.eq_ignore_ascii_case("face") && element.count > 0);
    if has_faces {
        None
    } else {
        Some(PointCloudFormat::Ply)
    }
}

struct BinaryCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
    little: bool,
}

impl<'a> BinaryCursor<'a> {
    fn take(&mut self, len: usize) -> CadResult<&'a [u8]> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| err_corrupt("ply binary cursor overflow"))?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| err_corrupt("ply binary body truncated"))?;
        self.pos = end;
        Ok(slice)
    }

    fn read(&mut self, ty: PlyType) -> CadResult<f64> {
        let bytes = self.take(ty.size())?;
        let le = self.little;
        let value = match ty {
            PlyType::Char => bytes[0] as i8 as f64,
            PlyType::UChar => bytes[0] as f64,
            PlyType::Short => {
                let raw = if le {
                    i16::from_le_bytes([bytes[0], bytes[1]])
                } else {
                    i16::from_be_bytes([bytes[0], bytes[1]])
                };
                raw as f64
            }
            PlyType::UShort => {
                let raw = if le {
                    u16::from_le_bytes([bytes[0], bytes[1]])
                } else {
                    u16::from_be_bytes([bytes[0], bytes[1]])
                };
                raw as f64
            }
            PlyType::Int => {
                let raw = if le {
                    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
                } else {
                    i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
                };
                raw as f64
            }
            PlyType::UInt => {
                let raw = if le {
                    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
                } else {
                    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
                };
                raw as f64
            }
            PlyType::Float => {
                let raw = if le {
                    f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
                } else {
                    f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
                };
                raw as f64
            }
            PlyType::Double => {
                if le {
                    f64::from_le_bytes([
                        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6],
                        bytes[7],
                    ])
                } else {
                    f64::from_be_bytes([
                        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6],
                        bytes[7],
                    ])
                }
            }
        };
        Ok(value)
    }

    fn skip(&mut self, len: usize) -> CadResult<()> {
        self.take(len).map(|_| ())
    }
}

struct AsciiCursor<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> AsciiCursor<'a> {
    fn next(&mut self) -> Option<&'a str> {
        let bytes = self.text.as_bytes();
        while self.pos < bytes.len() && bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= bytes.len() {
            return None;
        }
        let start = self.pos;
        while self.pos < bytes.len() && !bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        self.text.get(start..self.pos)
    }

    fn next_f64(&mut self) -> CadResult<f64> {
        let token = self
            .next()
            .ok_or_else(|| err_corrupt("ply ascii body truncated"))?;
        token
            .parse::<f64>()
            .map_err(|_| err_corrupt(format!("invalid ply ascii number '{token}'")))
    }
}

fn ply_color_component(value: f64, ty: PlyType) -> u8 {
    if ty.is_float() {
        if (0.0..=1.0).contains(&value) {
            (value * 255.0).round().clamp(0.0, 255.0) as u8
        } else {
            value.round().clamp(0.0, 255.0) as u8
        }
    } else {
        match ty {
            PlyType::Char | PlyType::UChar => value.round().clamp(0.0, 255.0) as u8,
            PlyType::Short | PlyType::UShort => {
                (value.clamp(0.0, 65535.0) / 65535.0 * 255.0).round() as u8
            }
            PlyType::Int | PlyType::UInt => {
                if value <= 255.0 {
                    value.round().clamp(0.0, 255.0) as u8
                } else {
                    (value.clamp(0.0, 65535.0) / 65535.0 * 255.0).round() as u8
                }
            }
            PlyType::Float | PlyType::Double => unreachable!(),
        }
    }
}

fn ply_scalar_to_u8(value: f64, ty: PlyType) -> u8 {
    if ty.is_float() {
        if (0.0..=1.0).contains(&value) {
            (value * 255.0).round().clamp(0.0, 255.0) as u8
        } else {
            value.round().clamp(0.0, 255.0) as u8
        }
    } else if value <= 255.0 {
        value.round().clamp(0.0, 255.0) as u8
    } else {
        (value.clamp(0.0, 65535.0) / 65535.0 * 255.0).round() as u8
    }
}

pub(super) fn decode_ply(bytes: &[u8]) -> CadResult<DecodedPointCloud> {
    if !bytes.starts_with(b"ply") {
        return Err(err_corrupt("ply magic not found"));
    }
    let header = parse_header(bytes)?;
    let body = bytes
        .get(header.body_start..)
        .ok_or_else(|| err_corrupt("ply body offset past end of file"))?;
    let mut binary = match header.format {
        PlyFormat::BinaryLittle => Some(BinaryCursor {
            bytes: body,
            pos: 0,
            little: true,
        }),
        PlyFormat::BinaryBig => Some(BinaryCursor {
            bytes: body,
            pos: 0,
            little: false,
        }),
        PlyFormat::Ascii => None,
    };
    let mut ascii = if header.format == PlyFormat::Ascii {
        let text = std::str::from_utf8(body)
            .map_err(|_| err_corrupt("ply ascii body is not valid UTF-8"))?;
        Some(AsciiCursor { text, pos: 0 })
    } else {
        None
    };

    let mut builder: Option<PointCloudBuilder> = None;
    let mut ignored_faces = false;
    for element in &header.elements {
        let is_vertex = element.name.eq_ignore_ascii_case("vertex");
        if is_vertex {
            if builder.is_some() {
                return Err(err_corrupt("ply header has more than one vertex element"));
            }
            if element.count > POINT_CLOUD_MAX_POINTS {
                return Err(err_limit(format!(
                    "ply vertex element declares {} points, limit is {POINT_CLOUD_MAX_POINTS}",
                    element.count
                )));
            }
            let names: Vec<String> = element
                .properties
                .iter()
                .map(|p| p.name.to_ascii_lowercase())
                .collect();
            let has_xyz = ["x", "y", "z"]
                .iter()
                .all(|axis| names.iter().any(|name| name == axis));
            if !has_xyz {
                return Err(err_corrupt(
                    "ply vertex element is missing x/y/z properties",
                ));
            }
            builder = Some(PointCloudBuilder::new(
                PointCloudFormat::Ply,
                Some(element.count),
            )?);
        } else if element.count > 0 && element.name.eq_ignore_ascii_case("face") {
            ignored_faces = true;
        }

        for _ in 0..element.count {
            if is_vertex {
                let mut xyz = [None; 3];
                let mut rgb = [None; 3];
                let mut rgb_seen = [false; 3];
                let mut intensity: Option<(f64, PlyType)> = None;
                for property in &element.properties {
                    let name = property.name.to_ascii_lowercase();
                    match &property.kind {
                        PropertyKind::Scalar(ty) => {
                            let value = if let Some(cursor) = binary.as_mut() {
                                cursor.read(*ty)?
                            } else if let Some(cursor) = ascii.as_mut() {
                                cursor.next_f64()?
                            } else {
                                unreachable!()
                            };
                            match name.as_str() {
                                "x" => xyz[0] = Some(value),
                                "y" => xyz[1] = Some(value),
                                "z" => xyz[2] = Some(value),
                                "red" | "r" => {
                                    rgb[0] = Some(ply_color_component(value, *ty));
                                    rgb_seen[0] = true;
                                }
                                "green" | "g" => {
                                    rgb[1] = Some(ply_color_component(value, *ty));
                                    rgb_seen[1] = true;
                                }
                                "blue" | "b" => {
                                    rgb[2] = Some(ply_color_component(value, *ty));
                                    rgb_seen[2] = true;
                                }
                                "intensity" | "scalar"
                                    if intensity.is_none() || name == "intensity" =>
                                {
                                    intensity = Some((value, *ty));
                                }
                                _ => {}
                            }
                        }
                        PropertyKind::List { count, item } => {
                            let owner_count = if let Some(cursor) = binary.as_mut() {
                                cursor.read(*count)?
                            } else if let Some(cursor) = ascii.as_mut() {
                                cursor.next_f64()?
                            } else {
                                unreachable!()
                            };
                            if !owner_count.is_finite() || owner_count < 0.0 {
                                return Err(err_corrupt("ply list count is invalid"));
                            }
                            let list_len = owner_count as usize;
                            if list_len > body.len() {
                                return Err(err_corrupt("ply list length exceeds body size"));
                            }
                            for _ in 0..list_len {
                                if let Some(cursor) = binary.as_mut() {
                                    cursor.read(*item)?;
                                } else if let Some(cursor) = ascii.as_mut() {
                                    cursor.next_f64()?;
                                }
                            }
                        }
                    }
                }
                let x = xyz[0].ok_or_else(|| err_corrupt("ply vertex row missing x"))?;
                let y = xyz[1].ok_or_else(|| err_corrupt("ply vertex row missing y"))?;
                let z = xyz[2].ok_or_else(|| err_corrupt("ply vertex row missing z"))?;
                let has_rgb = rgb_seen[0] && rgb_seen[1] && rgb_seen[2];
                let color = if has_rgb {
                    Some([
                        rgb[0].unwrap_or(0),
                        rgb[1].unwrap_or(0),
                        rgb[2].unwrap_or(0),
                    ])
                } else if let Some((value, ty)) = intensity {
                    let gray = ply_scalar_to_u8(value, ty);
                    Some([gray, gray, gray])
                } else {
                    None
                };
                builder
                    .as_mut()
                    .ok_or_else(|| err_corrupt("ply vertex element missing"))?
                    .push(Point3 { x, y, z }, color)?;
            } else {
                // Skip non-vertex elements (faces, edges, ...) using the schema.
                for property in &element.properties {
                    match &property.kind {
                        PropertyKind::Scalar(ty) => {
                            if let Some(cursor) = binary.as_mut() {
                                cursor.skip(ty.size())?;
                            } else if let Some(cursor) = ascii.as_mut() {
                                cursor.next_f64()?;
                            }
                        }
                        PropertyKind::List { count, item } => {
                            let list_len = if let Some(cursor) = binary.as_mut() {
                                let raw = cursor.read(*count)?;
                                if !raw.is_finite() || raw < 0.0 {
                                    return Err(err_corrupt("ply list count is invalid"));
                                }
                                raw as usize
                            } else if let Some(cursor) = ascii.as_mut() {
                                let raw = cursor.next_f64()?;
                                if !raw.is_finite() || raw < 0.0 {
                                    return Err(err_corrupt("ply list count is invalid"));
                                }
                                raw as usize
                            } else {
                                0
                            };
                            if let Some(cursor) = binary.as_mut() {
                                let bytes_len = list_len
                                    .checked_mul(item.size())
                                    .ok_or_else(|| err_corrupt("ply list size overflow"))?;
                                cursor.skip(bytes_len)?;
                            } else if let Some(cursor) = ascii.as_mut() {
                                for _ in 0..list_len {
                                    cursor.next_f64()?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut builder = builder.ok_or_else(|| err_corrupt("ply header has no vertex element"))?;
    if ignored_faces {
        builder.note("ply face element ignored for point-cloud decode");
    }
    builder.note(format!(
        "ply {}",
        match header.format {
            PlyFormat::Ascii => "ascii",
            PlyFormat::BinaryLittle => "binary_little_endian",
            PlyFormat::BinaryBig => "binary_big_endian",
        }
    ));
    builder.finish()
}

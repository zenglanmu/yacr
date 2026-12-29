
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

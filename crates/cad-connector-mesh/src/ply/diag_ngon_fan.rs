#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable diagnostic code: an n-gon was fan-triangulated.
pub const DIAG_NGON_FAN: &str = "import.ply.ngon_fan_triangulated";
/// Stable diagnostic code: a face had fewer than three corners and was skipped.
pub const DIAG_FACE_TOO_FEW_VERTICES: &str = "import.ply.face_too_few_vertices";
/// Stable diagnostic code: a degenerate triangle was dropped.
pub const DIAG_DEGENERATE_TRIANGLE: &str = "import.ply.degenerate_triangle";
/// Stable diagnostic code: declared normals were unusable and dropped.
pub const DIAG_NORMALS_DROPPED: &str = "import.ply.normals_dropped";
/// Stable diagnostic code: declared colours were unusable and dropped.
pub const DIAG_COLORS_DROPPED: &str = "import.ply.colors_dropped";
/// Stable diagnostic code: the vertex element declares texture coordinates, but
/// PLY carries no texture image bytes, so they are not imported (ADR-0038 D6).
pub const DIAG_TEXTURE_COORDS_NOT_IMPORTED: &str = "import.ply.texture_coords_not_imported";
/// Stable refusal code: the `format` line is not a known PLY 1.0 encoding.
pub const ERR_UNSUPPORTED_FORMAT: &str = "import.ply.unsupported_format";
/// Stable refusal code: a scalar/property type name is not a PLY 1.0 type.
pub const ERR_UNSUPPORTED_PROPERTY_TYPE: &str = "import.ply.unsupported_property_type";
/// Stable refusal code: the header grammar is unknown or malformed.
pub const ERR_MALFORMED_HEADER: &str = "import.ply.malformed_header";
/// Stable refusal code: the header has no `end_header` line.
pub const ERR_MISSING_END_HEADER: &str = "import.ply.missing_end_header";
/// Stable refusal code: the payload ends before the declared elements do.
pub const ERR_TRUNCATED: &str = "import.ply.truncated_payload";
/// Stable refusal code: non-whitespace bytes follow the declared elements.
pub const ERR_TRAILING_BYTES: &str = "import.ply.trailing_bytes";
/// Stable refusal code: a vertex coordinate is not finite.
pub const ERR_NON_FINITE: &str = "import.ply.non_finite_coordinate";
/// Stable refusal code: a face index is outside the vertex list.
pub const ERR_INDEX_RANGE: &str = "import.ply.face_index_out_of_range";
/// The PLY entity `type_key` reported in capabilities and stored rows.
pub const PLY_MESH_TYPE_KEY: &str = "PlyMesh";
/// The PLY importer.
#[derive(Default)]
pub struct PlyImporter;
impl PlyImporter {
    pub fn new() -> Self {
        Self
    }
}
impl Importer for PlyImporter {
    fn import(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
    ) -> CadResult<ImportedDrawing> {
        self.import_with_progress(request, cancelled, &NoopProgress)
    }

    fn import_with_progress(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
        progress: &dyn ImportProgressSink,
    ) -> CadResult<ImportedDrawing> {
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        if request.bytes.len() > request.limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "file is {} bytes, over the {} byte import limit",
                request.bytes.len(),
                request.limits.max_file_bytes
            )));
        }
        if request.limits.max_entities == 0 {
            return Err(CadError::InvalidInput(
                "PLY is one mesh entity, over the 0 entity import limit".into(),
            ));
        }

        let started = web_time::Instant::now();
        let identity = compute_identity(&request.bytes);
        progress.report(ImportProgress {
            phase: ImportPhase::Reading,
            entities_done: 0,
            entities_total: None,
            bytes: Some(request.bytes.len() as u64),
            message: None,
        });

        let parsed = parse(&request.bytes, cancelled)?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        progress.report(ImportProgress::at(ImportPhase::Parsing, 0, Some(1)));

        publish(
            request,
            progress,
            identity,
            started,
            parsed,
            PLY_MESH_TYPE_KEY,
            "PLY",
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encoding {
    Ascii,
    BinaryLittleEndian,
    BinaryBigEndian,
}
impl Encoding {
    pub(crate) fn is_binary(self) -> bool {
        matches!(
            self,
            Encoding::BinaryLittleEndian | Encoding::BinaryBigEndian
        )
    }

    pub(crate) fn little_endian(self) -> bool {
        self == Encoding::BinaryLittleEndian
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScalarType {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    F64,
}
impl ScalarType {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "char" | "int8" => ScalarType::I8,
            "uchar" | "uint8" => ScalarType::U8,
            "short" | "int16" => ScalarType::I16,
            "ushort" | "uint16" => ScalarType::U16,
            "int" | "int32" => ScalarType::I32,
            "uint" | "uint32" => ScalarType::U32,
            "float" | "float32" => ScalarType::F32,
            "double" | "float64" => ScalarType::F64,
            _ => return None,
        })
    }

    pub(crate) fn width(self) -> usize {
        match self {
            ScalarType::I8 | ScalarType::U8 => 1,
            ScalarType::I16 | ScalarType::U16 => 2,
            ScalarType::I32 | ScalarType::U32 | ScalarType::F32 => 4,
            ScalarType::F64 => 8,
        }
    }

    fn is_integer(self) -> bool {
        matches!(
            self,
            ScalarType::I8
                | ScalarType::U8
                | ScalarType::I16
                | ScalarType::U16
                | ScalarType::I32
                | ScalarType::U32
        )
    }

    pub(crate) fn is_float(self) -> bool {
        matches!(self, ScalarType::F32 | ScalarType::F64)
    }
}
#[derive(Debug, Clone)]
pub(crate) enum PropertyKind {
    Scalar(ScalarType),
    List { count: ScalarType, item: ScalarType },
}
#[derive(Debug, Clone)]
pub(crate) struct HeaderProperty {
    pub(crate) name: String,
    pub(crate) kind: PropertyKind,
}
#[derive(Debug, Clone)]
pub(crate) struct HeaderElement {
    pub(crate) name: String,
    pub(crate) count: usize,
    pub(crate) properties: Vec<HeaderProperty>,
}
#[derive(Debug)]
pub(crate) struct Header {
    pub(crate) encoding: Encoding,
    pub(crate) elements: Vec<HeaderElement>,
}
/// A cursor over header/payload lines. `pos` points just past the last returned
/// line (including its `\n`).
pub(crate) struct LineCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> LineCursor<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn next_line(&mut self) -> Option<&'a [u8]> {
        if self.pos >= self.bytes.len() {
            return None;
        }
        let rest = &self.bytes[self.pos..];
        match rest.iter().position(|byte| *byte == b'\n') {
            Some(offset) => {
                let line = &rest[..offset];
                self.pos += offset + 1;
                Some(line)
            }
            None => {
                self.pos = self.bytes.len();
                Some(rest)
            }
        }
    }
}
pub(crate) fn header_text(line: &[u8], number: usize) -> CadResult<&str> {
    std::str::from_utf8(line).map_err(|_| {
        CadError::CorruptData(format!(
            "{ERR_MALFORMED_HEADER}: header line {number} is not valid UTF-8 text"
        ))
    })
}
pub(crate) fn malformed(message: impl std::fmt::Display) -> CadError {
    CadError::CorruptData(format!("{ERR_MALFORMED_HEADER}: {message}"))
}
/// Parse the header and return it with the payload's byte offset.
pub(crate) fn parse_header(bytes: &[u8]) -> CadResult<(Header, usize)> {
    let mut cursor = LineCursor::new(bytes);
    let first = cursor
        .next_line()
        .ok_or_else(|| malformed("empty file, expected the 'ply' magic line"))?;
    if header_text(first, 1)?.trim() != "ply" {
        return Err(malformed("file does not start with the 'ply' magic line"));
    }

    let mut encoding: Option<Encoding> = None;
    let mut elements: Vec<HeaderElement> = Vec::new();
    let mut ended = false;
    let mut line_number = 1usize;

    while let Some(line) = cursor.next_line() {
        line_number += 1;
        let text = header_text(line, line_number)?.trim();
        if text.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = text.split_whitespace().collect();
        match tokens[0] {
            "comment" | "obj_info" => {}
            "format" => {
                if tokens.len() != 3 {
                    return Err(malformed(format!(
                        "line {line_number}: 'format' expects '<encoding> 1.0'"
                    )));
                }
                if encoding.is_some() {
                    return Err(malformed(format!(
                        "line {line_number}: duplicate 'format' line"
                    )));
                }
                if tokens[2] != "1.0" {
                    return Err(CadError::CorruptData(format!(
                        "{ERR_UNSUPPORTED_FORMAT}: PLY version '{}' is not supported; only 1.0 is read",
                        tokens[2]
                    )));
                }
                encoding = Some(match tokens[1] {
                    "ascii" => Encoding::Ascii,
                    "binary_little_endian" => Encoding::BinaryLittleEndian,
                    "binary_big_endian" => Encoding::BinaryBigEndian,
                    other => {
                        return Err(CadError::CorruptData(format!(
                        "{ERR_UNSUPPORTED_FORMAT}: 'format {other} 1.0' is not a PLY 1.0 encoding"
                    )))
                    }
                });
            }
            "element" => {
                if encoding.is_none() {
                    return Err(malformed(format!(
                        "line {line_number}: 'element' appears before 'format'"
                    )));
                }
                if tokens.len() != 3 {
                    return Err(malformed(format!(
                        "line {line_number}: 'element' expects '<name> <count>'"
                    )));
                }
                let name = tokens[1].to_string();
                if name.is_empty() {
                    return Err(malformed(format!(
                        "line {line_number}: element name is empty"
                    )));
                }
                if elements.iter().any(|element| element.name == name) {
                    return Err(malformed(format!(
                        "line {line_number}: duplicate element '{name}'"
                    )));
                }
                let count = tokens[2].parse::<usize>().map_err(|_| {
                    malformed(format!(
                        "line {line_number}: element count '{}' is not a non-negative integer",
                        tokens[2]
                    ))
                })?;
                elements.push(HeaderElement {
                    name,
                    count,
                    properties: Vec::new(),
                });
            }
            "property" => {
                let Some(element) = elements.last_mut() else {
                    return Err(malformed(format!(
                        "line {line_number}: 'property' appears before any 'element'"
                    )));
                };
                let (name, kind) = if tokens.len() == 5 && tokens[1] == "list" {
                    let count = ScalarType::from_name(tokens[2]).ok_or_else(|| {
                        CadError::CorruptData(format!(
                            "{ERR_UNSUPPORTED_PROPERTY_TYPE}: PLY list count type '{}' is unknown",
                            tokens[2]
                        ))
                    })?;
                    if !count.is_integer() {
                        return Err(CadError::CorruptData(format!(
                            "{ERR_UNSUPPORTED_PROPERTY_TYPE}: PLY list count type '{}' is not an integer",
                            tokens[2]
                        )));
                    }
                    let item = ScalarType::from_name(tokens[3]).ok_or_else(|| {
                        CadError::CorruptData(format!(
                            "{ERR_UNSUPPORTED_PROPERTY_TYPE}: PLY list item type '{}' is unknown",
                            tokens[3]
                        ))
                    })?;
                    (tokens[4].to_string(), PropertyKind::List { count, item })
                } else if tokens.len() == 3 {
                    let scalar = ScalarType::from_name(tokens[1]).ok_or_else(|| {
                        CadError::CorruptData(format!(
                            "{ERR_UNSUPPORTED_PROPERTY_TYPE}: PLY scalar type '{}' is unknown",
                            tokens[1]
                        ))
                    })?;
                    (tokens[2].to_string(), PropertyKind::Scalar(scalar))
                } else {
                    return Err(malformed(format!(
                        "line {line_number}: 'property' expects '<type> <name>' or 'list <count-type> <item-type> <name>'"
                    )));
                };
                if name.is_empty() {
                    return Err(malformed(format!(
                        "line {line_number}: property name is empty"
                    )));
                }
                if element
                    .properties
                    .iter()
                    .any(|property| property.name == name)
                {
                    return Err(malformed(format!(
                        "line {line_number}: duplicate property '{name}' on element '{}'",
                        element.name
                    )));
                }
                element.properties.push(HeaderProperty { name, kind });
            }
            "end_header" => {
                if tokens.len() != 1 {
                    return Err(malformed(format!(
                        "line {line_number}: 'end_header' takes no arguments"
                    )));
                }
                ended = true;
                break;
            }
            other => {
                return Err(malformed(format!(
                    "line {line_number}: unsupported header directive '{other}'"
                )))
            }
        }
    }

    if !ended {
        return Err(CadError::CorruptData(format!(
            "{ERR_MISSING_END_HEADER}: header ended before an 'end_header' line"
        )));
    }
    let encoding = encoding.ok_or_else(|| malformed("header has no 'format' line"))?;
    if elements.is_empty() {
        return Err(malformed("header declares no elements"));
    }
    Ok((Header { encoding, elements }, cursor.pos))
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum ScalarValue {
    Int(i64),
    Float(f64),
}

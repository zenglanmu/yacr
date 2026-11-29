#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable diagnostic code: an n-gon was fan-triangulated.
pub const DIAG_NGON_FAN: &str = "import.off.ngon_fan_triangulated";
/// Stable diagnostic code: a face had fewer than three corners and was skipped.
pub const DIAG_FACE_TOO_FEW_VERTICES: &str = "import.off.face_too_few_vertices";
/// Stable diagnostic code: a degenerate triangle was dropped.
pub const DIAG_DEGENERATE_TRIANGLE: &str = "import.off.degenerate_triangle";
/// Stable diagnostic code: declared vertex colours were unusable and dropped.
pub const DIAG_COLORS_DROPPED: &str = "import.off.colors_dropped";
/// Stable diagnostic code: an alpha channel was present but is not stored.
pub const DIAG_ALPHA_DROPPED: &str = "import.off.alpha_dropped";
/// Stable diagnostic code: face colours are present but the mesh has no channel.
pub const DIAG_FACE_COLOR_NOT_IMPORTED: &str = "import.off.face_color_not_imported";
/// Stable refusal code: the file is not ASCII.
pub const ERR_NON_ASCII: &str = "import.off.non_ascii";
/// Stable refusal code: a known but unsupported OFF variant prefix.
pub const ERR_VARIANT_REFUSED: &str = "import.off.variant_refused";
/// Stable refusal code: the OFF grammar is malformed.
pub const ERR_MALFORMED_HEADER: &str = "import.off.malformed_header";
/// Stable refusal code: fewer lines than the declared counts.
pub const ERR_TRUNCATED: &str = "import.off.truncated_payload";
/// Stable refusal code: non-comment data follows the declared elements.
pub const ERR_TRAILING_DATA: &str = "import.off.trailing_data";
/// Stable refusal code: a vertex coordinate is not finite.
pub const ERR_NON_FINITE: &str = "import.off.non_finite_coordinate";
/// Stable refusal code: a face index is outside the vertex list.
pub const ERR_INDEX_RANGE: &str = "import.off.face_index_out_of_range";
/// The OFF entity `type_key` reported in capabilities and stored rows.
pub const OFF_MESH_TYPE_KEY: &str = "OffMesh";
/// The OFF importer.
#[derive(Default)]
pub struct OffImporter;
impl OffImporter {
    pub fn new() -> Self {
        Self
    }
}
impl Importer for OffImporter {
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
                "OFF is one mesh entity, over the 0 entity import limit".into(),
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
            OFF_MESH_TYPE_KEY,
            "OFF",
        )
    }
}
pub(crate) fn malformed(message: impl std::fmt::Display) -> CadError {
    CadError::CorruptData(format!("{ERR_MALFORMED_HEADER}: {message}"))
}
pub(crate) struct OffLine<'a> {
    pub(crate) number: usize,
    pub(crate) text: &'a str,
}
/// Split into non-blank, comment-stripped lines. Comments (`#`) may appear on
/// their own or after data; blank lines are ignored.
pub(crate) fn lines(bytes: &[u8]) -> CadResult<Vec<OffLine<'_>>> {
    if !bytes.is_ascii() {
        return Err(CadError::CorruptData(format!(
            "{ERR_NON_ASCII}: OFF is an ASCII format; the input contains non-ASCII bytes"
        )));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| CadError::CorruptData(format!("{ERR_NON_ASCII}: input is not UTF-8")))?;
    let mut out = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let content = raw.split('#').next().unwrap_or("").trim();
        if content.is_empty() {
            continue;
        }
        out.push(OffLine {
            number: index + 1,
            text: content,
        });
    }
    Ok(out)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variant {
    Plain,
    Color,
}
pub(crate) fn parse_variant(line: &OffLine<'_>) -> CadResult<Variant> {
    let mut tokens = line.text.split_whitespace();
    let Some(prefix) = tokens.next() else {
        return Err(malformed("empty variant line"));
    };
    if tokens.next().is_some() {
        return Err(malformed(format!(
            "line {}: the variant line must contain only 'OFF' or 'COFF'",
            line.number
        )));
    }
    match prefix {
        "OFF" => Ok(Variant::Plain),
        "COFF" => Ok(Variant::Color),
        other if OFF_FAMILY_PREFIXES.contains(&other) => Err(CadError::CorruptData(format!(
            "{ERR_VARIANT_REFUSED}: OFF variant '{other}' is not supported; only OFF and COFF are read"
        ))),
        other => Err(malformed(format!(
            "line {}: unsupported OFF variant '{other}'",
            line.number
        ))),
    }
}
pub(crate) fn parse_count(token: &str, line: usize, field: &str) -> CadResult<usize> {
    token.parse::<usize>().map_err(|_| {
        malformed(format!(
            "line {line}: {field} '{token}' is not a non-negative integer"
        ))
    })
}
pub(crate) fn coordinate(token: &str, line: usize, axis: &str) -> CadResult<f64> {
    let value = token.parse::<f64>().map_err(|_| {
        malformed(format!(
            "line {line}: {axis} coordinate '{token}' is not a number"
        ))
    })?;
    if !value.is_finite() {
        return Err(CadError::CorruptData(format!(
            "{ERR_NON_FINITE}: line {line} has a non-finite {axis} coordinate"
        )));
    }
    Ok(value)
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum ColorDecision {
    Color([u8; 3]),
    Ambiguous,
    Invalid,
}
/// Decide whether a colour triple is integer 0-255 or float 0-1.
///
/// A triple whose every value is an integer 0/1 is genuinely ambiguous (both
/// readings are valid), so it is dropped and reported instead of guessed. A
/// fractional triple is float if every channel is in `[0, 1]`; integer values
/// above 1 are 0-255. Anything else is invalid.
pub(crate) fn decide_color(values: [f64; 3]) -> ColorDecision {
    if values
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0 || *value > 255.0)
    {
        return ColorDecision::Invalid;
    }
    let all_integral = values.iter().all(|value| value.fract() == 0.0);
    if all_integral {
        if values.iter().any(|value| *value > 1.0) {
            return ColorDecision::Color([values[0] as u8, values[1] as u8, values[2] as u8]);
        }
        return ColorDecision::Ambiguous;
    }
    if values.iter().all(|value| *value <= 1.0) {
        return ColorDecision::Color([
            (values[0] * 255.0).round() as u8,
            (values[1] * 255.0).round() as u8,
            (values[2] * 255.0).round() as u8,
        ]);
    }
    ColorDecision::Invalid
}

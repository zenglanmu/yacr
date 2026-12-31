#![allow(unused_imports, unused_macros)]
use super::*;

/// Bounded limits applied while decoding untrusted data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeLimits {
    pub max_bytes: usize,
    pub max_records: usize,
    pub max_vertices: usize,
    pub max_stack_depth: usize,
    /// Deepest nesting of transform pushes (record types 29 and 30) before a
    /// matching pop (type 31). Matches acadrust 0.7.0's
    /// `MAX_PROXY_TRANSFORM_DEPTH`; a stream that nests deeper is rejected
    /// rather than replayed with untrusted state.
    pub max_transform_depth: usize,
}
impl Default for DecodeLimits {
    fn default() -> Self {
        DecodeLimits {
            max_bytes: 16 * 1024 * 1024,
            max_records: 200_000,
            max_vertices: 5_000_000,
            max_stack_depth: 64,
            max_transform_depth: 16,
        }
    }
}
/// Provenance of a proxy capture, recorded before decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxySource {
    pub handle: String,
    pub class_name: String,
    pub application: Option<String>,
    pub dwg_version: String,
}
/// One raw proxy record handed to a decoder.
#[derive(Debug, Clone, Copy)]
pub struct ProxyRecord<'a> {
    pub record_type: u32,
    pub data: &'a [u8],
}
/// A record that could not be decoded with evidence, kept verbatim.
///
/// The raw payload is retained so a caller (or an evidence collector) can
/// inspect it later without re-parsing the cache; nothing here is interpreted
/// as geometry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedRecord {
    pub record_type: u32,
    /// Why the record was rejected (unknown opcode, malformed payload, limit).
    pub reason: String,
    /// The exact payload bytes after the 8-byte record header.
    pub data: Vec<u8>,
}
/// A record whose layout decoded with evidence but whose effect this build
/// cannot render.
///
/// Unlike [`UnsupportedRecord`], the record was understood: replay continues
/// (later records stay trustworthy), the payload is kept verbatim for later
/// evidence collection, and the stream's completeness is downgraded to
/// [`Completeness::Partial`] with the record's named reason. Typical cases are
/// trait/state instructions (colour, layer, clip, transform) that have no
/// render target in the decoded proxy geometry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetainedRecord {
    pub record_type: u32,
    /// Short source name of the record (for example `PlotStyleName`).
    pub name: String,
    /// The named reason recorded in the stream's `Partial` completeness.
    pub reason: String,
    /// The exact payload bytes after the 8-byte record header.
    pub data: Vec<u8>,
}
/// Replay state carried across records.
#[derive(Debug, Clone)]
pub struct ReplayState {
    pub transform: Transform3,
    pub rgba: [u8; 4],
    pub fill: bool,
    /// False once an unknown or malformed opcode makes later state untrusted.
    pub state_reliable: bool,
    /// Current nesting depth of transform pushes (types 29/30) minus pops (31).
    pub transform_depth: usize,
    /// Records decoded with evidence but kept as data only (no render target).
    pub retained: Vec<RetainedRecord>,
    /// Distinct named reasons why the decoded stream is not fully applied.
    pub partial: Vec<String>,
}
impl Default for ReplayState {
    fn default() -> Self {
        ReplayState {
            transform: Transform3::identity(),
            rgba: [255, 255, 255, 255],
            fill: true,
            state_reliable: true,
            transform_depth: 0,
            retained: Vec::new(),
            partial: Vec::new(),
        }
    }
}
impl ReplayState {
    /// Record a named `Partial` reason once (duplicates are collapsed).
    ///
    /// Decoders call this for a record whose layout decoded but whose effect
    /// has no render target; the replay then reports `Partial` instead of
    /// claiming `Complete`.
    pub fn note_partial(&mut self, reason: &str) {
        if !self.partial.iter().any(|existing| existing == reason) {
            self.partial.push(reason.to_string());
        }
    }
}
/// Result of replaying a proxy metafile.
#[derive(Debug, Clone, PartialEq)]
pub struct ProxyOutput {
    pub geometry: Vec<SemanticGeometry>,
    pub completeness: Completeness,
    pub diagnostics: Vec<Diagnostic>,
    /// Records rejected while replaying, with their raw payloads retained.
    ///
    /// Empty means every record present was decoded with evidence (which may
    /// still be [`Completeness::Missing`] if the cache itself was empty).
    pub unsupported: Vec<UnsupportedRecord>,
    /// Records decoded with evidence but kept as data only (no render target).
    ///
    /// Non-empty generally accompanies a `Partial` completeness verdict; the
    /// payloads are preserved verbatim and never interpreted as geometry.
    pub retained: Vec<RetainedRecord>,
}
impl ProxyOutput {
    pub fn empty_missing(reason: impl Into<String>) -> Self {
        ProxyOutput {
            geometry: Vec::new(),
            completeness: Completeness::Missing(vec![reason.into()]),
            diagnostics: Vec::new(),
            unsupported: Vec::new(),
            retained: Vec::new(),
        }
    }
}
/// A pluggable, evidence-based opcode decoder (spec §17.1 registry item).
pub trait ProxyRecordDecoder {
    fn registration(&self) -> Registration;
    fn decode(
        &self,
        record: &ProxyRecord<'_>,
        state: &mut ReplayState,
        limits: &DecodeLimits,
    ) -> CadResult<Vec<SemanticGeometry>>;
}
/// The opcodes acadrust itself types (legacy 21/36 plus the 0.7.0 typed
/// command records), and therefore evidence-backed.
#[derive(Debug, Default, Clone, Copy)]
pub struct KnownOpcodeDecoder;
impl KnownOpcodeDecoder {
    pub const FILL_OFF: u32 = 21;
    pub const UNICODE_TEXT: u32 = 36;
    /// Fixed prefix size of a type-36 record: 3 vectors + 3 f64.
    pub(crate) const UNICODE_TEXT_FIXED: usize = 96;
}
impl ProxyRecordDecoder for KnownOpcodeDecoder {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "yacr.proxy.known_opcodes".into(),
            version: 1,
            priority: 100,
            entity_types: vec!["ACAD_PROXY_ENTITY".into()],
            capabilities: vec![
                "FillOff".into(),
                "UnicodeText".into(),
                "TypedProxyCommands".into(),
            ],
        }
    }

    fn decode(
        &self,
        record: &ProxyRecord<'_>,
        state: &mut ReplayState,
        limits: &DecodeLimits,
    ) -> CadResult<Vec<SemanticGeometry>> {
        if record.data.len() > limits.max_bytes {
            return Err(CadError::CorruptData(
                "proxy record exceeds byte limit".into(),
            ));
        }
        match record.record_type {
            Self::FILL_OFF => {
                // acadrust 0.6.3 only types type 21 as FillOff when the payload
                // is empty; a non-empty payload is `Unknown` there, so we must
                // not silently drop the bytes or treat it as a decoded fill-off.
                if !record.data.is_empty() {
                    return Err(CadError::Unsupported(
                        "type 21 is only FillOff when its payload is empty".into(),
                    ));
                }
                state.fill = false;
                Ok(Vec::new())
            }
            Self::UNICODE_TEXT => {
                let t = decode_unicode_text(record.data)?;
                Ok(vec![SemanticGeometry::Text {
                    text: t.0,
                    position: t.1,
                    // StyleId(0) is the default text style resolved by the
                    // representation layer; proxy text carries no style handle.
                    style: StyleId(0),
                    height: t.2,
                    rotation: t.3,
                    font: None,
                    h_align: TextAlignH::Left,
                    v_align: TextAlignV::Baseline,
                    // Proxy text records carry no width boundary.
                    wrap_width: None,
                    // Proxy text records carry no width stretch.
                    width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
                    // Proxy text records carry no line-spacing groups.
                    line_spacing: cad_domain::TextLineSpacing::default(),
                    mirrored: false,
                }])
            }
            other => match crate::records::decode(other, record.data, state, limits) {
                Some(result) => result,
                None => Err(CadError::Unsupported(format!(
                    "proxy opcode {other} has no evidence-backed decoder"
                ))),
            },
        }
    }
}
/// Decode `(text, position, height, rotation)` from a type-36 record.
///
/// The layout is exactly acadrust 0.6.3's: `position`/`normal`/`direction`
/// vectors at 0/24/48, then `height`/`width_factor`/`oblique_angle` at
/// 72/80/88, then little-endian UTF-16 units terminated by `0x0000` (and, in
/// acadrust's encoder, 4-byte alignment padding). This decoder is deliberately
/// stricter than acadrust's `Option` fallback:
///
/// * a missing/absent terminator or an odd trailing byte is rejected instead of
///   being silently truncated;
/// * invalid UTF-16 (unpaired surrogates) is rejected instead of being lossily
///   replaced;
/// * non-finite fixed fields are rejected;
/// * the payload must be the exact 4-byte-aligned form acadrust 0.7.0's checked
///   decoder accepts (`decode_unicode_text` pads the record to a multiple of 4
///   bytes), so extra bytes after the padding are corrupt rather than ignored.
///
/// Each rejection becomes `CorruptData`, which `replay` records as an
/// unsupported record with the raw bytes retained.
pub(crate) fn decode_unicode_text(data: &[u8]) -> CadResult<(String, Point3, f64, f64)> {
    const FIXED: usize = KnownOpcodeDecoder::UNICODE_TEXT_FIXED;
    if data.len() < FIXED + 2 {
        return Err(CadError::CorruptData(
            "Unicode text record is truncated".into(),
        ));
    }
    // acadrust 0.7.0's checked decoder validates all twelve fixed f64 fields
    // (position, normal, direction, height, width factor, oblique angle) as
    // finite; the previous decoder checked only position and height.
    for offset in (0..FIXED).step_by(8) {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&data[offset..offset + 8]);
        if !f64::from_le_bytes(bytes).is_finite() {
            return Err(CadError::CorruptData(
                "Unicode text has a non-finite field".into(),
            ));
        }
    }
    let f = |off: usize| -> f64 {
        let mut b = [0u8; 8];
        b.copy_from_slice(&data[off..off + 8]);
        f64::from_le_bytes(b)
    };
    let position = Point3 {
        x: f(0),
        y: f(8),
        z: f(16),
    };
    // bytes 24..48 normal (retained by acadrust; unused for 2D placement),
    // 48..72 direction.
    let direction = Point3 {
        x: f(48),
        y: f(56),
        z: f(64),
    };
    let height = f(72);
    // width_factor at 80, oblique at 88 (reserved for later style support).

    let tail = &data[FIXED..];
    if !tail.len().is_multiple_of(2) {
        return Err(CadError::CorruptData(
            "Unicode text has an odd number of tail bytes".into(),
        ));
    }
    let units: Vec<u16> = tail
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let terminator = units.iter().position(|u| *u == 0).ok_or_else(|| {
        CadError::CorruptData("Unicode text is missing its 0x0000 terminator".into())
    })?;
    // The padded payload length is `align4(FIXED + 2 * (terminator + 1))`,
    // matching acadrust 0.7.0's checked validator. Any other length is a
    // corrupt record (trailing garbage or missing padding).
    let text_end = FIXED + 2 * (terminator + 1);
    let padded_end = text_end
        .checked_add(3)
        .map(|end| end & !3)
        .ok_or_else(|| CadError::CorruptData("Unicode text length overflows".into()))?;
    if data.len() != padded_end {
        return Err(CadError::CorruptData(format!(
            "Unicode text payload is {} bytes; the padded record must be {padded_end} bytes",
            data.len()
        )));
    }
    let text = String::from_utf16(&units[..terminator])
        .map_err(|_| CadError::CorruptData("Unicode text has invalid UTF-16".into()))?;

    let rotation = direction.y.atan2(direction.x);
    Ok((text, position, height, rotation))
}
/// Replays a proxy metafile through a chain of decoders.
pub struct ProxyPlayer {
    pub limits: DecodeLimits,
    pub(crate) decoders: Vec<Box<dyn ProxyRecordDecoder>>,
}
impl Default for ProxyPlayer {
    fn default() -> Self {
        Self::new(DecodeLimits::default())
    }
}

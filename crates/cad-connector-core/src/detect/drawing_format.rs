#![allow(unused_imports, unused_macros)]
use super::*;

/// One supported on-disk drawing format.
///
/// `Step` and `Ifc` share the ISO 10303-21 container. They are kept distinct
/// because the STEP adapter must never be handed IFC bytes: IFC has its own
/// entity schema and a later importer owns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingFormat {
    Dwg,
    Dxf,
    Step,
    Ifc,
    Obj,
    Stl,
    Ply,
    Off,
    /// glTF 2.0: either the binary `.glb` container (fixed `glTF` + version-2
    /// header) or a JSON `.gltf` document that carries the required `asset`
    /// object with a `version`. Both spellings are one connector.
    Gltf,
    /// Bentley DGN V7 (ISFF), identified by its fixed design-file header.
    /// V8 is an OLE compound file and shares [`DrawingFormat::Ole`]; the DGN
    /// adapter's `sniff` recognizes its `Dgn~H` stream.
    Dgn,
    /// An OLE/CFB container with more than one possible owner: a Revit project
    /// (`.rvt`/`.rte`), a Revit family (`.rfa`/`.rft`) or a MicroStation DGN V8
    /// file. The dispatcher asks the DGN adapter's `sniff` (which reads the CFB
    /// directory for `Dgn~H`) and routes to RVT otherwise; each adapter then
    /// refuses what it cannot read by name.
    Ole,
    /// A SketchUp model (`.skp`), in either container the reader models: the
    /// MFC `CArchive` stream of releases 3–8 and 2013–2020, or the ZIP/tagged
    /// record container of 2026 and 2027. The SKP adapter refuses a release it
    /// cannot place, and refuses edge-only files by name.
    Skp,
    Unknown,
}
impl DrawingFormat {
    /// Stable human-readable name used in refusal messages.
    pub fn label(self) -> &'static str {
        match self {
            DrawingFormat::Dwg => "DWG",
            DrawingFormat::Dxf => "DXF",
            DrawingFormat::Step => "STEP (ISO 10303-21)",
            DrawingFormat::Ifc => "IFC (ISO 10303-21)",
            DrawingFormat::Obj => "Wavefront OBJ",
            DrawingFormat::Stl => "STL",
            DrawingFormat::Ply => "PLY (Polygon File Format)",
            DrawingFormat::Off => "OFF (Object File Format)",
            DrawingFormat::Gltf => "glTF 2.0 (.gltf/.glb)",
            DrawingFormat::Dgn => "Bentley DGN V7 (MicroStation)",
            DrawingFormat::Ole => "OLE compound file (Revit or DGN V8)",
            DrawingFormat::Skp => "SketchUp (.skp)",
            DrawingFormat::Unknown => "unknown",
        }
    }
}
/// Identify the format of an untrusted byte stream.
///
/// Order matters only for readability: a DWG signature can never be a DXF
/// section stream, and neither starts with an ISO 10303-21 exchange header.
///
/// The SKP probe runs first because it is a fixed 32-byte signature — cheaper
/// than the OLE/CFB and `AC10xx` sniffs — and no other format starts with
/// `FF FE FF`, so putting it first cannot shadow an arm. The glTF arm runs
/// before the magic-less mesh formats: a GLB has its own header and a JSON
/// `.gltf` starts with `{`, which no later arm claims.
pub fn detect_format(bytes: &[u8]) -> DrawingFormat {
    if looks_like_skp(bytes) {
        DrawingFormat::Skp
    } else if looks_like_dgn(bytes) {
        DrawingFormat::Dgn
    } else if looks_like_ole(bytes) {
        DrawingFormat::Ole
    } else if looks_like_dwg(bytes) {
        DrawingFormat::Dwg
    } else if looks_like_dxf(bytes) {
        DrawingFormat::Dxf
    } else if looks_like_step(bytes) {
        if ifc_schema(bytes).is_some() {
            DrawingFormat::Ifc
        } else {
            DrawingFormat::Step
        }
    } else if looks_like_gltf(bytes) {
        DrawingFormat::Gltf
    } else if looks_like_stl(bytes) {
        DrawingFormat::Stl
    } else if looks_like_ply(bytes) {
        DrawingFormat::Ply
    } else if looks_like_off(bytes) {
        DrawingFormat::Off
    } else if looks_like_obj(bytes) {
        DrawingFormat::Obj
    } else {
        DrawingFormat::Unknown
    }
}
/// The IFC schema named by an ISO 10303-21 `FILE_SCHEMA` record, if any.
///
/// IFC files are also `ISO-10303-21;`, so the exchange header alone cannot tell
/// them from AP203/AP214/AP242. The `FILE_SCHEMA` record is the discriminator;
/// only the three IFC schema families (`IFC2X3`, `IFC4`, `IFC4X3`) and their
/// `_ADDn`/`_FINAL` extensions are recognised. The scan is bounded because it
/// runs before the file-size limit.
pub fn ifc_schema(bytes: &[u8]) -> Option<String> {
    let record = step_file_schema(bytes)?;
    let upper = record.to_ascii_uppercase();
    const IFC_SCHEMAS: &[&str] = &["IFC2X3", "IFC4", "IFC4X3"];
    IFC_SCHEMAS
        .iter()
        .any(|schema| upper.contains(schema))
        .then(|| record.trim().to_string())
}
/// The raw `FILE_SCHEMA` record text of an ISO 10303-21 byte stream.
///
/// Returns `None` when the header record is missing or outside the bounded
/// sniff window. This is a header read, not a Part 21 parse.
pub fn step_file_schema(bytes: &[u8]) -> Option<String> {
    const SNIFF_BYTES: usize = 256 * 1024;
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(SNIFF_BYTES)]);
    let upper = prefix.to_ascii_uppercase();
    let at = upper.find("FILE_SCHEMA")?;
    let tail = &prefix[at..];
    let end = tail.find(';')?;
    Some(tail[..end].to_string())
}
/// ISO 10303-21 requires the exchange header to be the first record. BOMs and
/// leading whitespace are tolerated; no other prefix is accepted.
pub(crate) fn looks_like_step(bytes: &[u8]) -> bool {
    const SNIFF_BYTES: usize = 256;
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(SNIFF_BYTES)]);
    prefix
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with("ISO-10303-21;")
}
/// The fixed 32-byte `.skp` header: a `FF FE FF <len:u8>` UTF-16LE string
/// record whose text is always the document type `SketchUp Model`.
///
/// The `.skp` header is two such string records (document type, then version),
/// then a 16-byte per-model GUID. Only the first record is the signature: it is
/// 14 code units, so the marker plus the text is exactly 32 bytes. The version
/// record is deliberately **not** part of the probe — which release a file is
/// (and whether it is `Verified` or `Unverified`) is the adapter's answer, not
/// detection's. Both containers (the MFC stream and the ZIP/tagged-record one)
/// start with this same record.
pub(crate) fn looks_like_skp(bytes: &[u8]) -> bool {
    const DOCUMENT_TYPE: &str = "SketchUp Model";
    const HEADER_LEN: usize = 4 + DOCUMENT_TYPE.len() * 2;
    if bytes.len() < HEADER_LEN {
        return false;
    }
    if bytes[..4] != [0xFF, 0xFE, 0xFF, DOCUMENT_TYPE.len() as u8] {
        return false;
    }
    DOCUMENT_TYPE
        .encode_utf16()
        .enumerate()
        .all(|(index, unit)| {
            let at = 4 + index * 2;
            bytes[at..at + 2] == unit.to_le_bytes()
        })
}
/// The fixed DGN V7 design-file header.
///
/// Two exact 4-byte forms are accepted, both from the published ISFF record
/// header: a 2D/3D design file starts `08 09 FE 02` / `C8 09 FE 02` (the first
/// byte encodes dimension) and a cell library starts `08 05 17 00`. This is the
/// V7 container only; V8 is a CFB and is answered by [`looks_like_ole`] plus the
/// DGN adapter's own `sniff`.
pub(crate) fn looks_like_dgn(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    bytes[..4] == [0x08, 0x05, 0x17, 0x00]
        || (bytes[0] == 0x08 || bytes[0] == 0xC8) && bytes[1..4] == [0x09, 0xFE, 0x02]
}
/// The OLE/CFB magic that every `.rvt`, `.rte`, `.rfa`, `.rft` and DGN V8 file
/// starts with.
///
/// It is deliberately the container signature only: a family is refused by the
/// RVT adapter (`import.rvt.family_no_geometry`), not by detection, because the
/// importer sees bytes and not a file extension.
pub(crate) fn looks_like_ole(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])
}
pub(crate) fn looks_like_dwg(bytes: &[u8]) -> bool {
    bytes.len() >= 6 && &bytes[0..2] == b"AC" && bytes[2..6].iter().all(|b| b.is_ascii_digit())
}
pub(crate) fn looks_like_dxf(bytes: &[u8]) -> bool {
    bytes.starts_with(b"AutoCAD Binary DXF\r\n\x1a\0") || {
        let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
        let mut lines = prefix.lines().map(str::trim);
        matches!((lines.next(), lines.next()), (Some("0"), Some("SECTION")))
    }
}
/// Wavefront OBJ directives that may legally open a file.
///
/// Facets (`f`) are included because a file may legally start with them; the
/// rest are the object/geometry/group/material declarations OBJ producers emit
/// before geometry.
pub(crate) const OBJ_OPENING_DIRECTIVES: &[&str] =
    &["v", "vt", "vn", "o", "g", "s", "usemtl", "mtllib", "f"];
/// glTF 2.0 in either container the adapter reads: binary `.glb` or JSON
/// `.gltf`.
///
/// A GLB is a 12-byte header (`glTF` magic, little-endian version, total length),
/// so the version must be exactly `2`; version 1 is a different format. A JSON
/// `.gltf` must be a JSON **object** whose first 8 KiB carries both `"asset"` and
/// `"version"` — the required top-level block — and anything that is not JSON is
/// never matched. This is a bounded header read, not a parse.
pub(crate) fn looks_like_gltf(bytes: &[u8]) -> bool {
    if bytes.starts_with(b"glTF") {
        return bytes.len() >= 12
            && u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) == 2;
    }
    const SNIFF_BYTES: usize = 8 * 1024;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let start = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let window = &bytes[start..bytes.len().min(start + SNIFF_BYTES)];
    window.starts_with(b"{") && contains(window, b"\"asset\"") && contains(window, b"\"version\"")
}
pub(crate) fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
/// STL has no magic. A binary file is recognised by its standard layout (80-byte
/// header + little-endian facet count whose `84 + 50*count` length matches);
/// ASCII STL must begin with the exact `solid ` prefix the reader probes for.
pub(crate) fn looks_like_stl(bytes: &[u8]) -> bool {
    if bytes.len() >= 84 {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
        let expected = 84u64.saturating_add(u64::from(count).saturating_mul(50));
        if count > 0 && expected == bytes.len() as u64 {
            return true;
        }
    }
    String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).starts_with("solid ")
}
/// PLY has a single-line magic (`ply`) with no other header requirement this
/// sniffer can afford to check. The first line must be exactly `ply`; anything
/// else is left to the OFF/OBJ probes or `Unknown`.
pub(crate) fn looks_like_ply(bytes: &[u8]) -> bool {
    const SNIFF_BYTES: usize = 64;
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(SNIFF_BYTES)]);
    prefix
        .trim_start_matches('\u{feff}')
        .lines()
        .next()
        .map(str::trim)
        == Some("ply")
}
/// The OFF-family prefixes this repository knows by name.
///
/// `OFF` and `COFF` are read; the rest are recognised here only so the OFF
/// adapter can refuse them by name (`import.off.variant_refused`) instead of
/// letting them fall through to the generic unsupported-input message. Detection
/// is an exact first-token match, never a suffix guess.
pub const OFF_FAMILY_PREFIXES: &[&str] = &[
    "OFF", "COFF", "NOFF", "CNOFF", "STOFF", "4OFF", "4NOFF", "4COFF",
];
pub(crate) fn looks_like_off(bytes: &[u8]) -> bool {
    const SNIFF_BYTES: usize = 4096;
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(SNIFF_BYTES)]);
    for raw in prefix.lines().take(32) {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let token = line.split_whitespace().next().unwrap_or("");
        return OFF_FAMILY_PREFIXES.contains(&token);
    }
    false
}
pub(crate) fn looks_like_obj(bytes: &[u8]) -> bool {
    // Sniff only a bounded prefix: this runs before the file-size limit is
    // applied, so it must not scan an arbitrary blob. Comments and blank lines
    // are skipped, exactly as a reader would.
    const SNIFF_BYTES: usize = 64 * 1024;
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(SNIFF_BYTES)]);
    for raw in prefix.lines() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let directive = line.split_whitespace().next().unwrap_or("");
        return OBJ_OPENING_DIRECTIVES.contains(&directive);
    }
    false
}

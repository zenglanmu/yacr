//! Evidence-backed decoders for the typed proxy-graphics records of acadrust
//! 0.7.0 (`ProxyGraphicCommand`).
//!
//! Layout reference (public upstream source): `acadrust-0.7.0/src/entities/
//! proxy_graphics/records.rs` and `lwpolyline.rs`. Coordinates stay source
//! values; the only mapping performed here is the documented OCS-to-world
//! arbitrary-axis frame for a lightweight polyline.
//!
//! Two kinds of records decode here:
//!
//! * **geometry records** produce a domain [`SemanticGeometry`] when the shape
//!   is unambiguous (Circle, Polyline, Mesh, Shell, XLine, Ray, LwPolyline).
//!   Mesh/Shell are saved display geometry, never an exact B-Rep, and XLine/Ray
//!   are infinite constructs reduced to their stored defining segment; those
//!   records add a named `Partial` reason. LwPolyline adds `Partial` reasons for
//!   the fields this build does not model (taper, thickness, vertex ids).
//! * **data-only records** (traits, clip/transform state, legacy text, polygon,
//!   arc and three-point circle commands, styled text, compatibility control)
//!   are fully validated against the documented layout, retained verbatim in
//!   [`ReplayState::retained`], and recorded as a named `Partial` reason because
//!   they have no render target here. They are never silently reported as
//!   `Complete`.
//!
//! Any payload that does not match its documented layout is
//! `CadError::CorruptData`: replay then stops, retains the raw bytes as an
//! unsupported record, and never emits guessed geometry.

use cad_domain::{CadResult, SemanticGeometry};

use crate::{DecodeLimits, ReplayState};

mod input;
mod lwpolyline;
mod mesh;
mod text;

use input::{corrupt, read_point_count, retain, Input};
use lwpolyline::decode_lwpolyline;
use mesh::{decode_mesh, decode_shell};
use text::{decode_legacy_text, decode_styled_unicode_text};

// Named reasons for data-only records. The strings are part of the `Partial`
// verdict and of `docs/proxy-support.md`, so keep them in one place.
pub(crate) const EXTENTS_RETAINED: &str =
    "proxy record type 1 (Extents) is retained as data only; it is metadata and does not draw geometry";
pub(crate) const CIRCLE3_RETAINED: &str =
    "proxy record type 3 (Circle3) is decoded and retained as data only; a three-point circle is not converted to geometry";
pub(crate) const CIRCULAR_ARC_RETAINED: &str =
    "proxy record type 4 (CircularArc) is decoded and retained as data only; proxy arc records are not rendered";
pub(crate) const CIRCULAR_ARC3_RETAINED: &str =
    "proxy record type 5 (CircularArc3) is decoded and retained as data only; proxy arc records are not rendered";
pub(crate) const POLYGON_RETAINED: &str =
    "proxy record type 7 (Polygon) is decoded and retained as data only; filled polygon records are not rendered";
pub(crate) const LEGACY_TEXT_RETAINED: &str =
    "proxy record type 10/11 (LegacyText) carries codepage-dependent text bytes; retained as data without decoding text";
pub(crate) const COLOR_INDEX_RETAINED: &str =
    "proxy record type 14 (ColorIndex) is retained as data only; decoded proxy geometry has no colour render target";
pub(crate) const LAYER_INDEX_RETAINED: &str =
    "proxy record type 16 (LayerIndex) is retained as data only; decoded proxy geometry has no layer render target";
pub(crate) const LINETYPE_INDEX_RETAINED: &str =
    "proxy record type 18 (LineTypeIndex) is retained as data only; decoded proxy geometry has no linetype render target";
pub(crate) const SELECTION_MARKER_RETAINED: &str =
    "proxy record type 19 (SelectionMarker) is retained as data only; selection markers are not rendered";
pub(crate) const ENCODED_COLOR_RETAINED: &str =
    "proxy record type 22 (EncodedColor) is retained as data only; decoded proxy geometry has no colour render target";
pub(crate) const LINEWEIGHT_RETAINED: &str =
    "proxy record type 23 (LineWeight) is retained as data only; decoded proxy geometry has no lineweight render target";
pub(crate) const LINETYPE_SCALE_RETAINED: &str =
    "proxy record type 24 (LineTypeScale) is retained as data only; decoded proxy geometry has no linetype-scale render target";
pub(crate) const THICKNESS_RETAINED: &str =
    "proxy record type 25 (Thickness) is retained as data only; decoded proxy geometry has no thickness render target";
pub(crate) const PLOT_STYLE_NAME_RETAINED: &str =
    "proxy record type 26 (PlotStyleName) is retained as data only; this build has no plot-style render target for decoded proxy geometry";
pub(crate) const PUSH_CLIP_RETAINED: &str =
    "proxy record type 27 (PushClip) is retained as data only; this build has no clip render target for decoded proxy geometry";
pub(crate) const POP_CLIP_RETAINED: &str =
    "proxy record type 28 (PopClip) is retained as data only; this build has no clip render target for decoded proxy geometry";
pub(crate) const PUSH_TRANSFORM_RETAINED: &str =
    "proxy record type 29 (PushTransform) is retained as data only; transform state is not applied to following geometry";
pub(crate) const PUSH_TRANSFORM2_RETAINED: &str =
    "proxy record type 30 (PushTransform2) is retained as data only; transform state is not applied to following geometry";
pub(crate) const POP_TRANSFORM_RETAINED: &str =
    "proxy record type 31 (PopTransform) is retained as data only; transform state is not applied to following geometry";
pub(crate) const POLYLINE_WITH_NORMAL_RETAINED: &str =
    "proxy record type 32 (PolylineWithNormal) is decoded and retained as data only; its normal is not applied";
pub(crate) const STYLED_UNICODE_TEXT_RETAINED: &str =
    "proxy record type 38 (StyledUnicodeText) is decoded and retained as data only; styled text is not rendered";
pub(crate) const COMPATIBILITY_51_RETAINED: &str =
    "proxy record type 51 (Compatibility51Zero) is retained as data only; no renderer no-op claim is made";

// Named reasons for geometry records that are partially applied or degraded.
pub(crate) const CIRCLE_DEGENERATE: &str =
    "proxy Circle record has a non-positive radius or a zero-length normal; no geometry is drawn";
pub(crate) const POLYLINE_TOO_SHORT: &str =
    "proxy Polyline record has fewer than two points; no geometry is drawn";
pub(crate) const XLINE_PARTIAL: &str =
    "proxy XLine record (type 12) is an infinite line; only its stored two-point segment is drawn";
pub(crate) const RAY_PARTIAL: &str =
    "proxy Ray record (type 13) is a ray; only the stored two-point segment from its base point is drawn";
pub(crate) const CONSTRUCT_LINE_DEGENERATE: &str =
    "proxy XLine/Ray record has two coincident defining points; no geometry is drawn";
pub(crate) const MESH_PARTIAL: &str =
    "proxy Mesh record (type 8) is a display vertex grid, not an exact B-Rep; edge/face traits are not applied";
pub(crate) const MESH_EMPTY: &str =
    "proxy Mesh record (type 8) has rows or columns below 2; no faces can be formed";
pub(crate) const MESH_TRAITS_RETAINED: &str =
    "proxy Mesh traits are retained as data and not applied";
pub(crate) const SHELL_PARTIAL: &str =
    "proxy Shell record (type 9) is a display face list, not an exact B-Rep; edge/face traits are not applied";
pub(crate) const SHELL_HOLES: &str =
    "proxy Shell hole loops are not cut out; faces with holes are not drawn";
pub(crate) const SHELL_SHORT_FACE: &str =
    "proxy Shell face has fewer than three vertices; it is not drawn";
pub(crate) const SHELL_EMPTY: &str = "proxy Shell record (type 9) has no drawable faces";
pub(crate) const SHELL_TRAITS_RETAINED: &str =
    "proxy Shell traits are retained as data and not applied";
pub(crate) const LWPLOYLINE_TOO_SHORT: &str =
    "proxy LwPolyline record has fewer than two points; no geometry is drawn";
pub(crate) const LWPLOYLINE_ZERO_EXTRUSION: &str =
    "proxy LwPolyline extrusion is zero-length; treated as world +Z";
pub(crate) const LWPLOYLINE_BULGE_COUNT: &str =
    "proxy LwPolyline bulge count differs from its point count; missing bulges are zero and extra bulges are ignored";
pub(crate) const LWPLOYLINE_PER_VERTEX_WIDTH: &str =
    "proxy LwPolyline per-vertex start/end widths are not modelled; the constant width (or hairline) is used";
pub(crate) const LWPLOYLINE_NEGATIVE_WIDTH: &str =
    "proxy LwPolyline width is negative and cannot be stored; drawn with hairline width";
pub(crate) const LWPLOYLINE_THICKNESS: &str =
    "proxy LwPolyline thickness is not modelled; drawn as a flat polyline";
pub(crate) const LWPLOYLINE_VERTEX_IDS: &str = "proxy LwPolyline vertex ids are not modelled";
pub(crate) const LWPLOYLINE_FLAGS: &str = "proxy LwPolyline has unknown flag bits that are ignored";

/// Outcome of decoding one typed record: `None` means the record type has no
/// decoder in this table (the caller reports it `Unsupported`).
pub(crate) type TypedRecordOutcome = Option<CadResult<Vec<SemanticGeometry>>>;

/// Decode one typed command record.
pub(crate) fn decode(
    record_type: u32,
    data: &[u8],
    state: &mut ReplayState,
    limits: &DecodeLimits,
) -> TypedRecordOutcome {
    let result = match record_type {
        1 => decode_extents(data, state),
        2 => decode_circle(data, state),
        3 => decode_circle3(data, state),
        4 => decode_circular_arc(data, state),
        5 => decode_circular_arc3(data, state),
        6 => decode_polyline(data, state),
        7 => decode_polygon(data, state),
        8 => decode_mesh(data, state),
        9 => decode_shell(data, state),
        10 | 11 => decode_legacy_text(data, record_type, state),
        12 | 13 => decode_construct_line(data, record_type, state),
        14 => decode_word_trait(
            data,
            14,
            "ColorIndex",
            COLOR_INDEX_RETAINED,
            state,
            validate_color_index,
        ),
        16 => decode_word_trait(
            data,
            16,
            "LayerIndex",
            LAYER_INDEX_RETAINED,
            state,
            accept_word,
        ),
        18 => decode_word_trait(
            data,
            18,
            "LineTypeIndex",
            LINETYPE_INDEX_RETAINED,
            state,
            accept_word,
        ),
        19 => decode_word_trait(
            data,
            19,
            "SelectionMarker",
            SELECTION_MARKER_RETAINED,
            state,
            accept_word,
        ),
        20 => decode_fill(data, state),
        22 => decode_word_trait(
            data,
            22,
            "EncodedColor",
            ENCODED_COLOR_RETAINED,
            state,
            accept_word,
        ),
        23 => decode_word_trait(
            data,
            23,
            "LineWeight",
            LINEWEIGHT_RETAINED,
            state,
            accept_word,
        ),
        24 => decode_number_trait(data, 24, "LineTypeScale", LINETYPE_SCALE_RETAINED, state),
        25 => decode_number_trait(data, 25, "Thickness", THICKNESS_RETAINED, state),
        26 => decode_rest_trait(data, 26, "PlotStyleName", PLOT_STYLE_NAME_RETAINED, state),
        27 => decode_rest_trait(data, 27, "PushClip", PUSH_CLIP_RETAINED, state),
        28 => decode_empty_trait(data, 28, "PopClip", POP_CLIP_RETAINED, state),
        29 => decode_push_transform(data, state),
        30 => decode_rest_trait(data, 30, "PushTransform2", PUSH_TRANSFORM2_RETAINED, state),
        31 => decode_empty_trait(data, 31, "PopTransform", POP_TRANSFORM_RETAINED, state),
        32 => decode_polyline_with_normal(data, state),
        33 => decode_lwpolyline(data, state, limits),
        38 => decode_styled_unicode_text(data, state),
        51 => decode_compatibility_51(data, state),
        _ => return None,
    };
    Some(result)
}

fn decode_extents(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.point()?;
    input.point()?;
    input.finish()?;
    retain(state, 1, "Extents", EXTENTS_RETAINED, data);
    Ok(Vec::new())
}

fn decode_circle(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let center = input.point()?;
    let radius = input.number()?;
    let normal = input.point()?;
    input.finish()?;
    let normal_length = normal.x.hypot(normal.y).hypot(normal.z);
    if radius <= 0.0 || normal_length < 1e-12 {
        retain(state, 2, "Circle", CIRCLE_DEGENERATE, data);
        return Ok(Vec::new());
    }
    Ok(vec![SemanticGeometry::Circle {
        center,
        normal,
        radius,
    }])
}

fn decode_circle3(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.point()?;
    input.point()?;
    input.point()?;
    input.finish()?;
    retain(state, 3, "Circle3", CIRCLE3_RETAINED, data);
    Ok(Vec::new())
}

fn decode_circular_arc(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.point()?;
    input.number()?;
    input.point()?;
    input.point()?;
    input.number()?;
    input.word()?;
    input.finish()?;
    retain(state, 4, "CircularArc", CIRCULAR_ARC_RETAINED, data);
    Ok(Vec::new())
}

fn decode_circular_arc3(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.point()?;
    input.point()?;
    input.point()?;
    input.word()?;
    input.finish()?;
    retain(state, 5, "CircularArc3", CIRCULAR_ARC3_RETAINED, data);
    Ok(Vec::new())
}

fn decode_polyline(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let count = read_point_count(&mut input)?;
    let mut points = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        points.push(input.point()?);
    }
    input.finish()?;
    if points.len() < 2 {
        retain(state, 6, "Polyline", POLYLINE_TOO_SHORT, data);
        return Ok(Vec::new());
    }
    Ok(vec![SemanticGeometry::Polyline {
        points,
        bulges: Vec::new(),
        closed: false,
        width: 0.0,
    }])
}

fn decode_polygon(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let count = read_point_count(&mut input)?;
    for _ in 0..count {
        input.point()?;
    }
    input.finish()?;
    retain(state, 7, "Polygon", POLYGON_RETAINED, data);
    Ok(Vec::new())
}

fn decode_construct_line(
    data: &[u8],
    record_type: u32,
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let first = input.point()?;
    let second = input.point()?;
    input.finish()?;
    let length = (second.x - first.x)
        .hypot(second.y - first.y)
        .hypot(second.z - first.z);
    if !length.is_finite() || length < 1e-12 {
        retain(
            state,
            record_type,
            if record_type == 12 { "XLine" } else { "Ray" },
            CONSTRUCT_LINE_DEGENERATE,
            data,
        );
        return Ok(Vec::new());
    }
    state.note_partial(if record_type == 12 {
        XLINE_PARTIAL
    } else {
        RAY_PARTIAL
    });
    Ok(vec![SemanticGeometry::Line {
        start: first,
        end: second,
    }])
}

fn validate_color_index(value: u32) -> CadResult<()> {
    if value > 256 {
        Err(corrupt("proxy ColorIndex exceeds 256"))
    } else {
        Ok(())
    }
}

fn accept_word(_value: u32) -> CadResult<()> {
    Ok(())
}

fn decode_word_trait(
    data: &[u8],
    record_type: u32,
    name: &str,
    reason: &str,
    state: &mut ReplayState,
    validate: fn(u32) -> CadResult<()>,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let value = input.word()?;
    input.finish()?;
    validate(value)?;
    retain(state, record_type, name, reason, data);
    Ok(Vec::new())
}

fn decode_number_trait(
    data: &[u8],
    record_type: u32,
    name: &str,
    reason: &str,
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    input.number()?;
    input.finish()?;
    retain(state, record_type, name, reason, data);
    Ok(Vec::new())
}

fn decode_rest_trait(
    data: &[u8],
    record_type: u32,
    name: &str,
    reason: &str,
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let rest = input.rest();
    retain(state, record_type, name, reason, rest);
    Ok(Vec::new())
}

fn decode_empty_trait(
    data: &[u8],
    record_type: u32,
    name: &str,
    reason: &str,
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let input = Input::new(data);
    input.finish()?;
    retain(state, record_type, name, reason, data);
    Ok(Vec::new())
}

fn decode_fill(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let value = input.word()?;
    input.finish()?;
    state.fill = match value {
        1 => true,
        2 => false,
        _ => return Err(corrupt("proxy Fill record must use 1 (true) or 2 (false)")),
    };
    Ok(Vec::new())
}

fn decode_push_transform(data: &[u8], state: &mut ReplayState) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    for _ in 0..16 {
        input.number()?;
    }
    input.finish()?;
    retain(state, 29, "PushTransform", PUSH_TRANSFORM_RETAINED, data);
    Ok(Vec::new())
}

fn decode_polyline_with_normal(
    data: &[u8],
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let count = read_point_count(&mut input)?;
    for _ in 0..count {
        input.point()?;
    }
    input.point()?;
    input.finish()?;
    retain(
        state,
        32,
        "PolylineWithNormal",
        POLYLINE_WITH_NORMAL_RETAINED,
        data,
    );
    Ok(Vec::new())
}

fn decode_compatibility_51(
    data: &[u8],
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    if data != [0u8, 0, 0, 0].as_slice() {
        return Err(corrupt(
            "proxy Compatibility51Zero record must be exactly four zero bytes",
        ));
    }
    retain(
        state,
        51,
        "Compatibility51Zero",
        COMPATIBILITY_51_RETAINED,
        data,
    );
    Ok(Vec::new())
}

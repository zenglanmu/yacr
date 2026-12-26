//! Typed grammars for `SLOT`, `SKETCHFILLET`, `SKETCHCHAMFER` and the two
//! world-axis 3D transforms.
//!
//! `SLOT <x1> <y1> <x2> <y2> <width>` creates one model-space obround;
//! `SKETCHFILLET <radius>` rounds the shared corner of two selected model-space
//! lines; `SKETCHCHAMFER <distance> [<distance2>]` cuts that corner back along
//! both lines (one distance is symmetric);
//! `MIRROR3D X|Y|Z` reflects the selection across a world plane and
//! `ROTATE3D X|Y|Z <deg>` rotates it about a world axis through the origin.
//! The command layer owns every semantic refusal (the width/point rules, the
//! empty selection); this module only accepts or rejects the typed token shape.

use cad_app::{Mirror3DInput, Rotate3DInput, SketchChamferInput, SlotInput};
use cad_domain::{Point3, WorldAxis};

use super::{parse_positive_decimal, parse_signed_decimal};

fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}

/// The `SLOT` selector.
pub const SLOT_SELECTOR: &str = "SLOT";
/// The `SKETCHFILLET` selector.
pub const SKETCHFILLET_SELECTOR: &str = "SKETCHFILLET";
/// The `SKETCHCHAMFER` selector.
pub const SKETCHCHAMFER_SELECTOR: &str = "SKETCHCHAMFER";
/// The `MIRROR3D` selector.
pub const MIRROR3D_SELECTOR: &str = "MIRROR3D";
/// The `ROTATE3D` selector.
pub const ROTATE3D_SELECTOR: &str = "ROTATE3D";

/// Parse one `X`/`Y`/`Z` axis token (case-insensitive).
pub fn parse_world_axis(token: &str) -> Option<WorldAxis> {
    match token.trim().to_ascii_uppercase().as_str() {
        "X" => Some(WorldAxis::X),
        "Y" => Some(WorldAxis::Y),
        "Z" => Some(WorldAxis::Z),
        _ => None,
    }
}

/// `SLOT <x1> <y1> <x2> <y2> <width>`: exactly five finite decimals with a
/// strictly positive width. Endpoint coincidence is the command's
/// (`slot.degenerate`), not a grammar rule.
pub fn parse_slot_argument(argument: &str) -> Option<SlotInput> {
    let tokens = tokens(argument);
    if tokens.len() != 5 {
        return None;
    }
    let start = Point3 {
        x: parse_signed_decimal(tokens[0])?,
        y: parse_signed_decimal(tokens[1])?,
        z: 0.0,
    };
    let end = Point3 {
        x: parse_signed_decimal(tokens[2])?,
        y: parse_signed_decimal(tokens[3])?,
        z: 0.0,
    };
    let width = parse_signed_decimal(tokens[4])?;
    (width > 0.0).then_some(SlotInput { start, end, width })
}

/// `SKETCHFILLET <radius>`: exactly one finite decimal radius strictly greater
/// than zero (`digits[.digits]`, no sign or exponent, the same grammar as the
/// other positive scalars). The host owns the selection, plane, connectivity,
/// angle and tangent-length rules; a non-positive, signed or non-finite value is
/// outside this typed grammar (`sketchfillet.argument`), while a direct payload
/// is still refused by the host with `sketchfillet.radius`.
pub fn parse_sketch_fillet_argument(argument: &str) -> Option<f64> {
    let tokens = tokens(argument);
    if tokens.len() != 1 {
        return None;
    }
    parse_positive_decimal(tokens[0])
}

/// `SKETCHCHAMFER <distance> [<distance2>]`: one or two finite decimals strictly
/// greater than zero (the same positive-scalar grammar as `SKETCHFILLET`). A
/// single token sets both distances (symmetric); the host owns the selection,
/// plane, connectivity, corner-angle and arm-length rules (`sketchchamfer.*`),
/// while a direct payload is still refused by the host with
/// `sketchchamfer.distance`.
pub fn parse_sketch_chamfer_argument(argument: &str) -> Option<SketchChamferInput> {
    let tokens = tokens(argument);
    match tokens.as_slice() {
        [first] => {
            let first = parse_positive_decimal(first)?;
            Some(SketchChamferInput {
                first,
                second: first,
            })
        }
        [first, second] => Some(SketchChamferInput {
            first: parse_positive_decimal(first)?,
            second: parse_positive_decimal(second)?,
        }),
        _ => None,
    }
}

/// `MIRROR3D X|Y|Z`: exactly one world axis.
pub fn parse_mirror3d_argument(argument: &str) -> Option<Mirror3DInput> {
    let tokens = tokens(argument);
    if tokens.len() != 1 {
        return None;
    }
    Some(Mirror3DInput {
        plane: parse_world_axis(tokens[0])?,
    })
}

/// `ROTATE3D X|Y|Z <deg>`: one world axis plus a finite angle. The typed line
/// uses the origin as the base point (`base = None`).
pub fn parse_rotate3d_argument(argument: &str) -> Option<Rotate3DInput> {
    let tokens = tokens(argument);
    if tokens.len() != 2 {
        return None;
    }
    Some(Rotate3DInput {
        axis: parse_world_axis(tokens[0])?,
        degrees: parse_signed_decimal(tokens[1])?,
        base: None,
    })
}

/// The stable rejection reason for a `SLOT` line outside the grammar.
pub fn invalid_slot_argument_reason(text: &str) -> String {
    format!(
        "slot.argument: SLOT needs <x1> <y1> <x2> <y2> <width> with five finite numbers and \
         width > 0, got `{}`; nothing was written",
        text.trim()
    )
}

/// The stable rejection reason for a `SKETCHFILLET` line outside the grammar.
pub fn invalid_sketch_fillet_argument_reason(text: &str) -> String {
    format!(
        "sketchfillet.argument: SKETCHFILLET needs <radius> with one finite number > 0, got \
         `{}`; nothing was written",
        text.trim()
    )
}

/// The stable rejection reason for a `SKETCHCHAMFER` line outside the grammar.
pub fn invalid_sketch_chamfer_argument_reason(text: &str) -> String {
    format!(
        "sketchchamfer.argument: SKETCHCHAMFER needs <distance> [<distance2>] with one or two \
         finite numbers > 0, got `{}`; nothing was written",
        text.trim()
    )
}

/// The stable rejection reason for a `MIRROR3D` line outside the grammar.
pub fn invalid_mirror3d_argument_reason(text: &str) -> String {
    format!(
        "mirror3d.axis_required: MIRROR3D takes exactly one of X, Y or Z, got `{}`; nothing was \
         written",
        text.trim()
    )
}

/// The stable rejection reason for a `ROTATE3D` line outside the grammar.
pub fn invalid_rotate3d_argument_reason(text: &str) -> String {
    format!(
        "rotate3d.argument: ROTATE3D needs <X|Y|Z> <degrees> with a finite angle, got `{}`; \
         nothing was written",
        text.trim()
    )
}

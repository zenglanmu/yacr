//! Bounded ASCII DXF writer for `FLATSHOT EXPORT <path.dxf>`.
//!
//! The exported file is the **same flattened 2D result** the block receives:
//! the hidden members first, then the visible members, in paper coordinates
//! (`z = 0`). It is a deliberate subset, not an AutoCAD-complete drawing:
//!
//! * a `HEADER` section carrying only `$ACADVER = AC1015`;
//! * a `TABLES` section with a four-row `LTYPE` table (`BYBLOCK`, `BYLAYER`,
//!   `CONTINUOUS` and the drawing's effective `DASHED` row — the existing row's
//!   spelling and pattern when the drawing carries one, otherwise the
//!   deterministic `0.5 / -0.25` pattern the block's hidden layer would create)
//!   and a three-row `LAYER` table (`0`, `FLATSHOT_VISIBLE`,
//!   `FLATSHOT_HIDDEN`; the hidden layer references that dashed linetype);
//! * an `ENTITIES` section holding one `LINE`, `CIRCLE`, `ARC` or `ELLIPSE`
//!   record per flattened member on its canonical export layer
//!   (`FLATSHOT_VISIBLE` / `FLATSHOT_HIDDEN`); hidden records also carry the
//!   dashed linetype name in group `6`;
//! * `ENDSEC` and `EOF`.
//!
//! There is no `BLOCKS` section, no handles, no owner pointers, no raw
//! diagnostic groups and no associative or source identity: `EXPORT` writes the
//! flattened geometry, never an AutoCAD block definition. The layer names are
//! the canonical export names even when the open drawing already owns a
//! `FLATSHOT_VISIBLE` row (an insert would pick the `_2` suffix; the exported
//! standalone file has no such collision). The drawing is never read for
//! anything but its effective dashed row and its projection.
//!
//! Group codes are right-aligned in three characters, every value ends in CRLF
//! and every number is a finite decimal with at most nine fractional digits
//! (trailing zeros trimmed, `-0` canonicalised to `0.0`), matching the bounded
//! ASCII DXF extraction writer `ATTEXT ... DXF` uses.

use cad_domain::{CadError, CadResult, Point3, SemanticGeometry};

/// The canonical export layer names.
const VISIBLE_LAYER: &str = "FLATSHOT_VISIBLE";
const HIDDEN_LAYER: &str = "FLATSHOT_HIDDEN";

/// A finite DXF decimal with at most nine fractional digits; non-finite values
/// never reach the writer, but a defensive `0.0` keeps the file well-formed.
fn number(value: f64) -> String {
    if !value.is_finite() {
        return "0.0".to_string();
    }
    let mut text = format!("{value:.9}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.push('0');
        }
    }
    if text == "-0.0" {
        "0.0".to_string()
    } else {
        text
    }
}

/// Radians → DXF degrees in `[0, 360)`.
fn degrees(radians: f64) -> f64 {
    let mut degrees = radians.to_degrees() % 360.0;
    if degrees < 0.0 {
        degrees += 360.0;
    }
    if degrees >= 360.0 {
        degrees -= 360.0;
    }
    degrees
}

fn push(pairs: &mut Vec<(i32, String)>, code: i32, value: impl Into<String>) {
    pairs.push((code, value.into()));
}

fn push_point(pairs: &mut Vec<(i32, String)>, base: i32, point: Point3) {
    push(pairs, base, number(point.x));
    push(pairs, base + 10, number(point.y));
    push(pairs, base + 20, number(point.z));
}

fn push_linetype_standard(pairs: &mut Vec<(i32, String)>, name: &str, description: &str) {
    push(pairs, 0, "LTYPE");
    push(pairs, 2, name);
    push(pairs, 70, "0");
    push(pairs, 3, description);
    push(pairs, 72, "65");
    push(pairs, 73, "0");
    push(pairs, 40, "0.0");
}

fn push_layer(pairs: &mut Vec<(i32, String)>, name: &str, linetype: &str) {
    push(pairs, 0, "LAYER");
    push(pairs, 2, name);
    push(pairs, 70, "0");
    push(pairs, 62, "7");
    push(pairs, 6, linetype);
}

fn push_entity(
    pairs: &mut Vec<(i32, String)>,
    layer: &str,
    linetype: Option<&str>,
    geometry: &SemanticGeometry,
) -> CadResult<()> {
    let record = |pairs: &mut Vec<(i32, String)>, kind: &str| {
        push(pairs, 0, kind);
        push(pairs, 8, layer);
        if let Some(linetype) = linetype {
            push(pairs, 6, linetype);
        }
    };
    match geometry {
        SemanticGeometry::Line { start, end } => {
            record(pairs, "LINE");
            push_point(pairs, 10, Point3 { z: 0.0, ..*start });
            push_point(pairs, 11, Point3 { z: 0.0, ..*end });
        }
        SemanticGeometry::Circle { center, radius, .. } => {
            record(pairs, "CIRCLE");
            push_point(pairs, 10, Point3 { z: 0.0, ..*center });
            push(pairs, 40, number(*radius));
        }
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            if sweep.abs() >= std::f64::consts::TAU - 1e-12 {
                // A full-turn arc is the circle it traces.
                record(pairs, "CIRCLE");
                push_point(pairs, 10, Point3 { z: 0.0, ..*center });
                push(pairs, 40, number(*radius));
            } else {
                record(pairs, "ARC");
                push_point(pairs, 10, Point3 { z: 0.0, ..*center });
                push(pairs, 40, number(*radius));
                push(pairs, 50, number(degrees(*start)));
                push(pairs, 51, number(degrees(*start + *sweep)));
            }
        }
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            start,
            sweep,
            ..
        } => {
            record(pairs, "ELLIPSE");
            push_point(pairs, 10, Point3 { z: 0.0, ..*center });
            push_point(
                pairs,
                11,
                Point3 {
                    z: 0.0,
                    ..*major_axis
                },
            );
            push(pairs, 40, number(ratio.abs()));
            let full = sweep.abs() >= std::f64::consts::TAU - 1e-12;
            if full {
                push(pairs, 41, "0.0");
                push(pairs, 42, number(std::f64::consts::TAU));
            } else {
                push(pairs, 41, number(*start));
                push(pairs, 42, number(*start + *sweep));
            }
        }
        other => {
            return Err(CadError::InvalidInput(format!(
                "flatshot.export_failed: a flattened member has no DXF record in this bounded \
                 writer: {other:?}"
            )));
        }
    }
    Ok(())
}

/// Render the flattened members as the bounded ASCII DXF described in the
/// module docs. `dashed` is the effective hidden linetype: its stored name, its
/// pattern elements (positive dash, negative gap) and its cycle length.
pub(crate) fn write_flatshot_dxf(
    visible: &[(String, SemanticGeometry)],
    hidden: &[(String, SemanticGeometry)],
    dashed: (&str, &[f64], f64),
) -> CadResult<String> {
    let (dashed_name, dashed_elements, dashed_cycle) = dashed;
    let mut pairs: Vec<(i32, String)> = Vec::new();
    push(&mut pairs, 0, "SECTION");
    push(&mut pairs, 2, "HEADER");
    push(&mut pairs, 9, "$ACADVER");
    push(&mut pairs, 1, "AC1015");
    push(&mut pairs, 0, "ENDSEC");
    push(&mut pairs, 0, "SECTION");
    push(&mut pairs, 2, "TABLES");
    push(&mut pairs, 0, "TABLE");
    push(&mut pairs, 2, "LTYPE");
    push(&mut pairs, 70, "4");
    push_linetype_standard(&mut pairs, "BYBLOCK", "");
    push_linetype_standard(&mut pairs, "BYLAYER", "");
    push_linetype_standard(&mut pairs, "CONTINUOUS", "Solid line");
    push(&mut pairs, 0, "LTYPE");
    push(&mut pairs, 2, dashed_name);
    push(&mut pairs, 70, "0");
    push(&mut pairs, 3, "Dashed __ __ __ __ __ __ __");
    push(&mut pairs, 72, "65");
    push(&mut pairs, 73, dashed_elements.len().to_string());
    let cycle = if dashed_cycle.is_finite() && dashed_cycle > 0.0 {
        dashed_cycle
    } else {
        dashed_elements.iter().map(|value| value.abs()).sum()
    };
    push(&mut pairs, 40, number(cycle));
    for element in dashed_elements {
        push(&mut pairs, 49, number(*element));
    }
    push(&mut pairs, 0, "ENDTAB");
    push(&mut pairs, 0, "TABLE");
    push(&mut pairs, 2, "LAYER");
    push(&mut pairs, 70, "3");
    push_layer(&mut pairs, "0", "CONTINUOUS");
    push_layer(&mut pairs, VISIBLE_LAYER, "CONTINUOUS");
    push_layer(&mut pairs, HIDDEN_LAYER, dashed_name);
    push(&mut pairs, 0, "ENDTAB");
    push(&mut pairs, 0, "ENDSEC");
    push(&mut pairs, 0, "SECTION");
    push(&mut pairs, 2, "ENTITIES");
    // Hidden members first, then visible: the block member order of the
    // insert mode (the stored member list is hidden-first).
    for (_, geometry) in hidden {
        push_entity(&mut pairs, HIDDEN_LAYER, Some(dashed_name), geometry)?;
    }
    for (_, geometry) in visible {
        push_entity(&mut pairs, VISIBLE_LAYER, None, geometry)?;
    }
    push(&mut pairs, 0, "ENDSEC");
    push(&mut pairs, 0, "EOF");
    let mut out = String::new();
    for (code, value) in pairs {
        out.push_str(&format!("{code:>3}\r\n{value}\r\n"));
    }
    Ok(out)
}

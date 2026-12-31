//! GDT-aware import of `TOLERANCE` entities.
//!
//! An imported tolerance whose text switches to AutoCAD's `gdt` font
//! (`{\Fgdt;j}`, `\Fgdt;`, ...) is drawn through the shared `cad_domain::gdt`
//! rule, so the frame border, dividers, text runs and vector glyphs match the
//! typed `TOLERANCE` command. Text without a GDT switch returns `None` and the
//! caller keeps its pre-existing single-text compound byte-for-byte.
//!
//! The DXF tolerance grammar uses `%%v` as the compartment separator and `^J`
//! as the row separator; both are understood here (the typed command uses `|`
//! for cells and refuses `^J` instead). An unknown GDT character is kept in its
//! cell as a plain text run and reported by name, never silently dropped.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::gdt::{parse_gdt_cell, tolerance_frame_geometries_parsed, ParsedGdtCell};

/// Split one DXF tolerance line into its non-empty `%%v` compartments.
fn tolerance_cells(line: &str) -> Vec<String> {
    line.split("%%v")
        .map(str::trim)
        .filter(|cell| !cell.is_empty())
        .map(str::to_string)
        .collect()
}

/// What the GDT-aware tolerance import produced.
pub(crate) struct ToleranceGdtBuild {
    /// `None`: the text has no GDT notation (or its frame could not be built);
    /// the caller renders the pre-existing compound.
    pub(crate) geometry: Option<SemanticGeometry>,
    /// Named reasons to fold into the entity's `Partial` completeness.
    pub(crate) reasons: Vec<String>,
    /// Unknown GDT characters, one message each (also a diagnostic).
    pub(crate) symbol_issues: Vec<String>,
}

impl ToleranceGdtBuild {
    fn none() -> Self {
        Self {
            geometry: None,
            reasons: Vec::new(),
            symbol_issues: Vec::new(),
        }
    }
}

/// Build the GDT-aware compound for one imported `TOLERANCE`.
///
/// `origin` is the entity insertion point, `direction` its X axis (the same
/// direction the plain frame rotates by) and `height` the resolved text height.
/// Rows separated by `^J` are stacked as separate single-row frames (the first
/// line on top); the plain import's single outer rectangle is not reused.
pub(crate) fn gdt_tolerance_build(
    text: &str,
    origin: Point3,
    direction: Point3,
    height: f64,
    style: StyleId,
    font: Option<String>,
) -> ToleranceGdtBuild {
    let rows: Vec<Vec<String>> = text
        .split("^J")
        .map(tolerance_cells)
        .filter(|cells| !cells.is_empty())
        .collect();
    let parsed_rows: Vec<Vec<ParsedGdtCell>> = rows
        .iter()
        .map(|cells| cells.iter().map(|cell| parse_gdt_cell(cell)).collect())
        .collect();
    if !parsed_rows.iter().flatten().any(|cell| cell.has_gdt) {
        return ToleranceGdtBuild::none();
    }
    let mut symbol_issues = Vec::new();
    for cell in parsed_rows.iter().flatten() {
        for unknown in &cell.unknown {
            symbol_issues.push(unknown.message());
        }
    }
    let mut reasons = Vec::new();
    let row_count = rows.len();
    if row_count > 1 {
        reasons.push(format!(
            "tolerance GDT frame row breaks (^J) are drawn as {row_count} stacked single-row \
             frames (the plain import's single outer rectangle is not used)"
        ));
    }
    let row_height = height * TOLERANCE_ROW_HEIGHT_FACTOR;
    let mut children = Vec::new();
    for (index, (cells, parsed)) in rows.iter().zip(&parsed_rows).enumerate() {
        let bottom = origin.y + (row_count - 1 - index) as f64 * row_height;
        let row_origin = Point3 {
            x: origin.x,
            y: bottom,
            z: origin.z,
        };
        match tolerance_frame_geometries_parsed(
            row_origin,
            cells,
            parsed,
            height,
            style,
            font.clone(),
        ) {
            Ok(geometries) => children.extend(geometries),
            Err(error) => {
                reasons.push(format!("tolerance GDT frame could not be built: {error}"));
                return ToleranceGdtBuild {
                    geometry: None,
                    reasons,
                    symbol_issues,
                };
            }
        }
    }
    // Rotate the whole frame about the insertion point by the entity's
    // direction angle (the plain `tolerance_frame` rule; a zero angle skips
    // the transform).
    let direction = cad_geometry::normalize(direction);
    let angle = direction.y.atan2(direction.x);
    if angle.abs() > 1e-12 {
        let (sin, cos) = angle.sin_cos();
        let mut matrix = [[0.0f64; 4]; 4];
        matrix[0][0] = cos;
        matrix[0][1] = -sin;
        matrix[1][0] = sin;
        matrix[1][1] = cos;
        matrix[2][2] = 1.0;
        matrix[0][3] = origin.x - (cos * origin.x - sin * origin.y);
        matrix[1][3] = origin.y - (sin * origin.x + cos * origin.y);
        matrix[3][3] = 1.0;
        let transform = Transform3 { matrix };
        let mut rotated = Vec::with_capacity(children.len());
        for child in children {
            match cad_db::transform_geometry(&child, &transform) {
                Ok(geometry) => rotated.push(geometry),
                Err(error) => {
                    reasons.push(format!(
                        "tolerance GDT frame rotation could not be applied: {error}"
                    ));
                    return ToleranceGdtBuild {
                        geometry: None,
                        reasons,
                        symbol_issues,
                    };
                }
            }
        }
        children = rotated;
    }
    ToleranceGdtBuild {
        geometry: Some(SemanticGeometry::Compound(children)),
        reasons,
        symbol_issues,
    }
}

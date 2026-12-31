//! `TOLERANCE`: build one feature-control frame as real geometry.
//!
//! ## Representation (deliberate divergence)
//!
//! This build has no single `AcDbFcf` (feature-control-frame) object: the
//! `cad-domain` geometry set has no tolerance variant and none is added here.
//! The command therefore writes the frame as **separate ordinary entities** on
//! the active layer, in one transaction / one undo step:
//!
//! * one **closed `LWPOLYLINE`** border rectangle (4 vertices, no bulge);
//! * one **`LINE` divider** per internal compartment boundary;
//! * one **`TEXT`** per compartment, vertically centred and left-padded inside
//!   its cell (left/baseline would sit on the bottom edge).
//! * for a GDT symbol in the compartment text, one or more **vector glyph**
//!   primitives (`LINE`/`ARC`/`CIRCLE`/`POLYLINE`) in the symbol's character
//!   slot, replacing its text run (the remaining plain text runs stay `TEXT`).
//!
//! That is a faithful *drawing* of a feature-control frame, but it is not an
//! associative tolerance object: `TEXTEDIT` edits the individual cell text and
//! moving the frame means selecting all of its parts. The residual is reported by
//! `tolerance.representation` on every success.
//!
//! ## Input
//!
//! `TOLERANCE <x> <y> <text>`: `(x, y)` is the frame's **lower-left corner** (the
//! same insertion convention the importer's `tolerance_frame` uses) and `<text>`
//! is the typed frame text. The text splits on `|` into compartments, e.g.
//! `TOLERANCE 0 0 "|0.05|A|B"` produces four cells. There is no
//! orientation/rotation input, so the frame is axis-aligned on the world XY plane.
//!
//! The cell text accepts AutoCAD's GDT-font notation for the `gdt.shx` symbols:
//! `{\Fgdt;j}`, `\Fgdt;j` (a bare font switch lasts to the end of the
//! compartment), `{\fGDT.SHX;b}` and nested `{...}` groups. The DXF MTEXT
//! escapes `\\`, `\{` and `\}` are literal (so `{\\Fgdt;j}` is text, not a
//! symbol), and non-GDT markup (`%%d`, `\P`, font/height codes, ...) is passed
//! to the ordinary text renderer unchanged. Each GDT character is mapped by
//! the acadrust 0.7.0 `gdt_symbols` table (`a` angularity, `b` perpendicularity,
//! `c` flatness, `d` surface profile, `e` circularity, `f` parallelism,
//! `g` cylindricity, `h` circular runout, `i` symmetry, `j` position, `k` line
//! profile, `l` LMC, `m` MMC, `n` diameter, `p` projected tolerance zone,
//! `r` concentricity, `s` RFS, `t` total runout, `u` straightness) and drawn as
//! a deterministic vector glyph, so it does not depend on a `gdt.shx` font being
//! installed.
//!
//! The cell width and row height use the same declared estimate the importer's
//! frame uses — width `chars · height · 0.62 + height`, row height
//! `height · 1.6` — because exact glyph metrics are a representation-layer
//! concern. The rule itself lives in `cad_domain`
//! (`tolerance_frame_geometries`), which is also what a MULTILEADER's tolerance
//! content draws, so the two frames cannot drift apart. The height is the session
//! `textHeight` typed channel, not a payload field.
//!
//! ## Refusals (named, nothing written, no transaction)
//!
//! * `tolerance.payload` — a payload that is not `Tolerance { .. }`;
//! * `tolerance.origin` — a non-finite insertion point;
//! * `tolerance.text` — empty or whitespace-only frame text;
//! * `tolerance.text_too_long` — more than the shared
//!   [`MAX_TOOL_TEXT_CHARS`] characters;
//! * `tolerance.text_control` — a control character (including a line break);
//! * `tolerance.gdt_symbol` — a character inside the GDT font that has no
//!   `gdt.shx` symbol in this build (for example `q` or uppercase `A`); the
//!   message names the character and its code point instead of dropping it or
//!   falling back to a plain letter;
//! * `tolerance.multiline` — the DXF `^J` multi-row separator; this command
//!   builds one single-row frame;
//! * `tolerance.dxf_separator` — the DXF `%%v` cell separator; the typed command
//!   uses `|`, and treating a DXF string as one literal cell would be wrong;
//! * `tolerance.cell_empty` — an empty compartment between `|` separators;
//! * `tolerance.cells` — more than [`MAX_TOLERANCE_CELLS`] compartments;
//! * `tolerance.height` — the session text height is not finite/positive.
//!
//! ## Why this stays a declared partial (not a promotion)
//!
//! The decomposition itself is a faithful drawing, but the **cell grammar** is
//! not the full feature-control-frame grammar: AutoCAD's dialog has two
//! tolerance slots, three datum slots, a projected-zone height and a datum
//! identifier, and the source text uses `%%v` separators and `^J` multi-row
//! breaks. This command supports one single-row frame of up to six `|`-separated
//! cells, maps the known GDT font symbols to vector glyphs, and refuses `%%v`,
//! `^J` and unknown GDT characters by name. The composite `AcDbFcf` entity class
//! is also not modelled (declared representation choice), and the cell width is
//! still the declared character-count estimate rather than exact glyph metrics,
//! so the command remains **partial**.

use super::*;
use crate::draw_tool::ToolParameter;
use cad_domain::{Point3, SemanticGeometry, StyleId};

mod gdt;

/// The compartment cap of one frame. A feature-control frame has at most the
/// symbol, the tolerance, three datums and one optional extra cell; a longer
/// string is a typed mistake, not a wider frame.
const MAX_TOLERANCE_CELLS: usize = 6;

/// A named invalid-input refusal (`tolerance.<code>: …`).
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("tolerance.{code}: {detail}"))
}

impl Application {
    /// `TOLERANCE`: insert one feature-control frame as border + dividers + cell
    /// text on the active layer.
    ///
    /// Refusals are listed in the module docs; every one happens before the
    /// transaction, so a refusal writes nothing and records no history.
    pub(crate) fn tolerance_frame(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Tolerance(payload) = &command.payload else {
            return Err(invalid(
                "payload",
                "TOLERANCE needs a Tolerance { origin, text } payload",
            ));
        };
        if !is_finite_point(payload.origin) {
            return Err(invalid(
                "origin",
                "the frame insertion point (lower-left corner) must be finite",
            ));
        }
        if payload.text.trim().is_empty() {
            return Err(invalid(
                "text",
                "a feature-control frame needs non-empty, non-whitespace text",
            ));
        }
        let characters = payload.text.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(invalid(
                "text_too_long",
                format!(
                    "TOLERANCE allows at most {MAX_TOOL_TEXT_CHARS} characters, got {characters}"
                ),
            ));
        }
        if payload.text.chars().any(char::is_control) {
            return Err(invalid(
                "text_control",
                "the frame text must not contain control characters (including line breaks); \
                 compartments are separated by `|`",
            ));
        }
        if payload.text.contains("^J") {
            return Err(invalid(
                "multiline",
                "the DXF `^J` multi-row separator is not supported: TOLERANCE builds one \
                 single-row feature-control frame",
            ));
        }
        if payload.text.contains("%%v") {
            return Err(invalid(
                "dxf_separator",
                "the DXF `%%v` cell separator is not accepted: the typed frame uses `|` between \
                 compartments",
            ));
        }
        let cells: Vec<&str> = payload.text.split('|').collect();
        if cells.len() > MAX_TOLERANCE_CELLS {
            return Err(invalid(
                "cells",
                format!(
                    "TOLERANCE allows at most {MAX_TOLERANCE_CELLS} compartments, got {}",
                    cells.len()
                ),
            ));
        }
        for cell in &cells {
            if cell.trim().is_empty() {
                return Err(invalid(
                    "cell_empty",
                    "every compartment between `|` separators needs text; an empty cell has no \
                     content to frame",
                ));
            }
        }
        let height = session
            .tool_parameter(ToolParameter::TextHeight)
            .number()
            .unwrap_or(2.5);
        if !height.is_finite() || height <= 0.0 {
            return Err(invalid(
                "height",
                format!(
                    "the session text height must be finite and positive for the frame, got \
                     {height}"
                ),
            ));
        }
        let parsed_cells: Vec<gdt::ParsedCell> = cells
            .iter()
            .map(|cell| gdt::parse_cell(cell))
            .collect::<CadResult<Vec<_>>>()?;
        let has_gdt = parsed_cells.iter().any(|cell| cell.has_gdt);
        let (style, font) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            resolve_created_text_style(document.drawing.as_ref(), session)
        };
        let geometries = if has_gdt {
            frame_geometries_with_gdt(payload.origin, &cells, &parsed_cells, height, style, font)?
        } else {
            frame_geometries(payload.origin, &cells, height, style, font)?
        };
        let dividers = cells.len().saturating_sub(1);
        let text_rows = geometries
            .iter()
            .filter(|geometry| matches!(*geometry, SemanticGeometry::Text { .. }))
            .count();
        let symbol_primitives = geometries.len().saturating_sub(1 + dividers + text_rows);
        let symbol_note = if symbol_primitives == 0 {
            String::new()
        } else {
            format!(" + {symbol_primitives} GDT symbol primitive(s)")
        };
        let mut outcome =
            self.commit_new_entities(session, command, geometries, "create tolerance")?;
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "tolerance.representation".into(),
            message: format!(
                "TOLERANCE: built a feature-control frame from separate entities (1 border \
                 polyline + {dividers} divider line(s) + {text_rows} TEXT row(s){symbol_note}) on \
                 the active layer; this build \
                 stores no single AcDbFcf tolerance object",
            ),
        });
        Ok(outcome)
    }
}

/// Build border + divider + cell-text geometry for one frame.
///
/// The frame's **single rule** lives in `cad_domain` (`tolerance_frame_geometries`):
/// the same estimate sizes the `TOLERANCE` command's entities and a MULTILEADER's
/// tolerance content, so the two can never draw different frames.
fn frame_geometries(
    origin: Point3,
    cells: &[&str],
    height: f64,
    style: StyleId,
    font: Option<String>,
) -> CadResult<Vec<SemanticGeometry>> {
    let cells: Vec<String> = cells.iter().map(|cell| (*cell).to_string()).collect();
    cad_domain::tolerance_frame_geometries(origin, &cells, height, style, font)
}

/// Build the frame for text that contains GDT font notation.
///
/// The shared domain rule still sizes every cell: a GDT compartment is passed
/// to it as a same-width placeholder (`X` per drawn character slot), so the
/// border, dividers and every non-GDT cell are identical to the plain path.
/// Each placeholder `TEXT` is then replaced by the compartment's parsed runs:
/// raw non-GDT text entities and vector glyphs for the symbols, anchored at the
/// placeholder's content position.
fn frame_geometries_with_gdt(
    origin: Point3,
    cells: &[&str],
    parsed: &[gdt::ParsedCell],
    height: f64,
    style: StyleId,
    font: Option<String>,
) -> CadResult<Vec<SemanticGeometry>> {
    let estimate_cells: Vec<String> = cells
        .iter()
        .zip(parsed)
        .map(|(cell, parsed)| {
            if parsed.has_gdt {
                parsed.placeholder()
            } else {
                (*cell).to_string()
            }
        })
        .collect();
    let raw = cad_domain::tolerance_frame_geometries(
        origin,
        &estimate_cells,
        height,
        style,
        font.clone(),
    )?;
    let text_start = cells.len();
    let mut geometries = Vec::with_capacity(raw.len());
    for (index, geometry) in raw.into_iter().enumerate() {
        if index >= text_start && parsed[index - text_start].has_gdt {
            match geometry {
                SemanticGeometry::Text { position, .. } => {
                    let runs = gdt::cell_geometries(
                        &parsed[index - text_start],
                        position,
                        height,
                        style,
                        &font,
                    );
                    geometries.extend(runs);
                }
                other => geometries.push(other),
            }
            continue;
        }
        geometries.push(geometry);
    }
    Ok(geometries)
}

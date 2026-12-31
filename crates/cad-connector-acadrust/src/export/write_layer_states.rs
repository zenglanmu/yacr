#![allow(unused_imports, unused_macros)]
use super::*;

use acadrust::{
    Color as DxfColor, Handle, LayerState, LayerStateLayer, LayerStateMask,
    LineWeight as DxfLineWeight, Transparency as DxfTransparency,
};
use cad_db::{LayerAttributes, LayerLineWeight};

/// Stable export diagnostic: a whole named layer state could not be written
/// (its active layer is not in the output layer table, its active-layer row is
/// not representable, or an active-layer row could not be created).
pub(crate) const LAYER_STATE_NOT_WRITTEN_CODE: &str = "export.layer_state_not_written";
/// Stable export diagnostic: one captured layer row of a state was not written
/// (the layer was deleted after the state was saved, the output layer table has
/// no such row, or the row's colour/lineweight is outside the DXF range).
pub(crate) const LAYER_STATE_LAYER_NOT_WRITTEN_CODE: &str = "export.layer_state_layer_not_written";
/// Stable export diagnostic: a state row's stored linetype names no row of this
/// drawing's linetype table (or differs from its stored spelling), so the row is
/// written with `Continuous`.
pub(crate) const LAYER_STATE_LINETYPE_SUBSTITUTED_CODE: &str =
    "export.layer_state_linetype_substituted";
/// Stable export diagnostic: a state row's stored RGB differs from its ACI
/// palette colour; the XRecord stores the ACI only, so the RGB comes back from
/// the palette.
pub(crate) const LAYER_STATE_COLOR_RGB_DROPPED_CODE: &str = "export.layer_state_color_rgb_dropped";
/// Stable export diagnostic: a state's session visibility override has no
/// representation in an `ACAD_LAYERSTATES` XRecord and was not written.
pub(crate) const LAYER_STATE_OVERRIDE_DROPPED_CODE: &str = "export.layer_state_override_dropped";

/// Carry the database's named layer states into the output document's
/// `ACAD_LAYERSTATES` dictionary as one `XRECORD` per state, in save order.
///
/// Each state is stored through acadrust's own [`CadDocument::store_layer_state`]
/// API, which creates/updates the `ACAD_LAYERSTATES` dictionary under the layer
/// table's extension dictionary, allocates handles, and encodes the row
/// properties with the same group codes the reader decodes. This pass runs
/// **after** the table pass so the output `LAYER` and `LTYPE` entries exist; the
/// handles the encoded rows reference (layer group `330`, linetype group `331`)
/// must be non-null before the state is stored, so the entries a state names are
/// given their handles here (the writers would otherwise assign table-entry
/// handles only after this pass).
///
/// # Mapping (the reverse of `layer_state_library`)
///
/// * `name`, `description`, `restore_mask` → state header name/description/mask;
/// * `space_raw` → the `290` boolean (`0`/`1`);
/// * `active_layer` id → the layer table row's name (`current_layer`);
/// * each captured `(LayerId, LayerAttributes)` → one layer row in layer-id
///   order: flags, ACI or true colour, linetype name, lineweight, plot-style
///   name, opacity as the layer table's own 8-bit alpha byte
///   (`round((1 - opacity) * 255)`), and **no** colour-book identity (the stored
///   row carries none);
/// * `overrides` has no XRecord field and is reported per entry.
///
/// # Report
///
/// The default document (empty block) returns before touching the document or
/// the report: no object is added, no handle is allocated, no diagnostic is
/// emitted, so the output bytes stay as they were.
///
/// A state whose active layer is absent from the layer table is not written and
/// reports `export.layer_state_not_written`. A captured row whose layer no
/// longer exists (a real user action: the layer was deleted after the state was
/// saved), whose colour ACI is `0` (decodes as ByBlock), or whose lineweight
/// exceeds the DXF `370` range is not written and reports
/// `export.layer_state_layer_not_written`. A row whose linetype is not in the
/// drawing's linetype table, whose ACI carries an inconsistent RGB, or whose
/// state carries session overrides is written with the documented substitution
/// and reports `export.layer_state_linetype_substituted`,
/// `export.layer_state_color_rgb_dropped` or `export.layer_state_override_dropped`.
/// A state with no capturable active row is skipped rather than written in a
/// shape our reader would refuse.
///
/// Returns `(converted, dropped)` so the caller can fold both counts into the
/// export report (they drive `Completeness`).
pub(crate) fn write_layer_states(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) -> (usize, usize) {
    let block = database.layer_states();
    if block.is_empty() {
        return (0, 0);
    }
    let mut converted = 0usize;
    let mut dropped = 0usize;

    for state in block.states() {
        let Some(active) = database.layer(state.active_layer) else {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: LAYER_STATE_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named layer state '{}' was not written: its active layer id {} is not in the \
                     drawing's layer table, so the state has no current layer to store",
                    state.name, state.active_layer.0
                ),
            });
            continue;
        };
        let current_layer = active.name.clone();

        // The active layer's captured row must exist and be representable; the
        // stored block's validator guarantees the row exists, and a state whose
        // active row cannot be written is skipped as a whole (writing it without
        // its active row would produce a state our reader refuses).
        let Some(active_attributes) = state.attributes.get(&state.active_layer) else {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: LAYER_STATE_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named layer state '{}' was not written: its active layer id {} has no \
                     captured row in the state",
                    state.name, state.active_layer.0
                ),
            });
            continue;
        };
        if let Err(reason) = export_state_color(active_attributes)
            .and_then(|_| export_state_lineweight(active_attributes.lineweight))
        {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: LAYER_STATE_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named layer state '{}' was not written: its active layer row cannot be \
                     represented in an ACAD_LAYERSTATES XRecord ({reason})",
                    state.name
                ),
            });
            continue;
        }

        let mut layers: Vec<LayerStateLayer> = Vec::with_capacity(state.attributes.len());
        let mut active_written = false;
        for (layer_id, attributes) in &state.attributes {
            let Some(layer) = database.layer(*layer_id) else {
                dropped += 1;
                report.entries.push(ExportDiagnostic {
                    object: None,
                    code: LAYER_STATE_LAYER_NOT_WRITTEN_CODE.into(),
                    outcome: report::ExportOutcome::Dropped,
                    message: format!(
                        "named layer state '{}': the captured row for layer id {} was not written \
                         because the drawing's layer table has no such layer (it was deleted after \
                         the state was saved)",
                        state.name, layer_id.0
                    ),
                });
                continue;
            };
            let layer_name = layer.name.clone();
            let Some(layer_handle) = ensure_layer_handle(doc, &layer_name) else {
                dropped += 1;
                report.entries.push(ExportDiagnostic {
                    object: None,
                    code: LAYER_STATE_LAYER_NOT_WRITTEN_CODE.into(),
                    outcome: report::ExportOutcome::Dropped,
                    message: format!(
                        "named layer state '{}': the captured row for layer '{}' was not written \
                         because the output document has no such layer table entry",
                        state.name, layer_name
                    ),
                });
                continue;
            };
            let (color, rgb_dropped) = match export_state_color(attributes) {
                Ok(value) => value,
                Err(reason) => {
                    dropped += 1;
                    report.entries.push(ExportDiagnostic {
                        object: None,
                        code: LAYER_STATE_LAYER_NOT_WRITTEN_CODE.into(),
                        outcome: report::ExportOutcome::Dropped,
                        message: format!(
                            "named layer state '{}': the captured row for layer '{}' was not \
                             written ({reason})",
                            state.name, layer_name
                        ),
                    });
                    continue;
                }
            };
            if rgb_dropped {
                converted += 1;
                report.entries.push(ExportDiagnostic {
                    object: None,
                    code: LAYER_STATE_COLOR_RGB_DROPPED_CODE.into(),
                    outcome: report::ExportOutcome::Converted,
                    message: format!(
                        "named layer state '{}' layer '{}': the stored ACI {:?} carries RGB {:?}, \
                         which differs from that ACI's palette colour; the layer-state row stores \
                         the ACI index only, so the RGB comes back from the palette",
                        state.name, layer_name, attributes.color.aci, attributes.color.rgb
                    ),
                });
            }
            let line_weight = match export_state_lineweight(attributes.lineweight) {
                Ok(value) => value,
                Err(reason) => {
                    dropped += 1;
                    report.entries.push(ExportDiagnostic {
                        object: None,
                        code: LAYER_STATE_LAYER_NOT_WRITTEN_CODE.into(),
                        outcome: report::ExportOutcome::Dropped,
                        message: format!(
                            "named layer state '{}': the captured row for layer '{}' was not \
                             written ({reason})",
                            state.name, layer_name
                        ),
                    });
                    continue;
                }
            };
            let (line_type, linetype_substituted) =
                resolve_state_linetype(doc, database, &attributes.linetype);
            if linetype_substituted {
                converted += 1;
                report.entries.push(ExportDiagnostic {
                    object: None,
                    code: LAYER_STATE_LINETYPE_SUBSTITUTED_CODE.into(),
                    outcome: report::ExportOutcome::Converted,
                    message: format!(
                        "named layer state '{}' layer '{}': linetype '{}' is not a row of this \
                         drawing's linetype table (or differs from its stored spelling); the \
                         layer-state row is written with '{}'",
                        state.name, layer_name, attributes.linetype, line_type
                    ),
                });
            }
            let alpha = ((1.0 - attributes.opacity.clamp(0.0, 1.0)) * 255.0).round() as u8;
            layers.push(LayerStateLayer {
                layer_handle,
                layer_name: layer_name.clone(),
                off: attributes.off,
                frozen: attributes.frozen,
                locked: attributes.locked,
                plottable: attributes.plottable,
                new_viewport_frozen: attributes.frozen_in_new_viewport,
                color,
                color_name: None,
                book_name: None,
                line_type,
                line_weight,
                plot_style: attributes.plot_style.clone().unwrap_or_default(),
                transparency: Some(DxfTransparency::Explicit(alpha)),
            });
            if *layer_id == state.active_layer {
                active_written = true;
            }
        }

        if !active_written {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: LAYER_STATE_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named layer state '{}' was not written: its active layer row could not be \
                     written, and a state without its active layer row is not readable",
                    state.name
                ),
            });
            continue;
        }

        let acad_state = LayerState {
            name: state.name.clone(),
            description: state.description.clone(),
            mask: LayerStateMask::from_bits(state.restore_mask as u32),
            hidden: state.space_raw != 0,
            current_layer,
            layers,
        };
        let _ = doc.store_layer_state(acad_state);

        // Session visibility overrides are not part of an ACAD layer state: say
        // so per entry instead of dropping them silently.
        for layer_id in state.overrides.keys() {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: LAYER_STATE_OVERRIDE_DROPPED_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named layer state '{}': the session visibility override for layer id {} \
                     cannot be stored in an ACAD_LAYERSTATES XRecord; the state is written \
                     without it",
                    state.name, layer_id.0
                ),
            });
        }
    }

    (converted, dropped)
}

/// Map a stored layer colour onto the DXF layer-state colour.
///
/// An ACI (`Some(index)`) is written as the index only; the row's RGB is not
/// stored separately and the reader recomputes it from the palette, so a stored
/// RGB that differs from the palette colour is reported as a conversion
/// (`Ok((_, true))`). ACI `0` is ByBlock and cannot be named by a layer-state
/// row (it would decode as a symbolic colour our reader refuses), so it is an
/// error. A true colour (`None`) is written as the RGB triple.
fn export_state_color(attributes: &LayerAttributes) -> Result<(DxfColor, bool), String> {
    match attributes.color.aci {
        Some(0) => Err(
            "colour ACI 0 is ByBlock, which cannot be stored as a layer-state row colour".into(),
        ),
        Some(index) => {
            let palette = DxfColor::Index(index).rgb().map(|(r, g, b)| [r, g, b]);
            let rgb_dropped = palette.is_some_and(|palette| palette != attributes.color.rgb);
            Ok((DxfColor::Index(index), rgb_dropped))
        }
        None => Ok((
            DxfColor::Rgb {
                r: attributes.color.rgb[0],
                g: attributes.color.rgb[1],
                b: attributes.color.rgb[2],
            },
            false,
        )),
    }
}

/// Map a stored lineweight onto the DXF `370` value.
///
/// The stored `Hundredths` variant is a `u16`, while DXF group `370` is an
/// `i16`; a value that would wrap negative is refused rather than written as a
/// different weight.
fn export_state_lineweight(weight: LayerLineWeight) -> Result<DxfLineWeight, String> {
    match weight {
        LayerLineWeight::Hundredths(value) if value > i16::MAX as u16 => Err(format!(
            "lineweight {value} hundredths of a millimetre exceeds the DXF group 370 range \
             0..=32767"
        )),
        LayerLineWeight::Hundredths(value) => Ok(DxfLineWeight::Value(value as i16)),
        LayerLineWeight::Default => Ok(DxfLineWeight::Default),
        LayerLineWeight::ByLayer => Ok(DxfLineWeight::ByLayer),
    }
}

/// Resolve the linetype name a state row can carry in the output document.
///
/// The row references a linetype by handle in DXF/DWG (group `331`), and
/// acadrust resolves that handle back to the output linetype table's name. The
/// name written is therefore the drawing's linetype row name when the stored
/// name resolves case-insensitively; otherwise it is the documented `Continuous`
/// default (which the DXF writer's own default linetype table always defines).
/// The second return value is true when the written name differs from the stored
/// one (case/whitespace normalisation, or substitution of an unknown name).
fn resolve_state_linetype(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    name: &str,
) -> (String, bool) {
    let trimmed = name.trim();
    let mut resolved = "Continuous".to_string();
    if !trimmed.is_empty() {
        if let Some(linetype) = database
            .linetypes()
            .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(trimmed))
        {
            let actual = linetype.name.trim();
            if doc.line_types.get(actual).is_some() {
                resolved = actual.to_string();
            }
        } else if trimmed.eq_ignore_ascii_case("Continuous") {
            resolved = "Continuous".to_string();
        }
    }
    let _ = ensure_linetype_handle(doc, &resolved);
    let substituted = name != resolved.as_str();
    (resolved, substituted)
}

/// The output layer table entry's handle, allocating one when the table entry
/// was written with a NULL handle.
///
/// `store_layer_state` encodes group `330` with the layer entry's handle at call
/// time; the writers assign NULL table-entry handles only on their output copy
/// after this pass, so without this the XRecord would name layer handle `0` and
/// the reader could not resolve the layer.
fn ensure_layer_handle(doc: &mut CadDocument, name: &str) -> Option<Handle> {
    let handle = doc.layers.get(name)?.handle;
    if !handle.is_null() {
        return Some(handle);
    }
    let allocated = doc.allocate_handle();
    doc.layers.get_mut(name)?.handle = allocated;
    Some(allocated)
}

/// The output linetype table entry's handle, allocating one when it is NULL (the
/// same reason as [`ensure_layer_handle`], for group `331`).
fn ensure_linetype_handle(doc: &mut CadDocument, name: &str) -> Option<Handle> {
    let handle = doc.line_types.get(name)?.handle;
    if !handle.is_null() {
        return Some(handle);
    }
    let allocated = doc.allocate_handle();
    doc.line_types.get_mut(name)?.handle = allocated;
    Some(allocated)
}

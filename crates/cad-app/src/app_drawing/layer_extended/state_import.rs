//! `LAYERSTATE IMPORT`: validate one decoded `.las` state against the
//! authoritative drawing and install it in the session store.
//!
//! All validation happens **before** the store is touched: every named layer
//! must already exist in the drawing (import never creates layers), every
//! named linetype must resolve in the drawing's linetype table, the current
//! layer must be one of the captured rows, and the name conflict/cap rules are
//! checked with the same semantics as `LAYERSTATE SAVE`. The only mutation is
//! one `LayerStates` upsert, so a refusal leaves the store, the drawing
//! revision and the undo history untouched. Like `LAYERSTATE SAVE`, this is a
//! store write, not a layer-table edit: there is no layer-patch undo step.

use std::collections::BTreeMap;

use cad_db::{LayerAttributes, LayerColor};

use super::*;
use crate::layer_state_las::LayerStateImportCommand;
use crate::layers::LayerOverrideSet;

/// Resolve a linetype name exactly first, then by a unique case-insensitive
/// match — the same rule `layer.property.value` uses when it writes a layer's
/// linetype. `None` means the drawing has no unique matching row.
fn resolve_linetype(drawing: &DrawingDatabase, name: &str) -> Option<String> {
    // `Continuous` is the drawing's implicit default linetype and is not
    // required to have a stored table row.
    if name.eq_ignore_ascii_case(cad_db::DEFAULT_LINETYPE_NAME) {
        return Some(cad_db::DEFAULT_LINETYPE_NAME.to_string());
    }
    if let Some(entry) = drawing.linetypes().find(|entry| entry.name == name) {
        return Some(entry.name.clone());
    }
    let mut matches = drawing
        .linetypes()
        .filter(|entry| entry.name.eq_ignore_ascii_case(name));
    let first = matches.next()?;
    matches.next().is_none().then(|| first.name.clone())
}

pub(super) fn import_layer_state(
    session: &mut SessionState,
    drawing: &DrawingDatabase,
    import: &LayerStateImportCommand,
) -> CadResult<CommandOutcome> {
    let state = &import.state;
    let mut attributes: BTreeMap<LayerId, LayerAttributes> = BTreeMap::new();
    for row in &state.layers {
        let id = super::super::layer_edit::lookup_layer(drawing, &row.name)
            .map_err(|error| {
                invalid(
                    "layerstate",
                    "import_layer_ambiguous",
                    format!("{} (while resolving the .las layer '{}')", error, row.name),
                )
            })?
            .ok_or_else(|| {
                invalid(
                    "layerstate",
                    "import_missing_layer",
                    format!(
                        "the .las state '{}' names layer '{}' which this drawing does not have; \
                         LAYERSTATE IMPORT does not create layers",
                        state.name, row.name
                    ),
                )
            })?;
        if attributes.contains_key(&id) {
            return Err(invalid(
                "layerstate",
                "import_duplicate_layer",
                format!(
                    "two .las layer names resolve to the same drawing layer '{}'",
                    row.name
                ),
            ));
        }
        let linetype = resolve_linetype(drawing, &row.linetype).ok_or_else(|| {
            invalid(
                "layerstate",
                "import_missing_linetype",
                format!(
                    "the .las state '{}' names linetype '{}' for layer '{}', which this drawing's \
                     linetype table does not define",
                    state.name, row.linetype, row.name
                ),
            )
        })?;
        let rgb =
            crate::property_value::rgb_for_aci(u16::from(row.color_aci)).ok_or_else(|| {
                invalid(
                    "layerstate",
                    "import_invalid_color",
                    format!(
                        "layer '{}' has ACI colour {}, which has no sRGB value in the palette",
                        row.name, row.color_aci
                    ),
                )
            })?;
        attributes.insert(
            id,
            LayerAttributes {
                off: row.off,
                frozen: row.frozen,
                frozen_in_new_viewport: row.frozen_in_new_viewport,
                locked: row.locked,
                xref_dependent: false,
                plottable: row.plottable,
                color: LayerColor {
                    aci: Some(row.color_aci),
                    rgb,
                },
                linetype,
                lineweight: row.lineweight,
                opacity: 1.0,
                plot_style: (!row.plot_style.is_empty()).then(|| row.plot_style.clone()),
            },
        );
    }

    let active_layer = super::super::layer_edit::lookup_layer(drawing, &state.current_layer)
        .map_err(|error| {
            invalid(
                "layerstate",
                "import_layer_ambiguous",
                format!("{} (while resolving the .las current layer)", error),
            )
        })?
        .ok_or_else(|| {
            invalid(
                "layerstate",
                "import_missing_layer",
                format!(
                    "the .las state '{}' names current layer '{}' which this drawing does not \
                     have; LAYERSTATE IMPORT does not create layers",
                    state.name, state.current_layer
                ),
            )
        })?;
    if !attributes.contains_key(&active_layer) {
        return Err(invalid(
            "layerstate",
            "import_current_layer_missing",
            format!(
                "the .las state '{}' names current layer '{}' which resolves to a row the state \
                 does not capture",
                state.name, state.current_layer
            ),
        ));
    }

    let existing = session.layer_states.resolve(&state.name).is_some();
    if existing && !import.replace {
        return Err(invalid(
            "layerstate",
            "import_exists",
            format!(
                "the drawing already has a layer state named '{}'; add REPLACE to overwrite it",
                state.name
            ),
        ));
    }
    if !existing && session.layer_states.len() >= crate::LAYER_STATE_CAP {
        return Err(invalid(
            "layerstate",
            "import_capacity",
            format!(
                "the layer-state store already holds its cap of {} states; delete one before \
                 importing",
                crate::LAYER_STATE_CAP
            ),
        ));
    }

    let layer_count = attributes.len();
    let replaced = session.layer_states.save_with_metadata(
        &state.name,
        state.description.clone(),
        state.restore_mask,
        state.space_raw,
        attributes,
        active_layer,
        LayerOverrideSet::new(),
    );
    Ok(CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "layerstate.imported".into(),
            message: format!(
                "LAYERSTATE: imported state '{}' with {layer_count} layer(s) from a .las file \
                 ({}); the layer table and undo history were not modified",
                state.name,
                if replaced {
                    "replaced the existing state"
                } else {
                    "new state"
                }
            ),
        }],
        measurement: None,
        point_report: None,
    })
}

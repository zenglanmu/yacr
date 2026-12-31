//! Named layer-state import (`ACAD_LAYERSTATES` dictionary).
//!
//! AutoCAD keeps named layer states as `XRECORD`s in the `ACAD_LAYERSTATES`
//! dictionary owned by the layer table's extension dictionary. acadrust exposes
//! that object graph semantically through [`CadDocument::layer_states`], which
//! returns one [`acadrust::LayerState`] per dictionary entry (in dictionary
//! order, i.e. save order) with:
//!
//! * the state header: name, description, restore mask (`91`), hidden (`290`)
//!   and current layer name (`302`);
//! * one row per captured layer: layer handle (`330`), flags (`90`: off, frozen,
//!   locked, plottable, new-viewport frozen), colour (`62`/`92`/`420`), colour
//!   book/name (`300`), linetype handle (`331`), lineweight (`370`), plot-style
//!   name (`1`) and transparency (`440`).
//!
//! This module maps what this build's [`cad_db::NamedLayerStateRecord`] can
//! express and nothing else. The mapping is:
//!
//! | source `LayerState` | stored `NamedLayerStateRecord` |
//! |---|---|
//! | dictionary entry name | `name` (must be non-empty, trimmed, control-free) |
//! | `description` | `description` (must be control-free) |
//! | `mask.bits()` | `restore_mask` (verbatim, including unknown bits) |
//! | `hidden` (`290` bool) | `space_raw` (`0`/`1`, raw) |
//! | `current_layer` name | `active_layer` (resolved layer id, case-insensitively) |
//! | `layers[].layer_handle` | row key `LayerId` (the imported table position) |
//! | `layers[].off/frozen/locked/plottable/new_viewport_frozen` | same named `LayerAttributes` fields |
//! | `layers[].color` ACI or true colour | `LayerColor { aci, rgb }` |
//! | `layers[].line_type` | `linetype` (empty resolves to the documented `Continuous` default) |
//! | `layers[].line_weight` | `lineweight` (raw 1/100 mm, `Default`, `ByLayer`) |
//! | `layers[].plot_style` | `plot_style` (trimmed; empty is `None`) |
//! | `layers[].transparency` explicit alpha | `opacity` (`1 - alpha/255`) |
//! | — | `overrides` is empty (a native layer state carries no session overrides) |
//!
//! The live layer table supplies one row attribute the state XRecord cannot
//! carry: `xref_dependent` is read from the source layer entry at the same
//! handle, so a state captured from an xref-dependent layer keeps that flag.
//!
//! # Refusals, never guesses
//!
//! A state is imported only when every captured row and property is exactly
//! representable. Otherwise the **whole state is skipped** with one named
//! `import.layer_state_*` finding; nothing is repaired, truncated or
//! approximated. Named cases:
//!
//! * `import.layer_state_name_invalid` — empty/untrimmed/control-character name;
//! * `import.layer_state_name_duplicate` — a state of that name (ASCII
//!   case-insensitive) was already imported;
//! * `import.layer_state_capacity` — more than [`cad_db::LAYER_STATE_CAP`]
//!   states; the first 32 in dictionary order are imported and the rest skipped;
//! * `import.layer_state_description_invalid` — description with a control
//!   character;
//! * `import.layer_state_layer_missing` — a captured row's layer handle names no
//!   layer of the imported layer table;
//! * `import.layer_state_layer_duplicate` — one state captures the same layer
//!   twice;
//! * `import.layer_state_active_layer_missing` — the state's current layer does
//!   not resolve to a captured row;
//! * `import.layer_state_unsupported` — a property this build's row model cannot
//!   express: a colour-book/colour-name identity (`300`), a symbolic colour
//!   (`ByLayer`/`ByBlock`/`None`), a `ByBlock` lineweight, a negative concrete
//!   lineweight, or a transparency that is absent (`440` missing/unknown) or
//!   symbolic.
//!
//! Each finding is an `import.*` diagnostic, so the import report is `Partial`
//! rather than `Complete` whenever a state was skipped. A file with no
//! `ACAD_LAYERSTATES` dictionary yields the empty default block and no findings.

use std::collections::{BTreeMap, HashMap};

use acadrust::{CadDocument, Color, LayerStateLayer, LineWeight, Transparency};
use cad_db::{
    DocumentLayerStates, LayerAttributes, LayerColor, LayerLineWeight, NamedLayerStateRecord,
    LAYER_STATE_CAP,
};
use cad_domain::LayerId;

use crate::style::{dwg_transparency_to_opacity, layer_aci, layer_rgb};

/// Stable diagnostic code: a state carries a property or row this build's
/// stored layer-state row cannot express, so the state was skipped.
pub(crate) const LAYER_STATE_UNSUPPORTED_CODE: &str = "import.layer_state_unsupported";
/// Stable diagnostic code: more states than [`cad_db::LAYER_STATE_CAP`]; the
/// excess was skipped (reported once, naming the first skipped state).
pub(crate) const LAYER_STATE_CAPACITY_CODE: &str = "import.layer_state_capacity";
/// Stable diagnostic code: a state name fails the stored-name rules.
pub(crate) const LAYER_STATE_NAME_INVALID_CODE: &str = "import.layer_state_name_invalid";
/// Stable diagnostic code: a second state of the same name (case-insensitively).
pub(crate) const LAYER_STATE_NAME_DUPLICATE_CODE: &str = "import.layer_state_name_duplicate";
/// Stable diagnostic code: a state description carries a control character.
pub(crate) const LAYER_STATE_DESCRIPTION_CODE: &str = "import.layer_state_description_invalid";
/// Stable diagnostic code: a captured row names a layer outside the imported
/// layer table.
pub(crate) const LAYER_STATE_LAYER_MISSING_CODE: &str = "import.layer_state_layer_missing";
/// Stable diagnostic code: one state captures the same layer more than once.
pub(crate) const LAYER_STATE_LAYER_DUPLICATE_CODE: &str = "import.layer_state_layer_duplicate";
/// Stable diagnostic code: the state's current layer does not resolve to one of
/// its captured rows.
pub(crate) const LAYER_STATE_ACTIVE_LAYER_CODE: &str = "import.layer_state_active_layer_missing";

/// One named finding from the layer-state import.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LayerStateFinding {
    /// Stable `import.*` diagnostic code.
    pub(crate) code: &'static str,
    /// Human-facing detail naming the state and the skipped data.
    pub(crate) detail: String,
}

/// The named layer-state block read from the file plus its findings.
#[derive(Debug, Clone, Default)]
pub(crate) struct ImportedLayerStates {
    pub(crate) states: DocumentLayerStates,
    pub(crate) unsupported: Vec<LayerStateFinding>,
}

/// Read the drawing's named layer states from `ACAD_LAYERSTATES`.
///
/// `layer_ids` is the importer's layer-name → database-id map built by
/// [`crate::builder`]; the handle → id map is rebuilt from the same layer-table
/// iteration so a state row's handle addresses the same imported layer the
/// builder inserted. A file without the dictionary yields the empty block and
/// no findings.
pub(crate) fn read_layer_states(
    acad: &CadDocument,
    layer_ids: &HashMap<String, LayerId>,
) -> ImportedLayerStates {
    let mut findings: Vec<LayerStateFinding> = Vec::new();
    let mut rows: Vec<NamedLayerStateRecord> = Vec::new();
    let mut cap_reported = false;

    // Source layer handle → (imported layer id, xref-dependency flag). The
    // builder assigns ids by layer-table position, so this mirrors `read_layers`
    // exactly.
    let mut layers_by_handle: HashMap<u64, (LayerId, bool)> = HashMap::new();
    for (index, layer) in acad.layers.iter().enumerate() {
        layers_by_handle.insert(
            layer.handle.value(),
            (LayerId(index as u128), layer.flags.xref_dependent),
        );
    }
    let resolve_layer_name = |name: &str| -> Option<LayerId> {
        if let Some(id) = layer_ids.get(name) {
            return Some(*id);
        }
        layer_ids
            .iter()
            .find(|(table_name, _)| table_name.eq_ignore_ascii_case(name))
            .map(|(_, id)| *id)
    };

    for state in acad.layer_states() {
        let name = state.name.as_str();
        if name.trim().is_empty() || name.trim() != name || name.chars().any(char::is_control) {
            findings.push(LayerStateFinding {
                code: LAYER_STATE_NAME_INVALID_CODE,
                detail: format!(
                    "named layer state {name:?} was skipped: its name must be non-empty, trimmed \
                     and free of control characters to be stored"
                ),
            });
            continue;
        }
        if rows.iter().any(|row| row.name.eq_ignore_ascii_case(name)) {
            findings.push(LayerStateFinding {
                code: LAYER_STATE_NAME_DUPLICATE_CODE,
                detail: format!(
                    "named layer state '{name}' was skipped: the drawing already carries a state \
                     with that name (names are case-insensitive)"
                ),
            });
            continue;
        }
        if rows.len() >= LAYER_STATE_CAP {
            if !cap_reported {
                cap_reported = true;
                findings.push(LayerStateFinding {
                    code: LAYER_STATE_CAPACITY_CODE,
                    detail: format!(
                        "the ACAD_LAYERSTATES dictionary carries more than {LAYER_STATE_CAP} \
                         named layer states; '{name}' and any later states were not imported (the \
                         stored block holds at most {LAYER_STATE_CAP} states)"
                    ),
                });
            }
            continue;
        }
        if state.description.chars().any(char::is_control) {
            findings.push(LayerStateFinding {
                code: LAYER_STATE_DESCRIPTION_CODE,
                detail: format!(
                    "named layer state '{name}' was skipped: its description carries a control \
                     character and cannot be stored"
                ),
            });
            continue;
        }

        let mut attributes: BTreeMap<LayerId, LayerAttributes> = BTreeMap::new();
        let mut skipped: Option<LayerStateFinding> = None;
        for saved in &state.layers {
            let Some((layer_id, xref_dependent)) =
                layers_by_handle.get(&saved.layer_handle.value()).copied()
            else {
                skipped = Some(LayerStateFinding {
                    code: LAYER_STATE_LAYER_MISSING_CODE,
                    detail: format!(
                        "named layer state '{name}' was skipped: its row for layer {:?} (handle \
                         0x{:X}) does not name a layer in the imported layer table",
                        saved.layer_name,
                        saved.layer_handle.value()
                    ),
                });
                break;
            };
            if attributes.contains_key(&layer_id) {
                skipped = Some(LayerStateFinding {
                    code: LAYER_STATE_LAYER_DUPLICATE_CODE,
                    detail: format!(
                        "named layer state '{name}' was skipped: more than one row captures layer \
                         {:?} (layer id {})",
                        saved.layer_name, layer_id.0
                    ),
                });
                break;
            }
            match layer_state_attributes(saved, xref_dependent) {
                Ok(attributes_row) => {
                    attributes.insert(layer_id, attributes_row);
                }
                Err(reason) => {
                    skipped = Some(LayerStateFinding {
                        code: LAYER_STATE_UNSUPPORTED_CODE,
                        detail: format!("named layer state '{name}' was skipped: {reason}"),
                    });
                    break;
                }
            }
        }
        if let Some(finding) = skipped {
            findings.push(finding);
            continue;
        }

        let Some(active_layer) = resolve_layer_name(&state.current_layer) else {
            findings.push(LayerStateFinding {
                code: LAYER_STATE_ACTIVE_LAYER_CODE,
                detail: format!(
                    "named layer state '{name}' was skipped: its current layer {:?} is not in the \
                     imported layer table",
                    state.current_layer
                ),
            });
            continue;
        };
        if !attributes.contains_key(&active_layer) {
            findings.push(LayerStateFinding {
                code: LAYER_STATE_ACTIVE_LAYER_CODE,
                detail: format!(
                    "named layer state '{name}' was skipped: its current layer {:?} has no \
                     captured row in the state",
                    state.current_layer
                ),
            });
            continue;
        }

        rows.push(NamedLayerStateRecord {
            name: name.to_string(),
            description: state.description.clone(),
            restore_mask: state.mask.bits() as i32,
            space_raw: u8::from(state.hidden),
            attributes,
            active_layer,
            overrides: BTreeMap::new(),
        });
    }

    let states = match DocumentLayerStates::new(rows) {
        Ok(states) => states,
        Err(error) => {
            findings.push(LayerStateFinding {
                code: LAYER_STATE_UNSUPPORTED_CODE,
                detail: format!(
                    "the imported named layer-state block cannot be stored ({error}); no named \
                     layer state was imported"
                ),
            });
            DocumentLayerStates::default()
        }
    };
    ImportedLayerStates {
        states,
        unsupported: findings,
    }
}

/// Map one saved `LayerStateLayer` row onto the stored `LayerAttributes`.
///
/// Returns `Err(reason)` for any property the stored row cannot express; the
/// caller skips the whole state rather than storing a partial or approximated
/// row.
fn layer_state_attributes(
    saved: &LayerStateLayer,
    xref_dependent: bool,
) -> Result<LayerAttributes, String> {
    if saved.color_name.is_some() || saved.book_name.is_some() {
        return Err(format!(
            "layer {:?} carries a colour-book identity (colour name {:?}, book {:?}), which this \
             build's layer-state rows do not model",
            saved.layer_name, saved.color_name, saved.book_name
        ));
    }
    let color = match saved.color {
        Color::Index(_) => LayerColor {
            aci: layer_aci(saved.color),
            rgb: layer_rgb(saved.color),
        },
        Color::Rgb { r, g, b } => LayerColor {
            aci: None,
            rgb: [r, g, b],
        },
        other => {
            return Err(format!(
                "layer {:?} has a symbolic colour ({other:?}), which a stored layer-state row \
                 cannot express (only an ACI index or a true colour is representable)",
                saved.layer_name
            ));
        }
    };
    let lineweight = match saved.line_weight {
        LineWeight::Value(value) if value < 0 => {
            return Err(format!(
                "layer {:?} has a negative lineweight value {value}, which the stored hundredths \
                 row cannot express",
                saved.layer_name
            ));
        }
        LineWeight::Value(value) => LayerLineWeight::Hundredths(value as u16),
        LineWeight::Default => LayerLineWeight::Default,
        LineWeight::ByLayer => LayerLineWeight::ByLayer,
        LineWeight::ByBlock => {
            return Err(format!(
                "layer {:?} has a ByBlock lineweight, which a stored layer-state row cannot \
                 express",
                saved.layer_name
            ));
        }
    };
    let opacity = match saved.transparency {
        Some(Transparency::Explicit(alpha)) => dwg_transparency_to_opacity(alpha),
        Some(other) => {
            return Err(format!(
                "layer {:?} has symbolic transparency {other:?}, which a stored layer-state row \
                 cannot express (only an explicit alpha is representable)",
                saved.layer_name
            ));
        }
        None => {
            return Err(format!(
                "layer {:?} stores no transparency value (group 440 absent or an unknown method), \
                 which this build's opacity row cannot represent",
                saved.layer_name
            ));
        }
    };
    // An empty linetype name means the source did not resolve one; `Continuous`
    // is the documented DXF default the layer-table import uses for the same
    // case.
    let linetype = {
        let trimmed = saved.line_type.trim();
        if trimmed.is_empty() {
            "Continuous".to_string()
        } else {
            trimmed.to_string()
        }
    };
    let plot_style = {
        let trimmed = saved.plot_style.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    };
    Ok(LayerAttributes {
        off: saved.off,
        frozen: saved.frozen,
        frozen_in_new_viewport: saved.new_viewport_frozen,
        locked: saved.locked,
        xref_dependent,
        plottable: saved.plottable,
        color,
        linetype,
        lineweight,
        opacity,
        plot_style,
    })
}

//! The block-attribute read model behind `cad_status.blockAttributes`.
//!
//! Additive, optional block: a document with no attribute definitions still
//! reports the block (with empty `blocks[]` and no `selectedInsert`), and a
//! session without a document omits the key entirely. Every row is a copy of
//! real database state projected by `cad_app::block_attribute_status`:
//!
//! * `blocks[]` — one row per block definition that owns an `ATTDEF`, its real
//!   reference counts and its definitions in declared order;
//! * `selectedInsert` — the one selected top-level `INSERT`, its block name and
//!   its stored values, with the prompt and flags resolved from the matching
//!   definition (the edit authority). When the reference carries projected
//!   read-only dynamic-block parameter values (projected at import time from
//!   its saved evaluation cache), they appear as `dynamicParameters[]`;
//!   the key is omitted when empty so an ordinary reference's wire is
//!   unchanged.
//! * `applyChangesToExistingReferences` — the session's real
//!   `BATTMAN SETTINGS APPLY ON|OFF` switch (default `true`), which gates
//!   `BATTMAN APPLY`. It is session state only: it is not persisted to disk and
//!   `ATTSYNC` ignores it.
//!
//! Nothing here invents a row, a prompt or a flag: `multiple lines` is the
//! stored minor-74 `AttributeFlags::multiple_lines` bit, and a value with no
//! current definition reports `prompt: null`.

use serde::Serialize;

use super::CadDynamicBlockParameterStatus;

/// The `ATTDEF` flag bits of one definition/value row.
///
/// The flags are projected as independent booleans (never a raw `AFLAGS`
/// integer), matching [`cad_domain::AttributeFlags`]; the Block Attribute
/// Manager's `Modes` column renders them as letters in the chrome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBlockAttributeFlags {
    pub invisible: bool,
    pub constant: bool,
    pub verify: bool,
    pub preset: bool,
    pub locked_position: bool,
    pub annotative: bool,
    /// Multi-line attribute definition/value (minor 74 embedded MTEXT flag).
    pub multiple_lines: bool,
}

impl CadBlockAttributeFlags {
    pub(crate) fn from_flags(flags: cad_domain::AttributeFlags) -> Self {
        Self {
            invisible: flags.invisible,
            constant: flags.constant,
            verify: flags.verify,
            preset: flags.preset,
            locked_position: flags.locked_position,
            annotative: flags.annotative,
            multiple_lines: flags.multiple_lines,
        }
    }
}

/// One `ATTDEF` row of a block definition (`cad_status.blockAttributes.blocks[].attributes[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBlockAttributeDefinitionStatus {
    pub tag: String,
    /// The stored prompt (`""` when the source left it empty).
    pub prompt: String,
    pub default_value: String,
    /// The definition's ordering key (`BATTMAN`/`BATTORDER` order).
    pub order: u32,
    pub flags: CadBlockAttributeFlags,
}

/// One block definition that owns attribute definitions
/// (`cad_status.blockAttributes.blocks[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBlockAttributeBlockStatus {
    /// The block's stored name, or `null` for an unnamed definition.
    pub name: Option<String>,
    /// The block id as a decimal string.
    pub block_id: String,
    /// Every `INSERT` of this block in the drawing (all spaces).
    pub reference_count: u64,
    /// The references in the current drawing space.
    pub current_space_reference_count: u64,
    /// The definitions in declared order.
    pub attributes: Vec<CadBlockAttributeDefinitionStatus>,
}

/// One attribute value of the selected `INSERT`
/// (`cad_status.blockAttributes.selectedInsert.attributes[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadInsertAttributeValueStatus {
    pub tag: String,
    /// The matching definition's prompt, or `null` for a stale value with no
    /// current definition row.
    pub prompt: Option<String>,
    pub value: String,
    /// The matching definition's flags (the edit authority), or the value's own
    /// copied flags when no definition matches.
    pub flags: CadBlockAttributeFlags,
    /// The stored text options (`EATTEDIT` Text Options tab).
    pub text: CadInsertAttributeTextStatus,
    /// The stored layer and display properties (`EATTEDIT` Properties tab).
    pub properties: CadInsertAttributePropertiesStatus,
}

/// The text-option fields of one attribute value.
///
/// `rotation` and `oblique` are in **degrees** (matching the typed command
/// grammar; the domain stores radians). `style` is the resolved table name, or
/// `null` when the value references no stored style row.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadInsertAttributeTextStatus {
    pub height: f64,
    pub rotation: f64,
    pub style: Option<String>,
    pub width_factor: f64,
    pub h_align: String,
    pub v_align: String,
    pub wrap_width: Option<f64>,
    pub oblique: f64,
    /// Whole-run X mirror (`Backwards`, DXF group 71 bit 2).
    pub backwards: bool,
    /// Whole-run Y mirror (`Upside down`, DXF group 71 bit 4).
    pub upside_down: bool,
}

/// The layer and display-property tokens of one attribute value.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadInsertAttributePropertiesStatus {
    /// The resolved layer name, or `null` when the layer row is absent.
    pub layer: Option<String>,
    /// Canonical colour token (`ByLayer`, `ByBlock`, `#RRGGBB`).
    pub color: String,
    /// Canonical linetype token.
    pub linetype: String,
    /// Canonical lineweight token.
    pub lineweight: String,
}

/// The one selected top-level `INSERT`
/// (`cad_status.blockAttributes.selectedInsert`), or absent.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSelectedInsertAttributesStatus {
    /// The entity id as a decimal string.
    pub entity_id: String,
    /// The referenced block's stored name, or `null` for an unnamed block.
    pub block: Option<String>,
    /// The block id as a decimal string.
    pub block_id: String,
    /// The stored values in the order the `INSERT` carries them.
    pub attributes: Vec<CadInsertAttributeValueStatus>,
    /// Read-only dynamic-block parameter values of this reference, in source
    /// order (projected at import time from the reference's saved evaluation
    /// cache). Omitted when empty so an ordinary `INSERT` keeps the
    /// pre-existing wire shape; informational only — no action evaluation and
    /// no edit path.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dynamic_parameters: Vec<CadDynamicBlockParameterStatus>,
}

/// The drawing's block-attribute read model (`cad_status.blockAttributes`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBlockAttributes {
    /// One row per block definition with at least one attribute definition.
    pub blocks: Vec<CadBlockAttributeBlockStatus>,
    /// The selected top-level `INSERT`, omitted when the selection is not
    /// exactly one direct `INSERT`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_insert: Option<CadSelectedInsertAttributesStatus>,
    /// The session's `BATTMAN SETTINGS APPLY ON|OFF` switch: whether the
    /// manager's Apply action (`BATTMAN APPLY`) propagates definition changes
    /// to existing references. Session-only; `ATTSYNC` ignores it.
    pub apply_changes_to_existing_references: bool,
}

impl CadBlockAttributes {
    /// Project the `cad-app` read model onto the wire shape.
    pub(crate) fn from_projection(
        blocks: Vec<cad_app::block_attribute_status::BlockAttributeBlockRow>,
        selected: Option<cad_app::block_attribute_status::SelectedInsertAttributes>,
        apply_changes_to_existing_references: bool,
    ) -> Self {
        Self {
            blocks: blocks
                .into_iter()
                .map(|block| CadBlockAttributeBlockStatus {
                    name: block.name,
                    block_id: block.block_id,
                    reference_count: block.reference_count,
                    current_space_reference_count: block.current_space_reference_count,
                    attributes: block
                        .attributes
                        .into_iter()
                        .map(|row| CadBlockAttributeDefinitionStatus {
                            tag: row.tag,
                            prompt: row.prompt,
                            default_value: row.default_value,
                            order: row.order,
                            flags: CadBlockAttributeFlags::from_flags(row.flags),
                        })
                        .collect(),
                })
                .collect(),
            selected_insert: selected.map(|insert| CadSelectedInsertAttributesStatus {
                entity_id: insert.entity_id,
                block: insert.block,
                block_id: insert.block_id,
                attributes: insert
                    .attributes
                    .into_iter()
                    .map(|row| CadInsertAttributeValueStatus {
                        tag: row.tag,
                        prompt: row.prompt,
                        value: row.value,
                        flags: CadBlockAttributeFlags::from_flags(row.flags),
                        text: CadInsertAttributeTextStatus {
                            height: row.text.height,
                            rotation: row.text.rotation,
                            style: row.text.style,
                            width_factor: row.text.width_factor,
                            h_align: align_h_token(row.text.h_align),
                            v_align: align_v_token(row.text.v_align),
                            wrap_width: row.text.wrap_width,
                            oblique: row.text.oblique,
                            backwards: row.text.backwards,
                            upside_down: row.text.upside_down,
                        },
                        properties: CadInsertAttributePropertiesStatus {
                            layer: row.properties.layer,
                            color: row.properties.color,
                            linetype: row.properties.linetype,
                            lineweight: row.properties.lineweight,
                        },
                    })
                    .collect(),
                dynamic_parameters: insert
                    .dynamic_parameters
                    .iter()
                    .map(CadDynamicBlockParameterStatus::from_parameter)
                    .collect(),
            }),
            apply_changes_to_existing_references,
        }
    }
}

fn align_h_token(align: cad_domain::TextAlignH) -> String {
    match align {
        cad_domain::TextAlignH::Left => "left",
        cad_domain::TextAlignH::Center => "center",
        cad_domain::TextAlignH::Right => "right",
    }
    .to_string()
}

fn align_v_token(align: cad_domain::TextAlignV) -> String {
    match align {
        cad_domain::TextAlignV::Baseline => "baseline",
        cad_domain::TextAlignV::Bottom => "bottom",
        cad_domain::TextAlignV::Middle => "middle",
        cad_domain::TextAlignV::Top => "top",
    }
    .to_string()
}

#[cfg(test)]
mod dynamic_parameter_tests {
    use super::*;
    use crate::session::status::CadDynamicBlockParameterValue;

    fn parameter() -> CadDynamicBlockParameterStatus {
        CadDynamicBlockParameterStatus {
            name: "Radial".into(),
            description: "radius".into(),
            type_code: 1,
            units: 2,
            value: CadDynamicBlockParameterValue::Real { value: 20.0 },
            allowed_values: vec![CadDynamicBlockParameterValue::Real { value: 5.0 }],
            read_only: true,
            show: true,
            visible: true,
            parameter_handle: Some(9001),
            source_unresolved: false,
        }
    }

    fn selected(
        parameters: Vec<cad_db::DynamicBlockParameter>,
    ) -> cad_app::block_attribute_status::SelectedInsertAttributes {
        cad_app::block_attribute_status::SelectedInsertAttributes {
            entity_id: "40".into(),
            block: Some("DYN".into()),
            block_id: "2".into(),
            attributes: Vec::new(),
            dynamic_parameters: parameters,
        }
    }

    #[test]
    fn selected_insert_projects_per_reference_dynamic_parameters() {
        let value = serde_json::to_value(CadSelectedInsertAttributesStatus {
            entity_id: "40".into(),
            block: Some("DYN".into()),
            block_id: "2".into(),
            attributes: Vec::new(),
            dynamic_parameters: vec![parameter()],
        })
        .expect("serialize the selected INSERT");
        assert_eq!(value["dynamicParameters"][0]["name"], "Radial");
        assert_eq!(value["dynamicParameters"][0]["value"]["kind"], "real");
        assert_eq!(value["dynamicParameters"][0]["value"]["value"], 20.0);
        assert_eq!(value["dynamicParameters"][0]["readOnly"], true);
    }

    #[test]
    fn an_ordinary_selected_insert_omits_the_dynamic_parameter_field() {
        let value = serde_json::to_value(CadSelectedInsertAttributesStatus {
            entity_id: "40".into(),
            block: Some("DYN".into()),
            block_id: "2".into(),
            attributes: Vec::new(),
            dynamic_parameters: Vec::new(),
        })
        .expect("serialize the selected INSERT");
        assert!(value.get("dynamicParameters").is_none());
    }

    #[test]
    fn from_projection_maps_reference_dynamic_parameters() {
        let attributes = CadBlockAttributes::from_projection(
            Vec::new(),
            Some(selected(vec![cad_db::DynamicBlockParameter {
                name: "Radial".into(),
                description: "radius".into(),
                type_code: 1,
                units: 2,
                value: cad_db::DynamicBlockParameterValue::Real(20.0),
                allowed_values: vec![cad_db::DynamicBlockParameterValue::Real(5.0)],
                show: true,
                visible: true,
                read_only: true,
                parameter_handle: Some(9001),
                source_unresolved: false,
            }])),
            false,
        );
        let value = serde_json::to_value(&attributes).expect("serialize block attributes");
        assert_eq!(
            value["selectedInsert"]["dynamicParameters"][0]["name"],
            "Radial"
        );
        assert_eq!(
            value["selectedInsert"]["dynamicParameters"][0]["value"]["value"],
            20.0
        );

        let empty =
            CadBlockAttributes::from_projection(Vec::new(), Some(selected(Vec::new())), false);
        let value = serde_json::to_value(&empty).expect("serialize block attributes");
        assert!(value["selectedInsert"].get("dynamicParameters").is_none());
    }
}

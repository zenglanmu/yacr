//! The frozen frontend `cad_status` snapshot and its honest projections.
//!
//! Every key is always present, an unknown value is `null`, and a count is
//! never fabricated. The one deliberate exception is [`CadStatus::opened_source`]
//! (ADR-0041 D5): it is an **additive** key that is omitted entirely for any
//! document without a reverse-engineered source, so every other document's wire
//! stays byte-identical. This module carries no host state: it only projects
//! already-derived values.

#![allow(unused_imports, unused_macros)]
use serde::Serialize;

use cad_app::ToolSnapshot;

pub use super::layout_tabs::{
    CadActiveSpace, CadLayoutPaperStatus, CadLayoutTab, CadPlotMargins, CadStatusViewport,
    CadTitleField,
};

use super::command_log::CadCommandLogEntry;
use super::performance::CadPerformance;

pub use super::import_progress::CadImportProgress;
pub use super::make2d_progress::CadMake2DProgress;
pub use super::open_progress::{CadOpenProgress, CadOpenSummary};
pub use super::pointcloud_attach_progress::CadPointCloudAttachProgress;
pub use super::reference_status::CadReferenceStatus;
pub use super::scene_load::CadSceneLoad;

mod assembly_status;
mod block_attributes;
mod classic;
mod document_properties;
mod hatch_edit;
mod multiline_style_status;
mod project_info;
mod scale_status;
mod style_status;
mod tool;
mod tool_params;
mod units;
mod view_status;
mod weld_profile_status;
pub use self::assembly_status::CadAssemblyStatus;
pub use self::block_attributes::{
    CadBlockAttributeBlockStatus, CadBlockAttributeDefinitionStatus, CadBlockAttributeFlags,
    CadBlockAttributes, CadInsertAttributePropertiesStatus, CadInsertAttributeTextStatus,
    CadInsertAttributeValueStatus, CadSelectedInsertAttributesStatus,
};
pub use self::classic::{
    CadBimFamilyParameterStatus, CadBimFamilyStatus, CadBimFamilyTypeStatus, CadBlockStatus,
    CadDynamicBlockParameterStatus, CadDynamicBlockParameterValue, CadGroupMember, CadGroupStatus,
    CadImageAdjustStatus, CadImageClipStatus, CadImageStatus, CadLevelStatus,
    CadSourceSurfaceStatus,
};
pub use self::document_properties::{CadCustomDocumentProperty, CadDocumentProperties};
pub use self::hatch_edit::{
    CadHatchEdit, CadHatchEditColor, CadHatchEditFill, CadHatchEditGradient,
    CadHatchEditTransparency,
};
pub use self::multiline_style_status::CadMultilineStyleStatus;
pub use self::project_info::CadProjectInfoStatus;
pub use self::scale_status::{CadActiveScaleStatus, CadScaleStatus};
pub use self::style_status::{CadDimStyleStatus, CadMLeaderStyleStatus, CadTextStyleStatus};
pub(in crate::session) use self::tool::cad_tool;
pub use self::tool_params::{CadHatchPick, CadToolParameters, CadToolParams};
pub use self::units::CadUnits;
pub use self::view_status::{CadViewCameraStatus, CadViewStatus, CadViewWorkPlaneStatus};
pub use self::weld_profile_status::CadWeldProfileStatus;

pub use super::status_view::{CadNavigation, CadViewCrop, CadViewOrientation, CadViewRange};

#[path = "status_glyph.rs"]
mod status_glyph;
pub use status_bom::{CadBomColumn, CadBomDerivedColumn, CadBomRow, CadDrawingBom};
use status_glyph::is_zero;
pub use status_glyph::CadConstraintGlyph;
pub use status_revisions::CadRevisionStatus;
pub use status_unsupported::unsupported_status;
#[path = "status_bom.rs"]
mod status_bom;
#[path = "status_revisions.rs"]
mod status_revisions;
#[path = "status_unsupported.rs"]
mod status_unsupported;

#[cfg(test)]
mod tests {
    use super::*;

    fn single(rows: Vec<cad_app::PropertyRow>) -> cad_app::SelectionProperties {
        cad_app::SelectionProperties {
            count: 1,
            rows,
            mixed_keys: Vec::new(),
            text: None,
            text_multiline: false,
            empty: false,
        }
    }

    #[test]
    fn an_empty_status_serializes_an_empty_bim_family_list() {
        let status = unsupported_status(None);
        assert!(status.bim_families.is_empty());
        let value = serde_json::to_value(&status).expect("the status serializes");
        assert_eq!(value["bimFamilies"], serde_json::json!([]));
    }

    #[test]
    fn an_empty_status_serializes_an_assembly_array() {
        let status = unsupported_status(None);
        assert!(status.assemblies.is_empty());
        let value = serde_json::to_value(&status).expect("the status serializes");
        assert_eq!(
            value["assemblies"],
            serde_json::json!([]),
            "the assemblies block is always an array, even without a document"
        );
        assert!(
            value.get("assemblies").is_some(),
            "the block is present and never omitted"
        );
    }

    #[test]
    fn a_dynamic_row_carries_its_source_label_and_a_static_row_omits_the_key() {
        let mut dynamic = cad_app::PropertyRow::new("bim.pset.0.0", "3.5 m");
        dynamic.label = Some("Pset_WallCommon.Width".to_string());
        let selection = CadSelection::from_properties(&single(vec![
            cad_app::PropertyRow::new("id", "1"),
            dynamic,
        ]));

        let value = serde_json::to_value(&selection).expect("the selection serializes");
        let rows = value["rows"].as_array().expect("rows are an array");
        assert!(
            rows[0].get("label").is_none(),
            "a static key omits `label`, keeping the previous wire shape"
        );
        assert_eq!(rows[1]["label"], "Pset_WallCommon.Width");
        assert_eq!(rows[1]["key"], "bim.pset.0.0");
    }
}
mod assemble_status;
mod cad_camera;
mod cad_clipboard;
mod cad_grip_session;
mod cad_grip_size;
mod cad_layer_states;
mod cad_status;
mod document_capabilities;
mod dyn_input;
pub(crate) use assemble_status::assemble_status;
pub use cad_camera::{
    CadCamera, CadGuideStyle, CadPopup, CadSelection, CadSelectionRow, CadSpecVisibility, CadTool,
    OpenedSource,
};
pub use cad_clipboard::CadClipboard;
pub use cad_grip_session::CadGripSession;
pub use cad_grip_size::CadGripSize;
pub use cad_layer_states::{CadLayerStateStatus, CadLayerStates};
pub use cad_status::{
    CadCurrentProperties, CadFindOptions, CadGripSuppression, CadNamedUcsStatus, CadPolarSettings,
    CadPolarTracking, CadRuntimeAliasStatus, CadSelectionCycleCandidate, CadSelectionCycling,
    CadStatus, CadSystemVariableStatus, CadUcs,
};
mod table_status;
mod ui_config;
pub use self::ui_config::{CadQuickPropertiesConfig, CadUiConfig};
pub(crate) use document_capabilities::{document_capabilities, DocumentCapabilities};
pub use dyn_input::{CadDynDelta, CadDynFieldKind, CadDynLock, CadDynamicInput};
pub use table_status::{
    CadTableCellFormatStatus, CadTableCellStatus, CadTableStyleBorderStatus,
    CadTableStyleBordersStatus, CadTableStyleColorStatus, CadTableStyleRowStatus,
    CadTableStyleStatus,
};

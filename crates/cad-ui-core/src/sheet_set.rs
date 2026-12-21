//! The Sheet Set (DST) inspector's wire row: `cad_sheet_set` /
//! `kind: "sheetSet"`.
//!
//! The inspector reads **one user-named `.dst` file** through the host's
//! user-named-file bridge and reports what the file says: the stored sheet-set
//! metadata (name, description, file revision, project fields, custom
//! properties with their flags), the subset/sheet tree in file order, the
//! stored layout references and the stored sheet views. acadrust parses the
//! bytes through `cad_app::sheet_set`.
//!
//! This is an **inspection only**: the response carries `readOnly: true`,
//! nothing is written to the drawing, no revision/undo entry is touched, the
//! `.dst` file is never written, no referenced drawing/template is opened and
//! nothing is published. A carrier with no filesystem answers
//! [`SHEET_SET_UNSUPPORTED`] instead of an empty sheet set that would read as
//! "the file has no sheets".

use serde::{Deserialize, Serialize};

/// The wire spelling of the sheet-set read request kind.
pub const SHEET_SET_KIND: &str = "sheetSet";

/// Stable refusal for a carrier with no sheet-set lane.
pub const SHEET_SET_UNSUPPORTED: &str = "unsupported-runtime: sheetSet";

/// Stable refusal the frontend reports when an answer is not `readOnly: true`
/// or is not shaped like this response.
pub const SHEET_SET_INVALID_ANSWER: &str = "sheetset.invalid_answer";

/// Upper bound on the bytes the session hands to acadrust for one DST read.
///
/// A real sheet-set database is a small encrypted XML document; this bound is
/// far above any normal file and only stops a hostile/accidental huge read
/// from being decoded and parsed on the owner thread.
pub const SHEET_SET_MAX_BYTES: usize = 4 * 1024 * 1024;

/// One stored custom property of a sheet-set component, with its real flags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetCustomPropertyRow {
    pub name: String,
    pub value: String,
    pub flags: i32,
    /// `flags & 1`: the sheet-set-level bit.
    pub sheet_set_level: bool,
    /// `flags & 2`: the sheet-level default bit.
    pub sheet_level: bool,
}

/// One stored raw property row (`propname` + text), e.g. a publish option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetPropertyRow {
    pub name: String,
    pub value: String,
}

/// A stored file/layout/view reference exactly as the file carries it; no path
/// resolution or filesystem probing is performed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetReferenceRow {
    pub file_name: Option<String>,
    pub relative_file_name: Option<String>,
    pub name: Option<String>,
    pub handle: Option<String>,
}

/// A stored plain file reference (`FileName`/`Relative_FileName`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetFileReferenceRow {
    pub file_name: Option<String>,
    pub relative_file_name: Option<String>,
}

/// The sheet-set project fields stored on the set; absent fields are `null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetProjectRow {
    pub name: Option<String>,
    pub number: Option<String>,
    pub phase: Option<String>,
    pub milestone: Option<String>,
}

/// One sheet view stored under a sheet's `SheetViews` node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetSheetViewRow {
    pub number: Option<String>,
    pub title: Option<String>,
    pub number_and_title: Option<String>,
    pub category_id: Option<String>,
    pub named_view: Option<SheetSetReferenceRow>,
}

/// One `AcSmSubset` node and its children, in file order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetSubsetRow {
    pub id: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub prompt_for_dwt: Option<String>,
    pub def_dwt_layout: Option<SheetSetReferenceRow>,
    pub new_sheet_location: Option<SheetSetFileReferenceRow>,
    pub custom_properties: Vec<SheetSetCustomPropertyRow>,
    pub children: Vec<SheetSetNodeRow>,
}

/// One `AcSmSheet` node: stored metadata, layout reference, custom properties
/// and sheet views, in file order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetSheetRow {
    pub id: Option<String>,
    pub number: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub revision_number: Option<String>,
    pub revision_date: Option<String>,
    pub issue_purpose: Option<String>,
    pub category: Option<String>,
    pub number_and_title: Option<String>,
    pub layout: Option<SheetSetReferenceRow>,
    pub custom_properties: Vec<SheetSetCustomPropertyRow>,
    pub sheet_views: Vec<SheetSetSheetViewRow>,
}

/// One node of the sheet-set tree, tagged `kind: "subset"` or `kind: "sheet"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SheetSetNodeRow {
    Subset(SheetSetSubsetRow),
    Sheet(SheetSetSheetRow),
}

/// The read-only inspection of one `.dst` sheet set file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetResponse {
    /// Always `true`: this read never writes or edits anything.
    pub read_only: bool,
    /// The path exactly as requested.
    pub path: String,
    /// File name without directory.
    pub file_name: String,
    /// The stored sheet-set name; `null` when the file has none.
    pub name: Option<String>,
    /// The stored sheet-set description; `null` when the file has none.
    pub description: Option<String>,
    /// The stored root file revision; `null` when absent or unparsable.
    pub file_revision: Option<i32>,
    pub project: SheetSetProjectRow,
    pub custom_properties: Vec<SheetSetCustomPropertyRow>,
    pub publish_options: Vec<SheetSetPropertyRow>,
    pub view_categories: Vec<String>,
    pub nodes: Vec<SheetSetNodeRow>,
    pub warnings: Vec<String>,
}

impl SheetSetResponse {
    /// Project the acadrust inspection onto the wire shape.
    pub fn from_inspection(path: &str, inspection: cad_app::sheet_set::SheetSetInspection) -> Self {
        SheetSetResponse {
            read_only: true,
            path: path.to_string(),
            file_name: inspection.file_name,
            name: inspection.name,
            description: inspection.description,
            file_revision: inspection.file_revision,
            project: SheetSetProjectRow {
                name: inspection.project.name,
                number: inspection.project.number,
                phase: inspection.project.phase,
                milestone: inspection.project.milestone,
            },
            custom_properties: inspection
                .custom_properties
                .into_iter()
                .map(|row| SheetSetCustomPropertyRow {
                    name: row.name,
                    value: row.value,
                    flags: row.flags,
                    sheet_set_level: row.sheet_set_level,
                    sheet_level: row.sheet_level,
                })
                .collect(),
            publish_options: inspection
                .publish_options
                .into_iter()
                .map(|row| SheetSetPropertyRow {
                    name: row.name,
                    value: row.value,
                })
                .collect(),
            view_categories: inspection.view_categories,
            nodes: inspection.nodes.into_iter().map(node_row).collect(),
            warnings: inspection.warnings,
        }
    }
}

fn node_row(node: cad_app::sheet_set::SheetSetNodeInspection) -> SheetSetNodeRow {
    use cad_app::sheet_set::SheetSetNodeInspection;
    match node {
        SheetSetNodeInspection::Subset(subset) => SheetSetNodeRow::Subset(SheetSetSubsetRow {
            id: subset.id,
            name: subset.name,
            description: subset.description,
            prompt_for_dwt: subset.prompt_for_dwt,
            def_dwt_layout: subset.def_dwt_layout.map(reference_row),
            new_sheet_location: subset.new_sheet_location.map(|reference| {
                SheetSetFileReferenceRow {
                    file_name: reference.file_name,
                    relative_file_name: reference.relative_file_name,
                }
            }),
            custom_properties: subset
                .custom_properties
                .into_iter()
                .map(property_row)
                .collect(),
            children: subset.children.into_iter().map(node_row).collect(),
        }),
        SheetSetNodeInspection::Sheet(sheet) => SheetSetNodeRow::Sheet(SheetSetSheetRow {
            id: sheet.id,
            number: sheet.number,
            title: sheet.title,
            description: sheet.description,
            revision_number: sheet.revision_number,
            revision_date: sheet.revision_date,
            issue_purpose: sheet.issue_purpose,
            category: sheet.category,
            number_and_title: sheet.number_and_title,
            layout: sheet.layout.map(reference_row),
            custom_properties: sheet
                .custom_properties
                .into_iter()
                .map(property_row)
                .collect(),
            sheet_views: sheet
                .sheet_views
                .into_iter()
                .map(|view| SheetSetSheetViewRow {
                    number: view.number,
                    title: view.title,
                    number_and_title: view.number_and_title,
                    category_id: view.category_id,
                    named_view: view.named_view.map(reference_row),
                })
                .collect(),
        }),
    }
}

fn reference_row(
    reference: cad_app::sheet_set::SheetSetReferenceInspection,
) -> SheetSetReferenceRow {
    SheetSetReferenceRow {
        file_name: reference.file_name,
        relative_file_name: reference.relative_file_name,
        name: reference.name,
        handle: reference.handle,
    }
}

fn property_row(
    property: cad_app::sheet_set::SheetSetCustomPropertyInspection,
) -> SheetSetCustomPropertyRow {
    SheetSetCustomPropertyRow {
        name: property.name,
        value: property.value,
        flags: property.flags,
        sheet_set_level: property.sheet_set_level,
        sheet_level: property.sheet_level,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inspection() -> cad_app::sheet_set::SheetSetInspection {
        use cad_app::sheet_set::{
            SheetSetCustomPropertyInspection, SheetSetInspection, SheetSetNodeInspection,
            SheetSetProjectInspection, SheetSetReferenceInspection, SheetSetSheetInspection,
        };
        SheetSetInspection {
            file_name: "fixture.dst".into(),
            name: Some("Fixture Set".into()),
            description: Some("Set description".into()),
            file_revision: Some(3),
            project: SheetSetProjectInspection {
                name: Some("Tower".into()),
                number: None,
                phase: None,
                milestone: None,
            },
            custom_properties: vec![SheetSetCustomPropertyInspection {
                name: "Discipline".into(),
                value: "Arch".into(),
                flags: 3,
                sheet_set_level: true,
                sheet_level: true,
            }],
            publish_options: vec![cad_app::sheet_set::SheetSetPropertyInspection {
                name: "DwfType".into(),
                value: "-1".into(),
            }],
            view_categories: vec!["Plan".into()],
            nodes: vec![SheetSetNodeInspection::Sheet(SheetSetSheetInspection {
                id: Some("gS1".into()),
                number: Some("A-101".into()),
                title: Some("Ground Floor Plan".into()),
                description: None,
                revision_number: None,
                revision_date: None,
                issue_purpose: None,
                category: None,
                number_and_title: Some("A-101 - Ground Floor Plan".into()),
                layout: Some(SheetSetReferenceInspection {
                    file_name: Some("C:\\work\\plan.dwg".into()),
                    relative_file_name: Some(".\\plan.dwg".into()),
                    name: Some("Layout1".into()),
                    handle: Some("6F".into()),
                }),
                custom_properties: Vec::new(),
                sheet_views: Vec::new(),
            })],
            warnings: Vec::new(),
        }
    }

    #[test]
    fn the_response_projects_the_inspection_as_read_only() {
        let response = SheetSetResponse::from_inspection("/tmp/fixture.dst", inspection());
        assert!(response.read_only);
        assert_eq!(response.path, "/tmp/fixture.dst");
        assert_eq!(response.file_name, "fixture.dst");
        assert_eq!(response.name.as_deref(), Some("Fixture Set"));
        assert_eq!(response.file_revision, Some(3));
        assert_eq!(response.nodes.len(), 1);

        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["path"], "/tmp/fixture.dst");
        assert_eq!(value["fileName"], "fixture.dst");
        assert_eq!(value["name"], "Fixture Set");
        assert_eq!(value["description"], "Set description");
        assert_eq!(value["fileRevision"], 3);
        assert_eq!(value["project"]["name"], "Tower");
        assert_eq!(value["project"]["number"], serde_json::Value::Null);
        assert_eq!(value["customProperties"][0]["name"], "Discipline");
        assert_eq!(value["customProperties"][0]["flags"], 3);
        assert_eq!(value["customProperties"][0]["sheetSetLevel"], true);
        assert_eq!(value["customProperties"][0]["sheetLevel"], true);
        assert_eq!(value["publishOptions"][0]["name"], "DwfType");
        assert_eq!(value["viewCategories"], serde_json::json!(["Plan"]));
        assert_eq!(value["nodes"][0]["kind"], "sheet");
        assert_eq!(value["nodes"][0]["number"], "A-101");
        assert_eq!(
            value["nodes"][0]["numberAndTitle"],
            "A-101 - Ground Floor Plan"
        );
        assert_eq!(
            value["nodes"][0]["layout"]["fileName"],
            "C:\\work\\plan.dwg"
        );
        assert_eq!(
            value["nodes"][0]["layout"]["relativeFileName"],
            ".\\plan.dwg"
        );
        assert_eq!(value["nodes"][0]["layout"]["name"], "Layout1");
        assert_eq!(value["nodes"][0]["layout"]["handle"], "6F");
        assert_eq!(value["nodes"][0]["description"], serde_json::Value::Null);
        assert_eq!(
            value.get("applied"),
            None,
            "no apply verb exists for a sheet set"
        );
        assert_eq!(value["warnings"], serde_json::json!([]));
    }
}

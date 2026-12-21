//! Read-only inspection of Sheet Set (DST) files.
//!
//! acadrust's `sheet_set` module owns the real file codec: the byte cipher, the
//! XML tree and the `AcSmDatabase` component model. This module only
//! **projects** that parsed model into a serializable inspection report. It
//! never edits a sheet set, never writes bytes, never resolves or opens the
//! drawings a sheet references and never publishes anything: the caller reads
//! the file through the host's user-named-file bridge and the answer is a pure
//! description of what the file says (`readOnly: true` is attached by the
//! shared wire response).
//!
//! Reference paths are reported **exactly as stored** (`FileName`,
//! `Relative_FileName`, layout/view name and handle). This module never calls
//! acadrust's `resolve_file`, which would stat the host filesystem and rewrite
//! a stored Windows path on another platform.
//!
//! Only fields acadrust 0.6.9 actually models are reported: a stored field that
//! is absent stays `None`/`null`, never an invented default. The only acadrust
//! types touched here are its public `sheet_set::Element` /
//! `SheetSetDatabase` API; no third-party type escapes this module.

use acadrust::sheet_set::{
    custom_properties, number_and_title, ComponentKind, Element, SheetSetDatabase,
    CUSTOM_SHEET_PROP, CUSTOM_SHEET_SET_PROP,
};
use serde::{Deserialize, Serialize};

/// Stable refusal: the file name is not a `.dst` sheet set.
pub const SHEET_SET_UNSUPPORTED_FORMAT: &str = "sheetset.unsupported_format";
/// Stable refusal prefix: the bytes are not a readable sheet set database.
pub const SHEET_SET_INVALID_FORMAT: &str = "sheetset.invalid_format";

const MAX_TREE_DEPTH: usize = 32;
const MAX_TREE_NODES: usize = 4096;
const MAX_CUSTOM_PROPERTIES: usize = 512;
const MAX_PUBLISH_OPTIONS: usize = 256;
const MAX_VIEW_CATEGORIES: usize = 256;
const MAX_SHEET_VIEWS: usize = 256;
const MAX_ERROR_CHARS: usize = 200;

/// One stored custom property of a sheet-set component, with its real flags.
///
/// `flags & CUSTOM_SHEET_SET_PROP` is the sheet-set-level bit and
/// `flags & CUSTOM_SHEET_PROP` the sheet-level default bit; the raw integer is
/// kept beside the two decoded booleans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetCustomPropertyInspection {
    pub name: String,
    pub value: String,
    pub flags: i32,
    pub sheet_set_level: bool,
    pub sheet_level: bool,
}

/// One stored property row (`propname` + text) of a component such as the
/// publish-options node, exactly as the file carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetPropertyInspection {
    pub name: String,
    pub value: String,
}

/// A stored file/layout/view reference: raw `FileName`/`Relative_FileName` plus
/// the reference's own name and CAD handle. Nothing is resolved against disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetReferenceInspection {
    pub file_name: Option<String>,
    pub relative_file_name: Option<String>,
    pub name: Option<String>,
    pub handle: Option<String>,
}

/// A stored plain file reference (`FileName`/`Relative_FileName` only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetFileReferenceInspection {
    pub file_name: Option<String>,
    pub relative_file_name: Option<String>,
}

/// The sheet-set project fields stored on the `AcSmSheetSet` component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetProjectInspection {
    pub name: Option<String>,
    pub number: Option<String>,
    pub phase: Option<String>,
    pub milestone: Option<String>,
}

/// One sheet view stored under a sheet's `SheetViews` node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetSheetViewInspection {
    pub number: Option<String>,
    pub title: Option<String>,
    pub number_and_title: Option<String>,
    /// The referenced view-category id (`ReferencedObject`), when stored.
    pub category_id: Option<String>,
    /// The stored named-view reference (`FileName`/`Name`/`AcDbHandle`).
    pub named_view: Option<SheetSetReferenceInspection>,
}

/// One `AcSmSubset` node and its children, in file order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetSubsetInspection {
    pub id: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    /// Raw stored `PromptForDwt` property value (e.g. `-1`/`0`), when present.
    pub prompt_for_dwt: Option<String>,
    /// Stored `DefDwtLayout` reference (template layout), when present.
    pub def_dwt_layout: Option<SheetSetReferenceInspection>,
    /// Stored `NewSheetLocation` file reference, when present.
    pub new_sheet_location: Option<SheetSetFileReferenceInspection>,
    pub custom_properties: Vec<SheetSetCustomPropertyInspection>,
    pub children: Vec<SheetSetNodeInspection>,
}

/// One `AcSmSheet` node: its stored metadata, layout reference, custom
/// properties and sheet views, in file order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetSheetInspection {
    pub id: Option<String>,
    pub number: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub revision_number: Option<String>,
    pub revision_date: Option<String>,
    pub issue_purpose: Option<String>,
    pub category: Option<String>,
    /// `"<number> - <title>"` (acadrust `number_and_title`) when a number or a
    /// title is stored; `None` when the sheet stores neither.
    pub number_and_title: Option<String>,
    pub layout: Option<SheetSetReferenceInspection>,
    pub custom_properties: Vec<SheetSetCustomPropertyInspection>,
    pub sheet_views: Vec<SheetSetSheetViewInspection>,
}

/// One node of the sheet-set tree: a subset (with its children) or a sheet.
///
/// Serializes as `{"kind": "subset", ...}` or `{"kind": "sheet", ...}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SheetSetNodeInspection {
    Subset(SheetSetSubsetInspection),
    Sheet(SheetSetSheetInspection),
}

/// The inspected metadata and tree of one DST file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSetInspection {
    /// File name without directory, e.g. `project.dst`.
    pub file_name: String,
    /// The stored sheet-set `Name` property; `None` when the file has none.
    pub name: Option<String>,
    /// The stored sheet-set `Desc` property; `None` when the file has none.
    pub description: Option<String>,
    /// The stored root `FileRevision`; `None` when absent or not an integer.
    pub file_revision: Option<i32>,
    pub project: SheetSetProjectInspection,
    /// The sheet-set component's own custom properties (including the
    /// sheet-level defaults carried on the set).
    pub custom_properties: Vec<SheetSetCustomPropertyInspection>,
    /// Stored `AcSmProp` rows of the `PublishOptions` node, in file order. No
    /// default is filled in when the node or a row is absent.
    pub publish_options: Vec<SheetSetPropertyInspection>,
    /// Stored view-category names, in file order.
    pub view_categories: Vec<String>,
    /// The top-level subset/sheet tree under the sheet set, in file order.
    pub nodes: Vec<SheetSetNodeInspection>,
    /// Bounds and parsing notes (truncated tree/properties, unparsed revision);
    /// empty when the file read fully.
    pub warnings: Vec<String>,
}

/// Inspect one `.dst` sheet set file's bytes read-only.
///
/// `file_name` may be a full path (the directory is dropped); its extension
/// must be `.dst` (case-insensitive; `.ds$` backup files are not open targets).
/// The bytes are decoded and parsed with acadrust's
/// `SheetSetDatabase::from_bytes`, so every field and tree node comes from the
/// library and never from a heuristic. The returned report never touches the
/// filesystem and never resolves a referenced drawing.
pub fn inspect_sheet_set(file_name: &str, bytes: &[u8]) -> Result<SheetSetInspection, String> {
    let trimmed = file_name.trim();
    let name = trimmed
        .rsplit(['/', '\\'])
        .next()
        .filter(|part| !part.is_empty());
    let Some(name) = name else {
        return Err(format!(
            "{SHEET_SET_UNSUPPORTED_FORMAT}: the sheet set path is empty"
        ));
    };
    if !name.to_ascii_lowercase().ends_with(".dst") {
        return Err(format!(
            "{SHEET_SET_UNSUPPORTED_FORMAT}: `{name}` is not a .dst sheet set file name"
        ));
    }
    if bytes.is_empty() {
        return Err(format!("{SHEET_SET_INVALID_FORMAT}: `{name}` is empty"));
    }
    let database = SheetSetDatabase::from_bytes(bytes).map_err(|error| {
        format!(
            "{SHEET_SET_INVALID_FORMAT}: `{name}`: {}",
            sanitize_error(&error.to_string())
        )
    })?;
    Ok(project(name, &database))
}

fn sanitize_error(message: &str) -> String {
    let cleaned: String = message
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.chars().count() <= MAX_ERROR_CHARS {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(MAX_ERROR_CHARS).collect();
    out.push_str("...");
    out
}

#[derive(Default)]
struct Limits {
    nodes: usize,
    nodes_truncated: bool,
    depth_truncated: bool,
    props_truncated: bool,
    publish_truncated: bool,
    categories_truncated: bool,
    views_truncated: bool,
}

fn element_id(element: &Element) -> Option<String> {
    let id = element.id();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

fn stored_reference(reference: &Element) -> SheetSetReferenceInspection {
    SheetSetReferenceInspection {
        file_name: reference.prop("FileName").map(str::to_string),
        relative_file_name: reference.prop("Relative_FileName").map(str::to_string),
        name: reference.prop("Name").map(str::to_string),
        handle: reference.prop("AcDbHandle").map(str::to_string),
    }
}

fn stored_file_reference(reference: &Element) -> SheetSetFileReferenceInspection {
    SheetSetFileReferenceInspection {
        file_name: reference.prop("FileName").map(str::to_string),
        relative_file_name: reference.prop("Relative_FileName").map(str::to_string),
    }
}

fn project_custom_properties(
    element: &Element,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> Vec<SheetSetCustomPropertyInspection> {
    let mut rows = Vec::new();
    for (name, value, flags) in custom_properties(element) {
        if rows.len() >= MAX_CUSTOM_PROPERTIES {
            if !limits.props_truncated {
                limits.props_truncated = true;
                warnings.push(format!(
                    "sheetset.custom_property_limit: only the first {MAX_CUSTOM_PROPERTIES} \
                     custom properties of a component were inspected"
                ));
            }
            break;
        }
        rows.push(SheetSetCustomPropertyInspection {
            name,
            value,
            flags,
            sheet_set_level: flags & CUSTOM_SHEET_SET_PROP != 0,
            sheet_level: flags & CUSTOM_SHEET_PROP != 0,
        });
    }
    rows
}

fn project_publish_options(
    sheet_set: &Element,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> Vec<SheetSetPropertyInspection> {
    let Some(publish) = sheet_set.named("PublishOptions") else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for child in &publish.children {
        if child.name != "AcSmProp" {
            continue;
        }
        let Some(name) = child.propname() else {
            continue;
        };
        if rows.len() >= MAX_PUBLISH_OPTIONS {
            if !limits.publish_truncated {
                limits.publish_truncated = true;
                warnings.push(format!(
                    "sheetset.publish_option_limit: only the first {MAX_PUBLISH_OPTIONS} \
                     publish-option rows were inspected"
                ));
            }
            break;
        }
        rows.push(SheetSetPropertyInspection {
            name: name.to_string(),
            value: child.text.clone(),
        });
    }
    rows
}

fn project_view_categories(
    database: &SheetSetDatabase,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> Vec<String> {
    let mut names = Vec::new();
    for category in database.view_categories() {
        if names.len() >= MAX_VIEW_CATEGORIES {
            if !limits.categories_truncated {
                limits.categories_truncated = true;
                warnings.push(format!(
                    "sheetset.view_category_limit: only the first {MAX_VIEW_CATEGORIES} \
                     view categories were inspected"
                ));
            }
            break;
        }
        if let Some(name) = category.prop("Name") {
            names.push(name.to_string());
        }
    }
    names
}

fn project_sheet_views(
    sheet: &Element,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> Vec<SheetSetSheetViewInspection> {
    let Some(container) = sheet.named("SheetViews") else {
        return Vec::new();
    };
    let mut views = Vec::new();
    for view in &container.children {
        if view.name != "AcSmSheetView" {
            continue;
        }
        if views.len() >= MAX_SHEET_VIEWS {
            if !limits.views_truncated {
                limits.views_truncated = true;
                warnings.push(format!(
                    "sheetset.sheet_view_limit: only the first {MAX_SHEET_VIEWS} sheet views \
                     of a sheet were inspected"
                ));
            }
            break;
        }
        let number = view.prop("Number").map(str::to_string);
        let title = view.prop("Title").map(str::to_string);
        let number_and_title = if number.is_some() || title.is_some() {
            Some(number_and_title(view))
        } else {
            None
        };
        views.push(SheetSetSheetViewInspection {
            number,
            title,
            number_and_title,
            category_id: SheetSetDatabase::view_category_of(view).map(str::to_string),
            named_view: view.named("NamedView").map(stored_reference),
        });
    }
    views
}

fn project_subset(
    element: &Element,
    depth: usize,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> SheetSetSubsetInspection {
    let custom_properties = project_custom_properties(element, limits, warnings);
    let children = project_nodes(element, depth, limits, warnings);
    SheetSetSubsetInspection {
        id: element_id(element),
        name: element.prop("Name").map(str::to_string),
        description: element.prop("Desc").map(str::to_string),
        prompt_for_dwt: element.prop("PromptForDwt").map(str::to_string),
        def_dwt_layout: element.named("DefDwtLayout").map(stored_reference),
        new_sheet_location: element.named("NewSheetLocation").map(stored_file_reference),
        custom_properties,
        children,
    }
}

fn project_sheet(
    element: &Element,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> SheetSetSheetInspection {
    let custom_properties = project_custom_properties(element, limits, warnings);
    let sheet_views = project_sheet_views(element, limits, warnings);
    let number = element.prop("Number").map(str::to_string);
    let title = element.prop("Title").map(str::to_string);
    let number_and_title = if number.is_some() || title.is_some() {
        Some(number_and_title(element))
    } else {
        None
    };
    SheetSetSheetInspection {
        id: element_id(element),
        number,
        title,
        description: element.prop("Desc").map(str::to_string),
        revision_number: element.prop("RevisionNumber").map(str::to_string),
        revision_date: element.prop("RevisionDate").map(str::to_string),
        issue_purpose: element.prop("IssuePurpose").map(str::to_string),
        category: element.prop("Category").map(str::to_string),
        number_and_title,
        layout: element.named("Layout").map(stored_reference),
        custom_properties,
        sheet_views,
    }
}

fn project_nodes(
    container: &Element,
    depth: usize,
    limits: &mut Limits,
    warnings: &mut Vec<String>,
) -> Vec<SheetSetNodeInspection> {
    let mut nodes = Vec::new();
    for child in &container.children {
        match ComponentKind::of(child) {
            Some(ComponentKind::Subset) => {
                if depth >= MAX_TREE_DEPTH {
                    if !limits.depth_truncated {
                        limits.depth_truncated = true;
                        warnings.push(format!(
                            "sheetset.tree_depth_limit: subsets nested deeper than \
                             {MAX_TREE_DEPTH} levels were not inspected"
                        ));
                    }
                    continue;
                }
                if limits.nodes >= MAX_TREE_NODES {
                    if !limits.nodes_truncated {
                        limits.nodes_truncated = true;
                        warnings.push(format!(
                            "sheetset.tree_node_limit: only the first {MAX_TREE_NODES} \
                             subset and sheet nodes were inspected"
                        ));
                    }
                    break;
                }
                limits.nodes += 1;
                nodes.push(SheetSetNodeInspection::Subset(project_subset(
                    child,
                    depth + 1,
                    limits,
                    warnings,
                )));
            }
            Some(ComponentKind::Sheet) => {
                if limits.nodes >= MAX_TREE_NODES {
                    if !limits.nodes_truncated {
                        limits.nodes_truncated = true;
                        warnings.push(format!(
                            "sheetset.tree_node_limit: only the first {MAX_TREE_NODES} \
                             subset and sheet nodes were inspected"
                        ));
                    }
                    break;
                }
                limits.nodes += 1;
                nodes.push(SheetSetNodeInspection::Sheet(project_sheet(
                    child, limits, warnings,
                )));
            }
            _ => {}
        }
    }
    nodes
}

fn project(file_name: &str, database: &SheetSetDatabase) -> SheetSetInspection {
    let mut warnings = Vec::new();
    let mut limits = Limits::default();
    let sheet_set = database.sheet_set();
    let file_revision = match database.root.prop("FileRevision") {
        Some(raw) => match raw.trim().parse::<i32>() {
            Ok(value) => Some(value),
            Err(_) => {
                warnings.push(format!(
                    "sheetset.file_revision_unparsed: the stored FileRevision `{}` is not an integer",
                    raw.chars().take(64).collect::<String>()
                ));
                None
            }
        },
        None => None,
    };
    let project = SheetSetProjectInspection {
        name: sheet_set.prop("ProjectName").map(str::to_string),
        number: sheet_set.prop("ProjectNumber").map(str::to_string),
        phase: sheet_set.prop("ProjectPhase").map(str::to_string),
        milestone: sheet_set.prop("ProjectMilestone").map(str::to_string),
    };
    let custom_properties = project_custom_properties(sheet_set, &mut limits, &mut warnings);
    let publish_options = project_publish_options(sheet_set, &mut limits, &mut warnings);
    let view_categories = project_view_categories(database, &mut limits, &mut warnings);
    let nodes = project_nodes(sheet_set, 0, &mut limits, &mut warnings);
    SheetSetInspection {
        file_name: file_name.to_string(),
        name: sheet_set.prop("Name").map(str::to_string),
        description: sheet_set.prop("Desc").map(str::to_string),
        file_revision,
        project,
        custom_properties,
        publish_options,
        view_categories,
        nodes,
        warnings,
    }
}

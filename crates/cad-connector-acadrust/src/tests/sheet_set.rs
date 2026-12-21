//! Read-only Sheet Set (DST) inspection over acadrust's real `sheet_set` codec.
//!
//! Fixtures are built with acadrust's own `SheetSetDatabase::to_bytes`, so the
//! bytes are real encrypted-XML DST files produced by the library that parses
//! them. No real-world DST sample is required for these contract tests.

use super::*;
use crate::sheet_set::{
    inspect_sheet_set, SheetSetNodeInspection, SHEET_SET_INVALID_FORMAT,
    SHEET_SET_UNSUPPORTED_FORMAT,
};
use acadrust::sheet_set::{
    encode, set_custom_property, LayoutReference, SheetSetDatabase, CUSTOM_SHEET_PROP,
    CUSTOM_SHEET_SET_PROP,
};

fn fixture() -> SheetSetDatabase {
    let mut db = SheetSetDatabase::new("Fixture Set", "Fixture & set");
    db.path = Some("/tmp/project/project.dst".into());
    db.root.set_prop_vt("FileRevision", 3, "5");
    {
        let set = db.sheet_set_mut();
        set.set_prop("ProjectName", "Tower");
        set.set_prop("ProjectNumber", "P-100");
        set.set_prop("ProjectPhase", "Design");
        set.set_prop("ProjectMilestone", "M1");
        set.set_prop_vt("PromptForDwt", 2, "-1");
    }
    let set = db.sheet_set().id().to_string();
    db.set_layout_reference(
        &set,
        "DefDwtLayout",
        &LayoutReference {
            file_name: "/tmp/project/template.dwt".into(),
            name: "Template Layout".into(),
            handle: "AA".into(),
        },
    );
    db.set_file_reference(&set, "NewSheetLocation", "/tmp/project/sheets");
    set_custom_property(db.sheet_set_mut(), "Drawn By", "RS", CUSTOM_SHEET_PROP);
    set_custom_property(
        db.sheet_set_mut(),
        "Discipline",
        "Arch",
        CUSTOM_SHEET_SET_PROP | CUSTOM_SHEET_PROP,
    );
    let category = db
        .set_view_category(None, "Plan", &[])
        .expect("view category");
    let subset = db
        .add_subset(&set, "Architectural", "Arch subset")
        .expect("subset");
    db.add_subset(&subset, "Details", "")
        .expect("nested subset");
    let sheet = db
        .add_sheet(&subset, "A-101", "Ground Floor Plan", "Plan desc")
        .expect("sheet");
    db.set_layout_reference(
        &sheet,
        "Layout",
        &LayoutReference {
            file_name: "/tmp/project/plan.dwg".into(),
            name: "Layout1".into(),
            handle: "6F".into(),
        },
    );
    {
        let element = db.find_mut(&sheet).expect("sheet element");
        element.set_prop("RevisionNumber", "2");
        element.set_prop("RevisionDate", "2026-12-01");
        element.set_prop("IssuePurpose", "For Review");
        element.set_prop("Category", "Plan");
    }
    set_custom_property(
        db.find_mut(&sheet).expect("sheet element"),
        "Checked By",
        "QA",
        0,
    );
    db.add_sheet_view(
        &sheet,
        Some(category.as_str()),
        &LayoutReference {
            file_name: "/tmp/project/plan.dwg".into(),
            name: "NamedView1".into(),
            handle: "BEEF".into(),
        },
        "View title",
    )
    .expect("sheet view");
    db
}

fn subset(node: &SheetSetNodeInspection) -> &crate::sheet_set::SheetSetSubsetInspection {
    match node {
        SheetSetNodeInspection::Subset(row) => row,
        other => panic!("expected a subset, got {other:?}"),
    }
}

fn sheet(node: &SheetSetNodeInspection) -> &crate::sheet_set::SheetSetSheetInspection {
    match node {
        SheetSetNodeInspection::Sheet(row) => row,
        other => panic!("expected a sheet, got {other:?}"),
    }
}

#[test]
fn a_real_dst_reports_metadata_project_custom_properties_and_tree() {
    let bytes = fixture().to_bytes();
    let inspected = inspect_sheet_set("/tmp/project/project.dst", &bytes).expect("inspect");
    assert_eq!(inspected.file_name, "project.dst");
    assert_eq!(inspected.name.as_deref(), Some("Fixture Set"));
    assert_eq!(inspected.description.as_deref(), Some("Fixture & set"));
    assert_eq!(inspected.file_revision, Some(5));
    assert_eq!(inspected.project.name.as_deref(), Some("Tower"));
    assert_eq!(inspected.project.number.as_deref(), Some("P-100"));
    assert_eq!(inspected.project.phase.as_deref(), Some("Design"));
    assert_eq!(inspected.project.milestone.as_deref(), Some("M1"));
    assert!(inspected.warnings.is_empty(), "{:?}", inspected.warnings);

    assert_eq!(inspected.custom_properties.len(), 2);
    let drawn = &inspected.custom_properties[0];
    assert_eq!(drawn.name, "Drawn By");
    assert_eq!(drawn.value, "RS");
    assert_eq!(drawn.flags, CUSTOM_SHEET_PROP);
    assert!(
        !drawn.sheet_set_level,
        "bit 1 is not set on a sheet-level default"
    );
    assert!(drawn.sheet_level, "bit 2 is the sheet-level default");
    let discipline = &inspected.custom_properties[1];
    assert_eq!(discipline.name, "Discipline");
    assert_eq!(discipline.flags, CUSTOM_SHEET_SET_PROP | CUSTOM_SHEET_PROP);
    assert!(discipline.sheet_set_level);
    assert!(discipline.sheet_level);

    // The library's own `new` stored exactly these two publish-option rows;
    // `DefaultOutputdir` is not stored and must not be fabricated here.
    let names: Vec<&str> = inspected
        .publish_options
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(names, ["DwfType", "PromptForName"]);
    assert_eq!(inspected.publish_options[0].value, "-1");
    assert_eq!(inspected.view_categories.len(), 1);
    assert_eq!(inspected.view_categories[0], "Plan");

    assert_eq!(inspected.nodes.len(), 1);
    let architectural = subset(&inspected.nodes[0]);
    assert_eq!(architectural.name.as_deref(), Some("Architectural"));
    assert_eq!(architectural.description.as_deref(), Some("Arch subset"));
    assert_eq!(architectural.prompt_for_dwt.as_deref(), Some("-1"));
    assert!(architectural.id.is_some());
    assert!(architectural.custom_properties.is_empty());
    let template = architectural
        .def_dwt_layout
        .as_ref()
        .expect("inherited DefDwtLayout");
    assert_eq!(
        template.file_name.as_deref(),
        Some("/tmp/project/template.dwt")
    );
    assert_eq!(
        template.relative_file_name.as_deref(),
        Some(".\\template.dwt")
    );
    assert_eq!(template.name.as_deref(), Some("Template Layout"));
    assert_eq!(template.handle.as_deref(), Some("AA"));
    let location = architectural
        .new_sheet_location
        .as_ref()
        .expect("inherited NewSheetLocation");
    assert_eq!(location.file_name.as_deref(), Some("/tmp/project/sheets"));
    assert_eq!(location.relative_file_name.as_deref(), Some(".\\sheets"));

    assert_eq!(architectural.children.len(), 2);
    let details = subset(&architectural.children[0]);
    assert_eq!(details.name.as_deref(), Some("Details"));
    assert_eq!(details.description.as_deref(), Some(""));
    assert!(details.children.is_empty());
    let plan = sheet(&architectural.children[1]);
    assert_eq!(plan.number.as_deref(), Some("A-101"));
    assert_eq!(plan.title.as_deref(), Some("Ground Floor Plan"));
    assert_eq!(plan.description.as_deref(), Some("Plan desc"));
    assert_eq!(plan.revision_number.as_deref(), Some("2"));
    assert_eq!(plan.revision_date.as_deref(), Some("2026-12-01"));
    assert_eq!(plan.issue_purpose.as_deref(), Some("For Review"));
    assert_eq!(plan.category.as_deref(), Some("Plan"));
    assert_eq!(
        plan.number_and_title.as_deref(),
        Some("A-101 - Ground Floor Plan")
    );
    let layout = plan.layout.as_ref().expect("stored Layout reference");
    assert_eq!(layout.file_name.as_deref(), Some("/tmp/project/plan.dwg"));
    // Stored relative path exactly as the library wrote it; nothing was
    // resolved and no referenced file was stat'ed.
    assert_eq!(layout.relative_file_name.as_deref(), Some(".\\plan.dwg"));
    assert_eq!(layout.name.as_deref(), Some("Layout1"));
    assert_eq!(layout.handle.as_deref(), Some("6F"));

    let sheet_props: Vec<(&str, i32, bool, bool)> = plan
        .custom_properties
        .iter()
        .map(|row| {
            (
                row.name.as_str(),
                row.flags,
                row.sheet_set_level,
                row.sheet_level,
            )
        })
        .collect();
    assert_eq!(
        sheet_props,
        [
            ("Drawn By", CUSTOM_SHEET_PROP, false, true),
            (
                "Discipline",
                CUSTOM_SHEET_SET_PROP | CUSTOM_SHEET_PROP,
                true,
                true
            ),
            ("Checked By", 0, false, false),
        ]
    );

    assert_eq!(plan.sheet_views.len(), 1);
    let view = &plan.sheet_views[0];
    assert_eq!(view.number, None);
    assert_eq!(view.title.as_deref(), Some("View title"));
    assert_eq!(view.number_and_title.as_deref(), Some("View title"));
    assert!(view.category_id.is_some());
    let named = view.named_view.as_ref().expect("stored NamedView");
    assert_eq!(named.file_name.as_deref(), Some("/tmp/project/plan.dwg"));
    assert_eq!(named.relative_file_name.as_deref(), Some(".\\plan.dwg"));
    assert_eq!(named.name.as_deref(), Some("NamedView1"));
    assert_eq!(named.handle.as_deref(), Some("BEEF"));
}

#[test]
fn absent_fields_stay_none_and_an_empty_set_has_no_fabricated_nodes() {
    let mut db = SheetSetDatabase::new("Temp", "Temp");
    db.sheet_set_mut().remove_named("Name");
    db.sheet_set_mut().remove_named("Desc");
    db.sheet_set_mut().remove_named("PublishOptions");
    db.root.remove_named("FileRevision");
    let inspected = inspect_sheet_set("empty.dst", &db.to_bytes()).expect("inspect");
    assert_eq!(inspected.file_name, "empty.dst");
    assert_eq!(inspected.name, None);
    assert_eq!(inspected.description, None);
    assert_eq!(inspected.file_revision, None);
    assert_eq!(inspected.project.name, None);
    assert_eq!(inspected.project.number, None);
    assert_eq!(inspected.project.phase, None);
    assert_eq!(inspected.project.milestone, None);
    assert!(inspected.custom_properties.is_empty());
    assert!(inspected.publish_options.is_empty());
    assert!(inspected.view_categories.is_empty());
    assert!(inspected.nodes.is_empty());
    assert!(inspected.warnings.is_empty());

    // A stored empty string is present-empty, not absent.
    let new_set = SheetSetDatabase::new("", "");
    let inspected = inspect_sheet_set("new.dst", &new_set.to_bytes()).expect("inspect");
    assert_eq!(inspected.name.as_deref(), Some(""));
    assert_eq!(inspected.description.as_deref(), Some(""));
    assert_eq!(inspected.file_revision, Some(0));
    assert!(inspected.nodes.is_empty());
}

#[test]
fn a_path_that_is_not_a_dst_file_is_refused_by_name() {
    let bytes = fixture().to_bytes();
    let error = inspect_sheet_set("/tmp/notes.txt", &bytes).expect_err("wrong extension");
    assert!(error.starts_with(SHEET_SET_UNSUPPORTED_FORMAT), "{error}");
    let error = inspect_sheet_set("   ", &bytes).expect_err("empty path");
    assert!(error.starts_with(SHEET_SET_UNSUPPORTED_FORMAT), "{error}");
    let error = inspect_sheet_set("/tmp/project.ds$", &bytes).expect_err("backup file");
    assert!(error.starts_with(SHEET_SET_UNSUPPORTED_FORMAT), "{error}");
    assert!(error.contains(".dst"), "{error}");
}

#[test]
fn corrupt_plain_truncated_and_misrooted_bytes_are_refused_as_invalid_format() {
    let error = inspect_sheet_set("empty.dst", b"").expect_err("empty file");
    assert!(error.starts_with(SHEET_SET_INVALID_FORMAT), "{error}");
    assert!(error.contains("empty"), "{error}");

    let error = inspect_sheet_set("broken.dst", b"this is not a sheet set")
        .expect_err("plain text is not a DST");
    assert!(error.starts_with(SHEET_SET_INVALID_FORMAT), "{error}");

    // Unencrypted XML is not a DST: acadrust's from_bytes always decodes the
    // byte cipher first, so raw XML is refused instead of silently accepted.
    let raw_xml = b"<?xml version=\"1.0\"?><AcSmDatabase clsid=\"g\" ID=\"g\"/>";
    let error = inspect_sheet_set("plain.dst", raw_xml).expect_err("unencoded XML");
    assert!(error.starts_with(SHEET_SET_INVALID_FORMAT), "{error}");

    let mut cut = fixture().to_bytes();
    let half = cut.len() / 2;
    cut.truncate(half);
    let error = inspect_sheet_set("cut.dst", &cut).expect_err("truncated DST");
    assert!(error.starts_with(SHEET_SET_INVALID_FORMAT), "{error}");

    // The cipher decodes to non-UTF-8 bytes: a corrupt/foreign container, never
    // a guessed or empty sheet set.
    let non_utf8 = encode(&[0xFF, 0xFE, 0xFD]);
    let error = inspect_sheet_set("nonutf8.dst", &non_utf8).expect_err("not UTF-8 after decode");
    assert!(error.starts_with(SHEET_SET_INVALID_FORMAT), "{error}");

    let other_root = encode(b"<?xml version=\"1.0\"?><Other/>");
    let error = inspect_sheet_set("other.dst", &other_root).expect_err("wrong XML root");
    assert!(error.starts_with(SHEET_SET_INVALID_FORMAT), "{error}");
    assert!(error.contains("not a sheet set database"), "{error}");
}

#[test]
fn deep_nesting_many_properties_and_bad_revision_are_bounded_with_warnings() {
    let mut deep = SheetSetDatabase::new("Deep", "");
    let mut parent = deep.sheet_set().id().to_string();
    for level in 0..40 {
        parent = deep
            .add_subset(&parent, &format!("L{level}"), "")
            .expect("nested subset");
    }
    let inspected = inspect_sheet_set("deep.dst", &deep.to_bytes()).expect("inspect");
    assert_eq!(inspected.nodes.len(), 1);
    assert!(
        inspected
            .warnings
            .iter()
            .any(|note| note.contains("sheetset.tree_depth_limit")),
        "{:?}",
        inspected.warnings
    );

    let mut many = SheetSetDatabase::new("Many", "");
    for index in 0..600 {
        set_custom_property(many.sheet_set_mut(), &format!("P{index}"), "v", 0);
    }
    many.root.set_prop_vt("FileRevision", 3, "not-a-number");
    let inspected = inspect_sheet_set("many.dst", &many.to_bytes()).expect("inspect");
    assert_eq!(inspected.custom_properties.len(), 512);
    assert_eq!(inspected.file_revision, None);
    assert!(
        inspected
            .warnings
            .iter()
            .any(|note| note.contains("sheetset.custom_property_limit")),
        "{:?}",
        inspected.warnings
    );
    assert!(
        inspected
            .warnings
            .iter()
            .any(|note| note.contains("sheetset.file_revision_unparsed")),
        "{:?}",
        inspected.warnings
    );
}

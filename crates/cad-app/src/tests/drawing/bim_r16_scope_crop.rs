//! Round-16 BIM scope-box view crop: `SCOPECROP <name...>`.
//!
//! The command finds the `scope_box` BIM element named by the request (lowest
//! entity id when several share the name), reads its `Dimensions`
//! `MinX`/`MaxX`/`MinY`/`MaxY` plan bounds, ensures the active 2D viewport has
//! a plan range (installing the declared default when it has none) and writes
//! the box rectangle into `ViewRange.crop`. It is view state only: zero
//! document writes, zero revision bump, zero undo step, and other viewports
//! keep their own ranges.
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, adds `CommandId::ScopeCrop`, `ArchCommand::ScopeCrop(
//! ScopeCropInput { name })`, the crate-root re-export of `ScopeCropInput`, the
//! command table/dispatch entry and the `SCOPECROP` text argument parser. The
//! `SCOPEBOX` command/fixture is already present from round 14.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{drawing, entity_count, execute, p, undo_depth};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId, ViewCrop,
    ViewRange,
};

/// A document with only layer 0 and no entities (default active layer 0).
fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn scope_crop_payload(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ScopeCrop(ScopeCropInput {
        name: name.to_string(),
    }))
}

fn run_scope_crop(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::ScopeCrop, scope_crop_payload(name))
}

/// Create a scope box through the public `SCOPEBOX` command and return the
/// entity id carrying its BIM identity.
fn add_scope_box(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    name: &str,
) -> EntityId {
    let payload = CommandPayload::Architecture(ArchCommand::ScopeBox(ScopeBoxInput {
        x1,
        y1,
        x2,
        y2,
        name: Some(name.to_string()),
    }));
    let outcome = execute(app, session, CommandId::ScopeBox, payload).expect("SCOPEBOX");
    EntityId(outcome.objects[0].0)
}

fn plan_range(app: &Application) -> Option<ViewRange> {
    app.workspace
        .viewports
        .get(&ViewportId(1))
        .expect("viewport 1")
        .view_range
}

/// The persistent document state only: revision, entity ids in order, BIM
/// element count and undo depth. `SCOPECROP` means to change the view state
/// (the active viewport's `view_range` crop), so a successful command is
/// compared against this snapshot to prove it writes nothing to the document.
fn doc_snapshot(app: &Application) -> (Revision, Vec<EntityId>, usize, usize) {
    let drawing = drawing(app);
    (
        drawing.revision(),
        drawing.entities().map(|entity| entity.id).collect(),
        drawing.bim_elements().len(),
        undo_depth(app),
    )
}

/// The persistent document state plus the active viewport's plan range:
/// everything a refusal must leave untouched (neither document nor view state
/// may change when `SCOPECROP` refuses).
fn refusal_snapshot(
    app: &Application,
) -> (Revision, Vec<EntityId>, usize, usize, Option<ViewRange>) {
    let (revision, entities, bim_elements, undo) = doc_snapshot(app);
    (revision, entities, bim_elements, undo, plan_range(app))
}

fn box_crop(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> ViewCrop {
    ViewCrop {
        min_x,
        min_y,
        max_x,
        max_y,
    }
}

#[test]
fn scope_crop_crops_the_2d_plan_viewport_to_the_named_scope_box_without_writing() {
    let (mut app, mut session) = app();
    // A second viewport proves the command crops only the active viewport.
    app.workspace.viewports.insert(
        ViewportId(2),
        Viewport::new(ViewportId(2), DocumentId(1), [800.0, 600.0]),
    );
    let box_id = add_scope_box(&mut app, &mut session, 4.0, 3.0, -2.0, -1.0, "Box A");
    let before = doc_snapshot(&app);
    assert_eq!(plan_range(&app), None, "a fresh viewport has no plan range");

    let outcome = run_scope_crop(&mut app, &mut session, "Box A").expect("SCOPECROP");

    // The range is the declared default for level 0 in drawing units (1.2
    // units = the 1.2 m / metres-in-unit offset), plus the box crop.
    let mut expected = ViewRange::default_for_level(0.0, 1.2);
    expected.crop = Some(box_crop(-2.0, -1.0, 4.0, 3.0));
    assert_eq!(plan_range(&app), Some(expected));

    let other = app
        .workspace
        .viewports
        .get(&ViewportId(2))
        .expect("viewport 2");
    assert_eq!(
        other.view_range, None,
        "the scope box is not linked to other views"
    );

    // View state only: no document write, revision bump or undo step.
    assert_eq!(doc_snapshot(&app), before);
    assert_eq!(entity_count(&app), before.1.len());

    assert!(outcome.objects.is_empty(), "view_outcome has no objects");
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "scopecrop.applied");
    assert_eq!(diagnostic.object, None);
    let message = &diagnostic.message;
    assert!(message.contains("Box A"), "{message}");
    assert!(message.contains(&box_id.0.to_string()), "{message}");
    assert!(message.contains("min=(-2, -1)"), "{message}");
    assert!(message.contains("max=(4, 3)"), "{message}");
    assert!(message.contains("viewport 1"), "{message}");
    assert!(message.contains("not linked"), "{message}");
}

#[test]
fn scope_crop_keeps_existing_elevations_and_replaces_an_existing_crop() {
    let (mut app, mut session) = app();
    add_scope_box(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, "Box A");
    let existing = ViewRange {
        top: 9.0,
        cut: 6.0,
        bottom: 2.0,
        depth: 0.0,
        crop: Some(box_crop(100.0, 100.0, 200.0, 200.0)),
    };
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .expect("viewport 1")
        .view_range = Some(existing);
    let before = doc_snapshot(&app);

    run_scope_crop(&mut app, &mut session, "Box A").expect("SCOPECROP");

    let mut expected = existing;
    expected.crop = Some(box_crop(0.0, 0.0, 10.0, 5.0));
    assert_eq!(plan_range(&app), Some(expected));
    assert_eq!(doc_snapshot(&app), before);
}

#[test]
fn scope_crop_accepts_names_with_spaces_trims_and_64_characters() {
    let (mut app, mut session) = app();
    add_scope_box(&mut app, &mut session, -1.0, -2.0, 3.0, 4.0, "My Scope Box");
    let before = doc_snapshot(&app);

    run_scope_crop(&mut app, &mut session, "  My Scope Box  ").expect("name with spaces");
    let range = plan_range(&app).expect("range");
    assert_eq!(range.crop, Some(box_crop(-1.0, -2.0, 3.0, 4.0)));
    assert_eq!(doc_snapshot(&app), before);

    // Exactly 64 characters is accepted (the same bound SCOPEBOX enforces).
    let long = "S".repeat(64);
    add_scope_box(&mut app, &mut session, 5.0, 5.0, 7.0, 8.0, &long);
    let before = doc_snapshot(&app);
    run_scope_crop(&mut app, &mut session, &format!(" {long} ")).expect("64-char name");
    let range = plan_range(&app).expect("range");
    assert_eq!(range.crop, Some(box_crop(5.0, 5.0, 7.0, 8.0)));
    assert_eq!(doc_snapshot(&app), before);
}

#[test]
fn scope_crop_refuses_a_3d_viewport_and_leaves_the_view_unchanged() {
    let (mut app, mut session) = app();
    add_scope_box(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, "Box A");
    execute(
        &mut app,
        &mut session,
        CommandId::SetView,
        CommandPayload::SetView(ViewPlacement::Preset(ViewPreset::Overview)),
    )
    .expect("overview");
    assert_ne!(
        app.workspace
            .viewports
            .get(&ViewportId(1))
            .expect("viewport 1")
            .view_mode
            .kind(),
        ProjectionKind::TwoD,
        "SETVIEW Overview leaves the 2D plan"
    );
    let before = refusal_snapshot(&app);

    let error = run_scope_crop(&mut app, &mut session, "Box A").expect_err("3D refusal");
    let text = format!("{error:?}");
    assert!(text.contains("scopecrop.requires_2d"), "{text}");
    assert_eq!(refusal_snapshot(&app), before);
}

#[test]
fn scope_crop_refuses_an_unknown_viewport() {
    let (mut app, mut session) = app();
    add_scope_box(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, "Box A");
    let before = refusal_snapshot(&app);
    let command = Command {
        schema_version: 1,
        id: CommandId::ScopeCrop,
        document: DocumentId(1),
        viewport: ViewportId(99),
        payload: scope_crop_payload("Box A"),
    };
    let error = app
        .execute(&mut session, command)
        .expect_err("unknown viewport");
    assert!(format!("{error:?}").contains("unknown viewport"));
    assert_eq!(refusal_snapshot(&app), before);
}

#[test]
fn scope_crop_refuses_unknown_empty_overlong_and_control_names_without_change() {
    let (mut app, mut session) = app();
    add_scope_box(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, "Box A");
    let overlong = "x".repeat(65);
    let before = refusal_snapshot(&app);
    for (name, marker) in [
        ("Missing", "scopecrop.not_found"),
        ("Box B", "scopecrop.not_found"),
        ("", "scopecrop.name"),
        ("   ", "scopecrop.name"),
        (overlong.as_str(), "scopecrop.name"),
        ("Box\u{1}A", "scopecrop.name"),
        ("Box\nA", "scopecrop.name"),
        ("Box\u{7f}A", "scopecrop.name"),
    ] {
        let error = run_scope_crop(&mut app, &mut session, name).expect_err("refusal");
        let text = format!("{error:?}");
        assert!(
            text.contains(marker),
            "name {name:?}: expected `{marker}` in {text}"
        );
        assert_eq!(
            refusal_snapshot(&app),
            before,
            "name {name:?} changes neither document nor view"
        );
    }
}

fn line_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        draw_order: id as i64,
    }
}

fn real(value: f64) -> BimValue {
    BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    }
}

fn text(value: &str) -> BimValue {
    BimValue::Text(value.to_string())
}

fn prop(name: &str, value: BimValue) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value,
    }
}

fn set(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.to_string(),
        properties,
    }
}

/// A malformed `scope_box` BIM row with an optional `Dimensions` pset.
fn scope_box_element(name: &str, dimensions: Option<Vec<BimProperty>>) -> BimElement {
    let mut psets = Vec::new();
    if let Some(properties) = dimensions {
        psets.push(set("Dimensions", properties));
    }
    psets.push(set(
        "Identity Data",
        vec![
            prop("Category", text("scope_box")),
            prop("Name", text(name)),
        ],
    ));
    BimElement {
        category: Some("scope_box".into()),
        name: Some(name.into()),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets,
        evidence: BimEvidence::Declared,
    }
}

/// A document whose `scope_box` elements carry missing or malformed bounds:
/// no `Dimensions` pset, inverted X, zero-height Y, a missing `MaxY` and a
/// non-`Real` (text) `MinX`.
fn malformed_bounds_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let rows: Vec<(u128, &str, Option<Vec<BimProperty>>)> = vec![
        (10, "NoDimensions", None),
        (
            11,
            "Inverted",
            Some(vec![
                prop("MinX", real(5.0)),
                prop("MaxX", real(1.0)),
                prop("MinY", real(0.0)),
                prop("MaxY", real(2.0)),
            ]),
        ),
        (
            12,
            "Flat",
            Some(vec![
                prop("MinX", real(0.0)),
                prop("MaxX", real(2.0)),
                prop("MinY", real(1.0)),
                prop("MaxY", real(1.0)),
            ]),
        ),
        (
            13,
            "MissingMaxY",
            Some(vec![
                prop("MinX", real(0.0)),
                prop("MaxX", real(2.0)),
                prop("MinY", real(0.0)),
            ]),
        ),
        (
            14,
            "TextBounds",
            Some(vec![
                prop("MinX", text("0")),
                prop("MaxX", real(2.0)),
                prop("MinY", real(0.0)),
                prop("MaxY", real(2.0)),
            ]),
        ),
    ];
    for (id, name, dimensions) in rows {
        builder.insert_entity(line_entity(id)).unwrap();
        builder
            .set_entity_bim(EntityId(id), scope_box_element(name, dimensions))
            .unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

#[test]
fn scope_crop_refuses_missing_or_malformed_bounds_without_any_change() {
    let (mut app, mut session) = malformed_bounds_app();
    let before = refusal_snapshot(&app);
    assert_eq!(before.4, None, "fixture starts without a plan range");
    for name in [
        "NoDimensions",
        "Inverted",
        "Flat",
        "MissingMaxY",
        "TextBounds",
    ] {
        let error = run_scope_crop(&mut app, &mut session, name).expect_err("bad bounds");
        let text = format!("{error:?}");
        assert!(
            text.contains("scopecrop.scope_bounds"),
            "name {name:?}: expected scopecrop.scope_bounds in {text}"
        );
        assert_eq!(
            refusal_snapshot(&app),
            before,
            "name {name:?} changes neither document nor view"
        );
    }
}

#[test]
fn scope_crop_uses_the_lowest_entity_id_when_two_scope_boxes_share_a_name() {
    let (mut app, mut session) = app();
    let first = add_scope_box(&mut app, &mut session, -1.0, -1.0, 1.0, 1.0, "Dup");
    let second = add_scope_box(&mut app, &mut session, 10.0, 10.0, 20.0, 20.0, "Dup");
    assert!(first.0 < second.0, "the first box has the lower entity id");
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    let before = doc_snapshot(&app);

    let outcome = run_scope_crop(&mut app, &mut session, "Dup").expect("SCOPECROP");

    let range = plan_range(&app).expect("range");
    assert_eq!(
        range.crop,
        Some(box_crop(-1.0, -1.0, 1.0, 1.0)),
        "the lowest entity id wins"
    );
    assert_eq!(doc_snapshot(&app), before);
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("2 scope boxes share this name"),
        "{message}"
    );
    assert!(message.contains(&first.0.to_string()), "{message}");
}

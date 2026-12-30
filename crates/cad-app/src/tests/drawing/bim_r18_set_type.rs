//! Round-18 BIM type selector: `SETTYPE <family> <type>`.
//!
//! These contracts cover the two-field quoted grammar, exact family/type
//! matching against the loaded `BimDefinition::Type` table (family name in the
//! `Family`/`Name` text property, reference = the row's composite id),
//! cross-family disambiguation, the whole top-level selection rule, every
//! refusal with zero writes, the one-revision / one-undo-step write with
//! undo/redo replay, the same-type no-op, other BIM fields being preserved,
//! `selection_bim` resolving the new type name, and the reference surviving a
//! snapshot round trip and a `LOADFAMILY` reload.
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `pub(crate) mod set_type;` in
//! `app_arch.rs`, adds `CommandId::SetType`, `ArchCommand::SetType(SetTypeInput
//! { family, type_name })`, the crate-root re-export of `SetTypeInput`, the
//! command table/dispatch entry and the `SETTYPE` text argument parser (which
//! can share `parse_set_type_argument` from `app_arch::set_type`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::app_arch::set_type::{parse_set_type_argument, SetTypeArgumentError};
use crate::selection_bim::bim_property_rows;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use std::sync::Arc;

const TYPE_A_ID: &str = "type:rvt-family:Family A:Type A";
const TYPE_B_ID: &str = "type:rvt-family:Family A:Type B";
const OTHER_FAMILY_TYPE_A_ID: &str = "type:rvt-family:Family B:Type A";
const LEVEL_ID: &str = "level:rvt:Level 1";
const MATERIAL_ID: &str = "material:rvt:Steel";

/// Selection fixture entities: `E1` has BIM with no type, `E2` has a fully
/// populated BIM block already pointing at Type A, `E3` is a plain entity with
/// no BIM block, and `E4` points at Type B.
const E1: u128 = 101;
const E2: u128 = 102;
const E3: u128 = 103;
const E4: u128 = 104;

fn text(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Text(value.to_string()),
    }
}

fn pset(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.to_string(),
        properties,
    }
}

fn rvt_source(id: &str) -> BimSource {
    BimSource {
        connector: "rvt".into(),
        document_id: None,
        id: Some(id.into()),
        native_id: None,
    }
}

fn type_row(id: &str, name: &str, family: &str, category: &str) -> BimDefinition {
    BimDefinition::Type {
        id: id.into(),
        name: name.into(),
        class: Some("FamilyType".into()),
        category: Some(category.into()),
        psets: vec![
            pset("Family", vec![text("Name", family)]),
            pset("Revit Type Parameters", vec![text("Width", "800.00")]),
        ],
        source: rvt_source(&format!("{family}:{name}")),
        evidence: BimEvidence::Declared,
    }
}

fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    definitions
        .insert(type_row(TYPE_A_ID, "Type A", "Family A", "Doors"))
        .expect("Type A");
    definitions
        .insert(type_row(TYPE_B_ID, "Type B", "Family A", "Doors"))
        .expect("Type B");
    definitions
        .insert(type_row(
            OTHER_FAMILY_TYPE_A_ID,
            "Type A",
            "Family B",
            "Windows",
        ))
        .expect("Family B Type A");
    definitions
        .insert(BimDefinition::Level {
            id: LEVEL_ID.into(),
            name: "Level 1".into(),
            elevation: Some(0.0),
            source: rvt_source("Level 1"),
            evidence: BimEvidence::Declared,
        })
        .expect("Level 1");
    definitions
        .insert(BimDefinition::Material {
            id: MATERIAL_ID.into(),
            name: "Steel".into(),
            source: rvt_source("Steel"),
            evidence: BimEvidence::Declared,
        })
        .expect("Steel");
    definitions
}

fn element(source_id: &str, category: &str, name: &str, element_type: Option<&str>) -> BimElement {
    BimElement {
        category: Some(category.into()),
        name: Some(name.into()),
        source: BimSource {
            connector: "rvt".into(),
            document_id: Some("doc-1".into()),
            id: Some(source_id.into()),
            native_id: Some(format!("native-{source_id}")),
        },
        level: None,
        element_type: element_type.map(str::to_string),
        material: None,
        psets: vec![pset("Identity Data", vec![text("Mark", "orig")])],
        evidence: BimEvidence::Declared,
    }
}

/// A fully populated BIM row so preservation of every other field is visible.
fn full_element(source_id: &str, element_type: &str) -> BimElement {
    BimElement {
        category: Some("Doors".into()),
        name: Some("Door 1".into()),
        source: BimSource {
            connector: "rvt".into(),
            document_id: Some("doc-1".into()),
            id: Some(source_id.into()),
            native_id: Some("native-1".into()),
        },
        level: Some(LEVEL_ID.into()),
        element_type: Some(element_type.into()),
        material: Some(MATERIAL_ID.into()),
        psets: vec![
            pset("Identity Data", vec![text("Mark", "D-1")]),
            pset("Pset_Test", vec![text("Note", "keep")]),
        ],
        evidence: BimEvidence::Heuristic,
    }
}

/// A document with one layer and the four fixture entities, carrying the given
/// definition table.
fn fixture_with(definitions: BimDefinitions) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let rows = [
        (E1, element("elem-1", "scope_box", "Scope Box 1", None)),
        (E2, full_element("elem-2", TYPE_A_ID)),
        (E4, full_element("elem-4", TYPE_B_ID)),
    ];
    for (index, (id, bim)) in rows.into_iter().enumerate() {
        builder
            .insert_entity(ent(
                id,
                SemanticGeometry::Line {
                    start: p3(0.0, index as f64, 0.0),
                    end: p3(1.0, index as f64, 0.0),
                },
                index as i64,
            ))
            .unwrap();
        builder
            .set_entity_bim(EntityId(id), bim)
            .expect("the entity was inserted first");
    }
    builder
        .insert_entity(ent(
            E3,
            SemanticGeometry::Line {
                start: p3(0.0, 9.0, 0.0),
                end: p3(1.0, 9.0, 0.0),
            },
            9,
        ))
        .unwrap();
    builder.set_bim_definitions(definitions).unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn fixture() -> (Application, SessionState) {
    fixture_with(definitions())
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

#[derive(Debug, PartialEq)]
struct State {
    revision: Revision,
    undo: usize,
    definitions: BimDefinitions,
    elements: std::collections::BTreeMap<EntityId, BimElement>,
}

fn state(app: &Application) -> State {
    State {
        revision: revision(app),
        undo: undo_depth(app),
        definitions: drawing(app).bim_definitions().clone(),
        elements: drawing(app).bim_elements().clone(),
    }
}

fn ref_of_entity(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().copied().map(ref_of_entity));
}

fn make_command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn set_type_command(family: &str, type_name: &str) -> Command {
    make_command(
        CommandId::SetType,
        CommandPayload::Architecture(ArchCommand::SetType(SetTypeInput {
            family: family.to_string(),
            type_name: type_name.to_string(),
        })),
    )
}

fn set_type(
    app: &mut Application,
    session: &mut SessionState,
    family: &str,
    type_name: &str,
) -> CadResult<CommandOutcome> {
    app.set_type(session, &set_type_command(family, type_name))
}

fn expect_refusal(
    app: &mut Application,
    session: &mut SessionState,
    family: &str,
    type_name: &str,
    marker: &str,
) -> String {
    match set_type(app, session, family, type_name) {
        Ok(_) => panic!("expected `{marker}`, SETTYPE succeeded"),
        Err(error) => {
            let reason = error.to_string();
            assert!(reason.contains(marker), "expected `{marker}` in {reason}");
            reason
        }
    }
}

fn element_type(app: &Application, id: u128) -> Option<String> {
    drawing(app)
        .bim_element(EntityId(id))
        .and_then(|element| element.element_type.clone())
}

fn bim_type_row(app: &Application, id: u128) -> Option<String> {
    let reference = ref_of_entity(id);
    bim_property_rows(drawing(app), &reference, EntityId(id))
        .into_iter()
        .find(|row| row.key == "bim_type")
        .and_then(|row| row.value)
}

fn diagnostic_message(outcome: &CommandOutcome, code: &str) -> String {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
        .message
        .clone()
}

fn document_snapshot(app: &Application) -> cad_db::DocumentSnapshot {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
        )
        .expect("snapshot")
}

#[test]
fn settype_switches_selected_element_types_with_one_revision_and_undo_redo() {
    let (mut app, mut session) = fixture();
    let before_e1 = drawing(&app).bim_element(EntityId(E1)).cloned().unwrap();
    let before_e2 = drawing(&app).bim_element(EntityId(E2)).cloned().unwrap();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    // Pick order is E2 then E1; the outcome lists selected ids ascending.
    select(&mut session, &[E2, E1]);

    let outcome = set_type(&mut app, &mut session, "Family A", "Type A").expect("SETTYPE");
    assert!(
        outcome.changes.is_some(),
        "a real switch reports a change set"
    );
    let objects: Vec<u128> = outcome.objects.iter().map(|id| id.0).collect();
    assert_eq!(objects, vec![E1, E2]);
    let message = diagnostic_message(&outcome, "settype.applied");
    for fragment in ["Family A", "Type A", TYPE_A_ID, "2 selected", "1 changed"] {
        assert!(message.contains(fragment), "{message}");
    }
    for id in [E1, E2] {
        assert!(message.contains(&id.to_string()), "{message}");
    }
    assert!(!message.contains("nothing written"), "{message}");

    let after_e1 = drawing(&app).bim_element(EntityId(E1)).cloned().unwrap();
    assert_eq!(after_e1.element_type.as_deref(), Some(TYPE_A_ID));
    assert_eq!(after_e1.category, before_e1.category);
    assert_eq!(after_e1.name, before_e1.name);
    assert_eq!(after_e1.source, before_e1.source);
    assert_eq!(after_e1.level, before_e1.level);
    assert_eq!(after_e1.material, before_e1.material);
    assert_eq!(after_e1.psets, before_e1.psets);
    assert_eq!(after_e1.evidence, before_e1.evidence);
    assert_eq!(
        drawing(&app).bim_element(EntityId(E2)).cloned().unwrap(),
        before_e2,
        "an element already carrying the chosen type is untouched"
    );
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));
    assert_eq!(bim_type_row(&app, E2).as_deref(), Some("Type A"));
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);

    app.execute(
        &mut session,
        make_command(CommandId::Undo, CommandPayload::None),
    )
    .expect("undo");
    assert_eq!(
        drawing(&app).bim_element(EntityId(E1)).cloned().unwrap(),
        before_e1,
        "undo restores the previous element_type and every other field"
    );
    assert_eq!(element_type(&app, E1), None);
    assert_eq!(
        drawing(&app).bim_element(EntityId(E2)).cloned().unwrap(),
        before_e2
    );

    app.execute(
        &mut session,
        make_command(CommandId::Redo, CommandPayload::None),
    )
    .expect("redo");
    assert_eq!(
        drawing(&app).bim_element(EntityId(E1)).cloned().unwrap(),
        after_e1,
        "redo replays the switched type reference"
    );
    assert_eq!(element_type(&app, E1).as_deref(), Some(TYPE_A_ID));
}

#[test]
fn settype_repeating_the_current_type_is_a_noop_without_revision_or_history() {
    let (mut app, mut session) = fixture();
    // E4 already carries Type B.
    select(&mut session, &[E4]);
    let before = state(&app);
    let outcome = set_type(&mut app, &mut session, "Family A", "Type B").expect("no-op");
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.objects[0].0, E4);
    let message = diagnostic_message(&outcome, "settype.applied");
    for fragment in [
        "Family A",
        "Type B",
        TYPE_B_ID,
        "1 selected",
        "0 changed",
        "nothing written",
    ] {
        assert!(message.contains(fragment), "{message}");
    }
    assert_eq!(state(&app), before);

    // After a real switch, repeating the newly chosen type is a no-op too.
    select(&mut session, &[E1]);
    set_type(&mut app, &mut session, "Family A", "Type A").expect("switch");
    let after_switch = state(&app);
    let outcome = set_type(&mut app, &mut session, "Family A", "Type A").expect("no-op");
    assert!(outcome.changes.is_none());
    assert!(diagnostic_message(&outcome, "settype.applied").contains("nothing written"));
    assert_eq!(state(&app), after_switch);
}

#[test]
fn settype_refuses_bad_selections_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = state(&app);

    // Empty selection.
    session.selection = SelectionSet::default();
    expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.selection",
    );
    assert_eq!(state(&app), before);

    // A sub-element reference.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(E1),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face:1".into(),
            topology_revision: Revision(0),
        }),
    }]);
    expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.selection",
    );
    assert_eq!(state(&app), before);

    // A block-member instance path.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(E1),
        instance: InstancePath(vec![EntityId(E2)]),
        sub_element: None,
    }]);
    expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.selection",
    );
    assert_eq!(state(&app), before);

    // A reference from another document.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(2),
        entity: EntityId(E1),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.selection",
    );
    assert_eq!(state(&app), before);

    // A missing entity.
    select(&mut session, &[9999]);
    expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.selection",
    );
    assert_eq!(state(&app), before);

    // More than 64 references.
    session.selection =
        SelectionSet::from_refs((0..65u128).map(|offset| ref_of_entity(9000 + offset)));
    let message = expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.selection",
    );
    assert!(message.contains("65"), "{message}");
    assert_eq!(state(&app), before);
}

#[test]
fn settype_refuses_a_selection_containing_an_entity_without_bim_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = state(&app);

    // E3 is a plain entity with no bim block.
    select(&mut session, &[E3]);
    let message = expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.not_bim",
    );
    assert!(message.contains(&E3.to_string()), "{message}");
    assert_eq!(state(&app), before);

    // Mixed selection: the whole command refuses, so E1 is not written either.
    select(&mut session, &[E1, E3]);
    let message = expect_refusal(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "settype.not_bim",
    );
    assert!(message.contains(&E3.to_string()), "{message}");
    assert_eq!(state(&app), before);
    assert_eq!(element_type(&app, E1), None);
}

#[test]
fn settype_refuses_unknown_family_type_and_near_matches_with_zero_writes() {
    let (mut app, mut session) = fixture();
    select(&mut session, &[E1]);
    let before = state(&app);

    for (family, type_name) in [
        ("Family Z", "Type A"),
        ("Family A", "Type Z"),
        ("Family B", "Type B"),
        ("family a", "Type A"),
        ("Family A", "type a"),
        ("Family  A", "Type A"),
        ("Family A", "Type  A"),
        ("Family", "A"),
        ("Family A:Type A", "Type A"),
    ] {
        let message = expect_refusal(
            &mut app,
            &mut session,
            family,
            type_name,
            "settype.not_found",
        );
        assert!(message.contains(family.trim()), "{message}");
        assert!(message.contains(type_name.trim()), "{message}");
        assert_eq!(state(&app), before, "{family:?}/{type_name:?}");
    }
}

#[test]
fn settype_refuses_invalid_selectors_and_bad_payloads_with_zero_writes() {
    let (mut app, mut session) = fixture();
    select(&mut session, &[E1]);
    let before = state(&app);

    for (family, type_name, marker) in [
        ("", "Type A", "settype.family"),
        ("   ", "Type A", "settype.family"),
        ("Family\nA", "Type A", "settype.family"),
        ("Family A", "", "settype.type"),
        ("Family A", "   ", "settype.type"),
        ("Family A", "Type\u{0}A", "settype.type"),
    ] {
        expect_refusal(&mut app, &mut session, family, type_name, marker);
        assert_eq!(state(&app), before, "{family:?}/{type_name:?}");
    }

    for payload in [
        CommandPayload::None,
        CommandPayload::Architecture(ArchCommand::Sync),
    ] {
        let command = make_command(CommandId::SetType, payload);
        let error = match app.set_type(&mut session, &command) {
            Ok(_) => panic!("a non-SETTYPE payload must be refused"),
            Err(error) => error,
        };
        assert!(error.to_string().contains("settype.payload"), "{error}");
        assert_eq!(state(&app), before);
    }
}

#[test]
fn settype_locates_the_type_in_the_named_family_across_same_named_types() {
    let (mut app, mut session) = fixture();
    select(&mut session, &[E1]);
    let before_revision = revision(&app);

    let outcome =
        set_type(&mut app, &mut session, "  Family B  ", "  Type A  ").expect("Family B Type A");
    let message = diagnostic_message(&outcome, "settype.applied");
    assert!(message.contains("Family B"), "{message}");
    assert!(message.contains(OTHER_FAMILY_TYPE_A_ID), "{message}");
    assert_eq!(
        element_type(&app, E1).as_deref(),
        Some(OTHER_FAMILY_TYPE_A_ID)
    );
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));

    let outcome = set_type(&mut app, &mut session, "Family A", "Type A").expect("Family A Type A");
    assert!(diagnostic_message(&outcome, "settype.applied").contains(TYPE_A_ID));
    assert_eq!(element_type(&app, E1).as_deref(), Some(TYPE_A_ID));
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));
}

#[test]
fn settype_refuses_ambiguous_and_malformed_type_definitions_with_zero_writes() {
    // Two rows name the same (family, type) pair: ambiguous, so refuse.
    let mut ambiguous = definitions();
    ambiguous
        .upsert(type_row(
            "type:a:Family A:Type A",
            "Type A",
            "Family A",
            "Doors",
        ))
        .unwrap();
    let (mut app, mut session) = fixture_with(ambiguous);
    select(&mut session, &[E1]);
    let before = state(&app);
    let message = expect_refusal(&mut app, &mut session, "Family A", "Type A", "settype.type");
    assert!(
        message.contains("2 loaded type definitions") || message.contains("requires exactly one"),
        "{message}"
    );
    assert_eq!(state(&app), before);

    // One row carries conflicting Family/Name values: malformed, refuse.
    let mut conflicting = definitions();
    conflicting
        .upsert(BimDefinition::Type {
            id: TYPE_A_ID.into(),
            name: "Type A".into(),
            class: Some("FamilyType".into()),
            category: Some("Doors".into()),
            psets: vec![pset(
                "Family",
                vec![text("Name", "Family A"), text("Name", "Family B")],
            )],
            source: rvt_source("Family A:Type A"),
            evidence: BimEvidence::Declared,
        })
        .unwrap();
    let (mut app, mut session) = fixture_with(conflicting);
    select(&mut session, &[E1]);
    let before = state(&app);
    let message = expect_refusal(&mut app, &mut session, "Family A", "Type A", "settype.type");
    assert!(
        message.contains("conflicting Family/Name") || message.contains("malformed"),
        "{message}"
    );
    assert_eq!(state(&app), before);

    // A Family/Name property with a non-text value alongside the matching name.
    let mut non_text = definitions();
    non_text
        .upsert(BimDefinition::Type {
            id: TYPE_A_ID.into(),
            name: "Type A".into(),
            class: Some("FamilyType".into()),
            category: Some("Doors".into()),
            psets: vec![pset(
                "Family",
                vec![
                    text("Name", "Family A"),
                    BimProperty {
                        name: "Name".into(),
                        value: BimValue::Integer(7),
                    },
                ],
            )],
            source: rvt_source("Family A:Type A"),
            evidence: BimEvidence::Declared,
        })
        .unwrap();
    let (mut app, mut session) = fixture_with(non_text);
    select(&mut session, &[E1]);
    let before = state(&app);
    let message = expect_refusal(&mut app, &mut session, "Family A", "Type A", "settype.type");
    assert!(
        message.contains("non-text Family/Name") || message.contains("malformed"),
        "{message}"
    );
    assert_eq!(state(&app), before);
}

#[test]
fn settype_reference_survives_a_snapshot_round_trip() {
    let (mut app, mut session) = fixture();
    select(&mut session, &[E1]);
    set_type(&mut app, &mut session, "Family A", "Type B").expect("switch");
    assert_eq!(element_type(&app, E1).as_deref(), Some(TYPE_B_ID));

    let snapshot = document_snapshot(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("decode snapshot");
    assert_eq!(
        reopened
            .bim_element(EntityId(E1))
            .and_then(|element| element.element_type.as_deref()),
        Some(TYPE_B_ID),
        "the element's type reference is persisted in the BIM block"
    );
    assert_eq!(
        reopened.bim_definitions(),
        drawing(&app).bim_definitions(),
        "the loaded type definition table is persisted with it"
    );
    let rows = bim_property_rows(&reopened, &ref_of_entity(E1), EntityId(E1));
    let row = rows
        .iter()
        .find(|row| row.key == "bim_type")
        .expect("bim_type row on the reopened document");
    assert_eq!(row.value.as_deref(), Some("Type B"));
}

#[cfg(feature = "formats-rvt")]
#[test]
fn settype_uses_the_loadfamily_reference_and_survives_an_idempotent_reload() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(ent(
            E1,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            0,
        ))
        .unwrap();
    builder
        .set_entity_bim(
            EntityId(E1),
            element("elem-1", "scope_box", "Scope Box 1", None),
        )
        .unwrap();
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);

    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/rvt/synthetic-family.rfa"),
    )
    .expect("the synthetic family fixture is committed");
    let load_command = |bytes: Vec<u8>| {
        make_command(
            CommandId::Extended(ExtendedCommandId::LoadFamily),
            CommandPayload::LoadFamily(crate::LoadFamilyCommand {
                path: "fixtures/rvt/synthetic-family.rfa".into(),
                bytes,
                type_name: None,
            }),
        )
    };
    app.execute(&mut session, load_command(bytes.clone()))
        .expect("LOADFAMILY loads Family A Type A/Type B");

    select(&mut session, &[E1]);
    let outcome =
        set_type(&mut app, &mut session, "Family A", "Type A").expect("SETTYPE after LOADFAMILY");
    assert!(diagnostic_message(&outcome, "settype.applied").contains(TYPE_A_ID));
    assert_eq!(element_type(&app, E1).as_deref(), Some(TYPE_A_ID));
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));

    // Re-loading the same family is idempotent and leaves the element reference
    // and its resolved type name alone.
    app.execute(&mut session, load_command(bytes))
        .expect("idempotent reload");
    assert_eq!(element_type(&app, E1).as_deref(), Some(TYPE_A_ID));
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));
}

#[test]
fn settype_argument_grammar_matches_the_quoting_and_escape_rules() {
    let parsed = parse_set_type_argument("FamilyA TypeA").expect("two unquoted fields");
    assert_eq!(parsed.family, "FamilyA");
    assert_eq!(parsed.type_name, "TypeA");

    let parsed =
        parse_set_type_argument("  \"Family A\"   \"Type A\"  ").expect("quoted fields and spaces");
    assert_eq!(parsed.family, "Family A");
    assert_eq!(parsed.type_name, "Type A");

    let parsed = parse_set_type_argument(r#""Fam\"ily\\" "Type A""#).expect("quoted escapes");
    assert_eq!(parsed.family, "Fam\"ily\\");
    assert_eq!(parsed.type_name, "Type A");

    let parsed = parse_set_type_argument(r#""A\nB" TypeA"#).expect("unknown backslash literal");
    assert_eq!(parsed.family, r"A\nB");

    let parsed = parse_set_type_argument(r#"Fam"ily TypeA"#).expect("interior quote literal");
    assert_eq!(parsed.family, "Fam\"ily");

    let parsed = parse_set_type_argument("\"\" \"\"").expect("empty quoted fields parse");
    assert_eq!(parsed.family, "");
    assert_eq!(parsed.type_name, "");

    assert_eq!(
        parse_set_type_argument("").err().expect("empty argument"),
        SetTypeArgumentError::Empty
    );
    assert_eq!(
        parse_set_type_argument("   ")
            .err()
            .expect("blank argument"),
        SetTypeArgumentError::Empty
    );
    assert_eq!(
        parse_set_type_argument("FamilyA").err().expect("one field"),
        SetTypeArgumentError::FieldCount(1)
    );
    assert_eq!(
        parse_set_type_argument("FamilyA TypeA extra")
            .err()
            .expect("three fields"),
        SetTypeArgumentError::FieldCount(3)
    );
    assert_eq!(
        parse_set_type_argument("Family A TypeA")
            .err()
            .expect("unquoted whitespace splits fields"),
        SetTypeArgumentError::FieldCount(3)
    );
    assert_eq!(
        parse_set_type_argument("\"Family A\" \"Type A")
            .err()
            .expect("unclosed quote"),
        SetTypeArgumentError::UnclosedQuote
    );
    assert_eq!(
        parse_set_type_argument("\"Family A\"x \"Type A\"")
            .err()
            .expect("characters after closing quote"),
        SetTypeArgumentError::TrailingCharacters
    );
    for bad in [
        "FamilyA TypeA\u{0}",
        "FamilyA \"Type\nA\"",
        "FamilyA\tTypeA",
    ] {
        assert_eq!(
            parse_set_type_argument(bad)
                .err()
                .expect("control character"),
            SetTypeArgumentError::ControlCharacter,
            "{bad:?}"
        );
    }
    assert!(SetTypeArgumentError::FieldCount(1)
        .to_string()
        .contains("got 1"));
    assert!(SetTypeArgumentError::UnclosedQuote
        .to_string()
        .contains("unterminated"));
}

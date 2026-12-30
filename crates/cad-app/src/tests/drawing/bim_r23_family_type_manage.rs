//! Round-23 BIM family type management: `FAMILYTYPE DELETE` and `FAMILYTYPE RENAME`.
//!
//! Covers the quoted grammar, exact family/type matching across families, the
//! id-preserving rename (element references stay valid and `selection_bim`
//! resolves the new name), no-op/duplicate/in-use refusals with zero writes,
//! one revision / one undo step with undo/redo replay, and snapshot reopen.
//!
//! Wiring note: registration declares this module from `tests/drawing/mod.rs`,
//! `pub(crate) mod family_type_manage;` in `app_arch.rs`, `CommandId::FamilyType`,
//! `ArchCommand::FamilyType(FamilyTypeInput { action, family, type_name,
//! new_name })`, the crate-root `FamilyTypeInput` re-export, the command
//! table/dispatch entry calling `self.family_type(session, command)`, and the
//! `FAMILYTYPE` text parser (can share `parse_family_type_argument`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::app_arch::family_type_manage::{parse_family_type_argument, FamilyTypeArgumentError};
use crate::selection_bim::bim_property_rows;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use std::collections::BTreeMap;

const TYPE_A_ID: &str = "type:rvt-family:Family A:Type A";
const TYPE_B_ID: &str = "type:rvt-family:Family A:Type B";
const OTHER_FAMILY_TYPE_A_ID: &str = "type:rvt-family:Family B:Type A";
const OTHER_FAMILY_TYPE_C_ID: &str = "type:rvt-family:Family B:Type C";
const LEVEL_ID: &str = "level:rvt:Level 1";
const MATERIAL_ID: &str = "material:rvt:Steel";
/// Short handles for the field refusal markers (full strings kept for assertions).
const F: &str = "familytype.family";
const T: &str = "familytype.type";
const N: &str = "familytype.name";

/// `E1` references Family A `Type A`; `E2` references Family B `Type C`.
/// Family A `Type B` and Family B `Type A` are therefore unused.
const E1: u128 = 201;
const E2: u128 = 202;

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
            pset(
                "Revit Type Parameters",
                vec![text("Width", "800.00"), text("Height", "2100.00")],
            ),
        ],
        source: rvt_source(&format!("{family}:{name}")),
        evidence: BimEvidence::Declared,
    }
}

fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    for (id, name, family, category) in [
        (TYPE_A_ID, "Type A", "Family A", "Doors"),
        (TYPE_B_ID, "Type B", "Family A", "Doors"),
        (OTHER_FAMILY_TYPE_A_ID, "Type A", "Family B", "Windows"),
        (OTHER_FAMILY_TYPE_C_ID, "Type C", "Family B", "Windows"),
    ] {
        definitions
            .insert(type_row(id, name, family, category))
            .expect("type row");
    }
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

fn element(source_id: &str, element_type: Option<&str>) -> BimElement {
    BimElement {
        category: Some("Doors".into()),
        name: Some(format!("Element {source_id}")),
        source: BimSource {
            connector: "rvt".into(),
            document_id: Some("doc-1".into()),
            id: Some(source_id.into()),
            native_id: None,
        },
        level: None,
        element_type: element_type.map(str::to_string),
        material: None,
        psets: vec![pset("Identity Data", vec![text("Mark", "orig")])],
        evidence: BimEvidence::Declared,
    }
}

fn fixture_with(
    definitions: BimDefinitions,
    elements: &[(u128, BimElement)],
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (index, (id, bim)) in elements.iter().enumerate() {
        let y = index as f64;
        builder
            .insert_entity(ent(
                *id,
                SemanticGeometry::Line {
                    start: p3(0.0, y, 0.0),
                    end: p3(1.0, y, 0.0),
                },
                index as i64,
            ))
            .unwrap();
        builder
            .set_entity_bim(EntityId(*id), bim.clone())
            .expect("the entity was inserted first");
    }
    builder.set_bim_definitions(definitions).unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn fixture() -> (Application, SessionState) {
    fixture_with(
        definitions(),
        &[
            (E1, element("elem-1", Some(TYPE_A_ID))),
            (E2, element("elem-2", Some(OTHER_FAMILY_TYPE_C_ID))),
        ],
    )
}

/// A definitions-only fixture for malformed/ambiguous tables (no elements).
fn fixture_defs_only(definitions: BimDefinitions) -> (Application, SessionState) {
    fixture_with(definitions, &[])
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn stored_definitions(app: &Application) -> &BimDefinitions {
    drawing(app).bim_definitions()
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

#[derive(Debug, PartialEq)]
struct State {
    revision: Revision,
    undo: usize,
    definitions: BimDefinitions,
    elements: BTreeMap<EntityId, BimElement>,
}

fn state(app: &Application) -> State {
    State {
        revision: revision(app),
        undo: undo_depth(app),
        definitions: stored_definitions(app).clone(),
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

fn bim_type_row(app: &Application, entity: u128) -> Option<String> {
    bim_property_rows(drawing(app), &ref_of_entity(entity), EntityId(entity))
        .into_iter()
        .find(|row| row.key == "bim_type")
        .and_then(|row| row.value)
}

/// The names of every `BimDefinition::Type` row of `family`, in id order.
fn type_names(app: &Application, family: &str) -> Vec<String> {
    let mut names = Vec::new();
    for definition in stored_definitions(app).iter() {
        if let BimDefinition::Type { name, psets, .. } = definition {
            let belongs = psets.iter().filter(|set| set.name == "Family").any(|set| {
                set.properties.iter().any(|property| {
                    property.name == "Name"
                        && matches!(&property.value, BimValue::Text(text) if text.as_str() == family)
                })
            });
            if belongs {
                names.push(name.clone());
            }
        }
    }
    names
}

fn stored_type_name(app: &Application, id: &str) -> Option<String> {
    match stored_definitions(app).get(id) {
        Some(BimDefinition::Type { name, .. }) => Some(name.clone()),
        _ => None,
    }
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

fn manage_command(action: &str, family: &str, type_name: &str, new_name: Option<&str>) -> Command {
    make_command(
        CommandId::FamilyType,
        CommandPayload::Architecture(ArchCommand::FamilyType(FamilyTypeInput {
            action: action.to_string(),
            family: family.to_string(),
            type_name: type_name.to_string(),
            new_name: new_name.map(str::to_string),
        })),
    )
}

fn manage(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    family: &str,
    type_name: &str,
    new_name: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.family_type(
        session,
        &manage_command(action, family, type_name, new_name),
    )
}

fn expect_refusal(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    family: &str,
    type_name: &str,
    new_name: Option<&str>,
    marker: &str,
) -> String {
    match manage(app, session, action, family, type_name, new_name) {
        Ok(_) => panic!("expected `{marker}`, FAMILYTYPE `{action}` succeeded"),
        Err(error) => {
            let reason = error.to_string();
            assert!(reason.contains(marker), "expected `{marker}` in {reason}");
            reason
        }
    }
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

/// Refuse `Family A` / `Type A` for both actions with `marker` and zero writes.
fn expect_both_refused(
    app: &mut Application,
    session: &mut SessionState,
    before: &State,
    marker: &str,
    detail: &str,
) {
    for (action, new_name) in [("DELETE", None), ("RENAME", Some("Type B"))] {
        let reason = expect_refusal(app, session, action, "Family A", "Type A", new_name, marker);
        assert!(reason.contains(detail), "{reason}");
        assert_eq!(&state(app), before);
    }
}

/// Parse one `FAMILYTYPE` argument and assert all four payload fields.
fn check(input: &str, action: &str, family: &str, type_name: &str, new_name: Option<&str>) {
    let parsed = parse_family_type_argument(input).expect("argument parses");
    assert_eq!(parsed.action, action, "{input:?}");
    assert_eq!(parsed.family, family, "{input:?}");
    assert_eq!(parsed.type_name, type_name, "{input:?}");
    assert_eq!(parsed.new_name.as_deref(), new_name, "{input:?}");
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, make_command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
}

fn redo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, make_command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
}

/// A single `Family A` / `Type A` row whose `Family` set also carries `extra`.
fn malformed_definitions(extra: BimProperty) -> BimDefinitions {
    let mut row = type_row(TYPE_A_ID, "Type A", "Family A", "Doors");
    if let BimDefinition::Type { psets, .. } = &mut row {
        psets[0].properties.push(extra);
    }
    let mut definitions = BimDefinitions::new();
    definitions.insert(row).expect("malformed row");
    definitions
}

#[test]
fn familytype_rename_updates_name_keeps_id_and_replays_undo_redo() {
    let (mut app, mut session) = fixture();
    let before_table = stored_definitions(&app).clone();
    let before_row = before_table
        .get(TYPE_A_ID)
        .cloned()
        .expect("Family A Type A");
    let before_elements = drawing(&app).bim_elements().clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = manage(
        &mut app,
        &mut session,
        "RENAME",
        "Family A",
        "Type A",
        Some("Type C"),
    )
    .expect("rename");
    assert!(
        outcome.changes.is_some(),
        "a real rename reports its change set"
    );
    assert!(outcome.objects.is_empty());
    let message = diagnostic_message(&outcome, "familytype.renamed");
    for fragment in ["Family A", "Type A", "Type C", TYPE_A_ID, "->"] {
        assert!(message.contains(fragment), "{message}");
    }

    let after_table = stored_definitions(&app).clone();
    let mut expected_row = before_row.clone();
    if let BimDefinition::Type { name, .. } = &mut expected_row {
        *name = "Type C".into();
    }
    let mut expected_table = before_table.clone();
    expected_table
        .upsert(expected_row)
        .expect("the expected row keeps its id");
    assert_eq!(
        after_table, expected_table,
        "only the name changes; id, psets, class, category, source, evidence and every other row stay"
    );
    assert_eq!(
        type_names(&app, "Family A"),
        vec!["Type C".to_string(), "Type B".to_string()],
        "the family type list shows the new name in id order"
    );
    // Rename is allowed while the type is in use: the id reference is
    // untouched and the element now resolves the new display name.
    assert_eq!(drawing(&app).bim_elements(), &before_elements);
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(E1))
            .and_then(|element| element.element_type.as_deref()),
        Some(TYPE_A_ID)
    );
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type C"));
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);

    undo(&mut app, &mut session);
    assert_eq!(stored_definitions(&app), &before_table);
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));
    redo(&mut app, &mut session);
    assert_eq!(stored_definitions(&app), &after_table);
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type C"));
}

#[test]
fn familytype_rename_to_the_same_name_is_a_noop_without_revision_or_history() {
    let (mut app, mut session) = fixture();
    let before = state(&app);
    for new_name in ["Type A", "  Type A  "] {
        let outcome = manage(
            &mut app,
            &mut session,
            "RENAME",
            "Family A",
            "Type A",
            Some(new_name),
        )
        .expect("same-name no-op");
        assert!(outcome.changes.is_none());
        let message = diagnostic_message(&outcome, "familytype.renamed");
        assert!(message.contains("nothing written"), "{message}");
        for fragment in ["Family A", "Type A", TYPE_A_ID] {
            assert!(message.contains(fragment), "{message}");
        }
        assert_eq!(state(&app), before, "{new_name:?}");
    }
}

#[test]
fn familytype_rename_refuses_a_duplicate_name_in_the_same_family_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = state(&app);
    for (type_name, new_name) in [
        ("Type B", "Type A"),
        ("Type A", "Type B"),
        ("Type B", "  Type A  "),
    ] {
        let reason = expect_refusal(
            &mut app,
            &mut session,
            "RENAME",
            "Family A",
            type_name,
            Some(new_name),
            "familytype.duplicate",
        );
        assert!(reason.contains("Family A"), "{reason}");
        assert_eq!(state(&app), before, "{type_name:?} -> {new_name:?}");
    }
    // The same name in another family is not a duplicate: Family B already has
    // a Type C, and renaming Family A's Type A to Type C is allowed.
    let outcome = manage(
        &mut app,
        &mut session,
        "RENAME",
        "Family A",
        "Type A",
        Some("Type C"),
    )
    .expect("cross-family same name is allowed");
    assert!(outcome.changes.is_some());
    assert_eq!(stored_type_name(&app, TYPE_A_ID).as_deref(), Some("Type C"));
    assert_eq!(
        stored_type_name(&app, OTHER_FAMILY_TYPE_C_ID).as_deref(),
        Some("Type C"),
        "Family B's Type C is untouched"
    );
}

#[test]
fn familytype_delete_unused_type_removes_only_that_row_and_replays_undo_redo() {
    let (mut app, mut session) = fixture();
    let before_table = stored_definitions(&app).clone();
    let mut expected_table = BimDefinitions::new();
    for definition in before_table
        .iter()
        .filter(|definition| definition.id() != TYPE_B_ID)
    {
        expected_table.insert(definition.clone()).unwrap();
    }
    let before_elements = drawing(&app).bim_elements().clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = manage(&mut app, &mut session, "DELETE", "Family A", "Type B", None)
        .expect("delete unused");
    assert!(
        outcome.changes.is_some(),
        "a real delete reports its change set"
    );
    assert!(outcome.objects.is_empty());
    let message = diagnostic_message(&outcome, "familytype.deleted");
    for fragment in ["Family A", "Type B", TYPE_B_ID] {
        assert!(message.contains(fragment), "{message}");
    }

    assert_eq!(stored_definitions(&app).get(TYPE_B_ID), None);
    assert_eq!(
        stored_definitions(&app),
        &expected_table,
        "only the deleted row is removed"
    );
    assert_eq!(type_names(&app, "Family A"), vec!["Type A".to_string()]);
    assert_eq!(drawing(&app).bim_elements(), &before_elements);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    let after_table = stored_definitions(&app).clone();

    undo(&mut app, &mut session);
    assert_eq!(stored_definitions(&app), &before_table);
    assert_eq!(stored_type_name(&app, TYPE_B_ID).as_deref(), Some("Type B"));
    redo(&mut app, &mut session);
    assert_eq!(stored_definitions(&app), &after_table);
    assert_eq!(stored_definitions(&app).get(TYPE_B_ID), None);
}

#[test]
fn familytype_delete_matches_the_family_name_exactly_across_families() {
    let (mut app, mut session) = fixture();
    // E1 references Family A's Type A. Deleting Family B's same-named Type A
    // must neither be blocked by E1 nor touch Family A's row.
    let outcome = manage(&mut app, &mut session, "DELETE", "Family B", "Type A", None)
        .expect("delete Family B Type A");
    assert!(outcome.changes.is_some());
    assert_eq!(stored_definitions(&app).get(OTHER_FAMILY_TYPE_A_ID), None);
    assert!(stored_definitions(&app).get(TYPE_A_ID).is_some());
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(E1))
            .and_then(|element| element.element_type.as_deref()),
        Some(TYPE_A_ID)
    );
    assert_eq!(bim_type_row(&app, E1).as_deref(), Some("Type A"));
    assert_eq!(type_names(&app, "Family B"), vec!["Type C".to_string()]);
    assert_eq!(
        type_names(&app, "Family A"),
        vec!["Type A".to_string(), "Type B".to_string()]
    );
    undo(&mut app, &mut session);
    assert!(stored_definitions(&app)
        .get(OTHER_FAMILY_TYPE_A_ID)
        .is_some());
    assert_eq!(
        stored_type_name(&app, OTHER_FAMILY_TYPE_A_ID).as_deref(),
        Some("Type A")
    );
}

#[test]
fn familytype_delete_in_use_type_is_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = state(&app);
    let reason = expect_refusal(
        &mut app,
        &mut session,
        "DELETE",
        "Family A",
        "Type A",
        None,
        "familytype.in_use",
    );
    assert!(
        reason.contains("Family A") && reason.contains("Type A"),
        "{reason}"
    );
    assert!(reason.contains(&E1.to_string()), "{reason}");
    assert_eq!(state(&app), before);
    // Family B Type C is referenced by E2.
    let reason = expect_refusal(
        &mut app,
        &mut session,
        "DELETE",
        "Family B",
        "Type C",
        None,
        "familytype.in_use",
    );
    assert!(reason.contains(&E2.to_string()), "{reason}");
    assert_eq!(state(&app), before);
}

#[test]
fn familytype_refuses_unknown_family_and_type_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = state(&app);
    let cases = [
        ("DELETE", "Family Z", "Type A", None),
        ("DELETE", "Family A", "Type Z", None),
        ("DELETE", "Family B", "Type B", None),
        ("RENAME", "Family Z", "Type A", Some("Type X")),
        ("RENAME", "Family A", "Type Z", Some("Type X")),
        ("RENAME", "family a", "Type A", Some("Type X")),
        ("RENAME", "Family A", "type a", Some("Type X")),
    ];
    for (action, family, type_name, new_name) in cases {
        expect_refusal(
            &mut app,
            &mut session,
            action,
            family,
            type_name,
            new_name,
            "familytype.not_found",
        );
        assert_eq!(state(&app), before, "{action}/{family}/{type_name}");
    }
}

#[test]
fn familytype_refuses_invalid_fields_action_and_bad_payloads_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = state(&app);
    let lf = "F".repeat(65);
    let lt = "T".repeat(65);
    let ln = "N".repeat(65);
    let la = "A".repeat(65);

    let field_cases: &[(&str, &str, &str, Option<&str>, &str)] = &[
        ("DELETE", "", "Type A", None, F),
        ("DELETE", "   ", "Type A", None, F),
        ("DELETE", "Family A", "", None, T),
        ("DELETE", "Family A", "   ", None, T),
        ("DELETE", "Family\nA", "Type A", None, F),
        ("DELETE", "Family A\n", "Type A", None, F),
        ("DELETE", "Family A", "Type\u{0}A", None, T),
        ("RENAME", "Family A", "Type A", Some(""), N),
        ("RENAME", "Family A", "Type A", Some("   "), N),
        ("RENAME", "Family A", "Type A", Some("New\nName"), N),
        ("RENAME", lf.as_str(), "Type A", Some("Type X"), F),
        ("RENAME", "Family A", lt.as_str(), Some("Type X"), T),
        ("RENAME", "Family A", "Type A", Some(ln.as_str()), N),
        ("DELETE", lf.as_str(), "Type A", None, F),
    ];
    for &(action, family, type_name, new_name, marker) in field_cases {
        expect_refusal(
            &mut app,
            &mut session,
            action,
            family,
            type_name,
            new_name,
            marker,
        );
        assert_eq!(
            state(&app),
            before,
            "{action}/{family:?}/{type_name:?}/{new_name:?}"
        );
    }

    let action_cases: &[(&str, Option<&str>)] = &[
        ("", None),
        ("   ", None),
        ("REMOVE", None),
        ("RENAMED", Some("Type X")),
        ("DEL\nETE", None),
        (la.as_str(), None),
    ];
    for &(action, new_name) in action_cases {
        expect_refusal(
            &mut app,
            &mut session,
            action,
            "Family A",
            "Type A",
            new_name,
            "familytype.action",
        );
        assert_eq!(state(&app), before, "action {action:?}");
    }

    let error = app
        .family_type(
            &mut session,
            &make_command(CommandId::FamilyType, CommandPayload::None),
        )
        .expect_err("missing payload");
    assert!(error.to_string().contains("familytype.payload"), "{error}");
    let error = app
        .family_type(
            &mut session,
            &make_command(
                CommandId::FamilyType,
                CommandPayload::Architecture(ArchCommand::Sync),
            ),
        )
        .expect_err("wrong architecture payload");
    assert!(error.to_string().contains("familytype.payload"), "{error}");
    // DELETE with a fourth field and RENAME without one are payload-shape refusals.
    let error = manage(
        &mut app,
        &mut session,
        "DELETE",
        "Family A",
        "Type B",
        Some("Type X"),
    )
    .expect_err("DELETE with a fourth field is refused");
    assert!(error.to_string().contains("familytype.payload"), "{error}");
    let error = manage(&mut app, &mut session, "RENAME", "Family A", "Type B", None)
        .expect_err("RENAME without a new name is refused");
    assert!(error.to_string().contains("familytype.payload"), "{error}");
    assert_eq!(state(&app), before);
}

#[test]
fn familytype_accepts_the_64_character_boundary_and_trims_fields() {
    let (mut app, mut session) = fixture();
    let name64 = "N".repeat(64);
    let family = "  Family A  ".to_string();
    let padded_new = format!("  {name64}  ");

    // Action case, action/field trimming and the 64-character limit.
    let outcome = manage(
        &mut app,
        &mut session,
        "  ReNaMe  ",
        &family,
        "  Type B  ",
        Some(&padded_new),
    )
    .expect("boundary rename");
    assert!(outcome.changes.is_some());
    assert_eq!(
        stored_type_name(&app, TYPE_B_ID).as_deref(),
        Some(name64.as_str()),
        "the trimmed new name is stored, not the padded input"
    );
    // The renamed type is looked up by its new trimmed name; a lowercase,
    // padded action and type name address the same row.
    let outcome = manage(
        &mut app,
        &mut session,
        " delete ",
        &family,
        &padded_new,
        None,
    )
    .expect("delete renamed type");
    assert!(outcome.changes.is_some());
    assert_eq!(stored_definitions(&app).get(TYPE_B_ID), None);
}

#[test]
fn familytype_refuses_ambiguous_and_malformed_definitions_with_zero_writes() {
    // Two rows of the same family and type: ambiguous.
    let mut ambiguous = BimDefinitions::new();
    ambiguous
        .insert(type_row(
            "type:z:Family A:Type A",
            "Type A",
            "Family A",
            "Doors",
        ))
        .unwrap();
    ambiguous
        .insert(type_row(
            "type:a:Family A:Type A",
            "Type A",
            "Family A",
            "Doors",
        ))
        .unwrap();
    let (mut app, mut session) = fixture_defs_only(ambiguous);
    let before = state(&app);
    expect_both_refused(
        &mut app,
        &mut session,
        &before,
        "familytype.type",
        "2 loaded type definitions",
    );

    for (extra, detail) in [
        (text("Name", "Family Z"), "conflicting Family/Name"),
        (
            BimProperty {
                name: "Name".into(),
                value: BimValue::Integer(1),
            },
            "non-text Family/Name",
        ),
    ] {
        let (mut app, mut session) = fixture_defs_only(malformed_definitions(extra));
        let before = state(&app);
        expect_both_refused(&mut app, &mut session, &before, "familytype.type", detail);
    }
}

#[test]
fn familytype_rename_and_delete_survive_a_snapshot_round_trip() {
    let (mut app, mut session) = fixture();
    // Rename the in-use type (allowed: the id is kept) and delete the unused
    // same-named type of the other family.
    manage(
        &mut app,
        &mut session,
        "RENAME",
        "Family A",
        "Type A",
        Some("Type D"),
    )
    .expect("rename");
    manage(&mut app, &mut session, "DELETE", "Family B", "Type A", None).expect("delete");

    let document = &app.workspace.documents[&DocumentId(1)];
    let snapshot = document
        .drawing
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot");
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("decode snapshot");
    assert_eq!(reopened.bim_definitions(), stored_definitions(&app));
    assert_eq!(stored_type_name(&app, TYPE_A_ID).as_deref(), Some("Type D"));
    let Some(BimDefinition::Type { name, .. }) = reopened.bim_definitions().get(TYPE_A_ID) else {
        panic!("Family A's type row is a Type row after reopen");
    };
    assert_eq!(name.as_str(), "Type D");
    assert!(reopened.bim_definitions().get(TYPE_B_ID).is_some());
    assert!(reopened
        .bim_definitions()
        .get(OTHER_FAMILY_TYPE_A_ID)
        .is_none());
    assert!(reopened
        .bim_definitions()
        .get(OTHER_FAMILY_TYPE_C_ID)
        .is_some());
    assert!(reopened.bim_definitions().get(LEVEL_ID).is_some());
    assert!(reopened.bim_definitions().get(MATERIAL_ID).is_some());

    assert_eq!(
        reopened
            .bim_element(EntityId(E1))
            .and_then(|element| element.element_type.as_deref()),
        Some(TYPE_A_ID)
    );
    let rows = bim_property_rows(&reopened, &ref_of_entity(E1), EntityId(E1));
    let row = rows
        .iter()
        .find(|row| row.key == "bim_type")
        .expect("bim_type row on the reopened document");
    assert_eq!(row.value.as_deref(), Some("Type D"));
    let rows = bim_property_rows(&reopened, &ref_of_entity(E2), EntityId(E2));
    let row = rows
        .iter()
        .find(|row| row.key == "bim_type")
        .expect("bim_type row for E2 on the reopened document");
    assert_eq!(row.value.as_deref(), Some("Type C"));
}

#[test]
fn family_type_argument_grammar_quotes_escapes_and_whitespace() {
    check(
        "  DELETE   FamilyA    TypeA  ",
        "DELETE",
        "FamilyA",
        "TypeA",
        None,
    );
    // The parser keeps the action as typed; the application matches case-insensitively.
    check(
        "rename FamilyA TypeA TypeB",
        "rename",
        "FamilyA",
        "TypeA",
        Some("TypeB"),
    );
    check(
        r#"RENAME "Family A" "Type A" "New Type""#,
        "RENAME",
        "Family A",
        "Type A",
        Some("New Type"),
    );
    check(
        r#"RENAME "Fam\"ily\\" "Type A" "New\"Type""#,
        "RENAME",
        "Fam\"ily\\",
        "Type A",
        Some("New\"Type"),
    );
    check(
        r#"RENAME "A\nB" TypeA TypeB"#,
        "RENAME",
        r"A\nB",
        "TypeA",
        Some("TypeB"),
    );
    check(
        r#"DELETE Fam"ily TypeA"#,
        "DELETE",
        "Fam\"ily",
        "TypeA",
        None,
    );
    // Empty quoted fields parse; the application rejects empty action/family/type.
    check("\"\" \"\" \"\"", "", "", "", None);
    check(
        "DELETE FamilyA TypeA \"\"",
        "DELETE",
        "FamilyA",
        "TypeA",
        Some(""),
    );
}

#[test]
fn family_type_argument_rejects_missing_extra_unclosed_and_control_input() {
    assert_eq!(
        parse_family_type_argument("").unwrap_err(),
        FamilyTypeArgumentError::Empty
    );
    assert_eq!(
        parse_family_type_argument("   ").unwrap_err(),
        FamilyTypeArgumentError::Empty
    );
    for (bad, count) in [("DELETE", 1usize), ("DELETE FamilyA", 2)] {
        let error = parse_family_type_argument(bad).unwrap_err();
        assert_eq!(error, FamilyTypeArgumentError::FieldCount(count), "{bad:?}");
    }
    assert_eq!(
        parse_family_type_argument("DELETE FamilyA TypeA Extra Extra").unwrap_err(),
        FamilyTypeArgumentError::FieldCount(5)
    );
    for (bad, error) in [
        (
            r#"DELETE "Family A" "Type A"#,
            FamilyTypeArgumentError::UnclosedQuote,
        ),
        (
            r#"DELETE "Family A"x "Type A""#,
            FamilyTypeArgumentError::TrailingCharacters,
        ),
    ] {
        assert_eq!(
            parse_family_type_argument(bad).unwrap_err(),
            error,
            "{bad:?}"
        );
    }
    for bad in [
        "DELETE Fam\u{0} TypeA",
        "DELETE FamilyA TypeA \"New\nName\"",
        "DELETE\tFamilyA\tTypeA",
    ] {
        assert_eq!(
            parse_family_type_argument(bad).unwrap_err(),
            FamilyTypeArgumentError::ControlCharacter,
            "{bad:?}"
        );
    }
    assert!(FamilyTypeArgumentError::FieldCount(2)
        .to_string()
        .contains("got 2"));
    assert!(FamilyTypeArgumentError::UnclosedQuote
        .to_string()
        .contains("unterminated"));
}

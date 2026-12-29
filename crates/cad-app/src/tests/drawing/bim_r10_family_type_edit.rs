//! Round-10 BIM family type editing: `FAMILYTYPEEDIT`.
//!
//! These contracts cover the four-field quoted grammar, exact stored
//! family/type/parameter matching (first id wins on duplicates), parameter
//! lookup order, the whole-table write as one revision / one undo step with
//! undo/redo replay, the same-value no-op, every refusal with zero writes, and
//! the snapshot round trip. The document's BIM family status projection
//! (`cad_status.bimFamilies`) is derived from the same definition table in
//! `cad-ui-core`; the layer boundary keeps that assertion in the ui-core
//! command/status tests.
//!
//! Wiring note: this file is declared from `tests/drawing/mod.rs` by the
//! registration change, and reaches `parse_family_type_edit_argument` through
//! `crate::app_arch::family_type_edit`, so `app_arch.rs` must declare
//! `pub(crate) mod family_type_edit;` (not a private `mod`).

use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::app_arch::family_type_edit::{
    parse_family_type_edit_argument, FamilyTypeEditArgumentError,
};
use cad_db::{
    BimDefinition, BimDefinitions, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};

const TYPE_A_ID: &str = "type:rvt-family:Family A:Type A";
const TYPE_B_ID: &str = "type:rvt-family:Family A:Type B";
const OTHER_FAMILY_TYPE_A_ID: &str = "type:rvt-family:Family B:Type A";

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

fn family_definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    definitions
        .insert(BimDefinition::Type {
            id: TYPE_A_ID.into(),
            name: "Type A".into(),
            class: Some("FamilyType".into()),
            category: Some("Doors".into()),
            psets: vec![
                pset(
                    "Family",
                    vec![
                        text("Name", "Family A"),
                        text("Categories", "Doors"),
                        text("OmniClass", "23.40.20.14.17"),
                        text("Taxonomies", "UniFormat: Doors"),
                    ],
                ),
                pset(
                    "Revit Type Parameters",
                    vec![
                        text("Width", "800.00"),
                        text("Height", "2100.00"),
                        text("Nominal Width", "800.00"),
                    ],
                ),
                pset(
                    "Revit Type Parameter Metadata",
                    vec![
                        text("Width.displayName", "Width (mm)"),
                        text("Width.typeOfParameter", "Length"),
                    ],
                ),
                pset(
                    "Identity Data",
                    vec![text("Description", "Original"), text("Width", "shadow")],
                ),
            ],
            source: rvt_source("Family A:Type A"),
            evidence: BimEvidence::Declared,
        })
        .expect("Type A");
    definitions
        .insert(BimDefinition::Type {
            id: TYPE_B_ID.into(),
            name: "Type B".into(),
            class: Some("FamilyType".into()),
            category: Some("Doors".into()),
            psets: vec![
                pset("Family", vec![text("Name", "Family A")]),
                pset("Revit Type Parameters", vec![text("Width", "900.00")]),
                pset("Identity Data", vec![text("Mark", "A-1")]),
            ],
            source: rvt_source("Family A:Type B"),
            evidence: BimEvidence::Declared,
        })
        .expect("Type B");
    definitions
        .insert(BimDefinition::Type {
            id: OTHER_FAMILY_TYPE_A_ID.into(),
            name: "Type A".into(),
            class: Some("FamilyType".into()),
            category: Some("Windows".into()),
            psets: vec![
                pset("Family", vec![text("Name", "Family B")]),
                pset("Revit Type Parameters", vec![text("Width", "100.00")]),
            ],
            source: rvt_source("Family B:Type A"),
            evidence: BimEvidence::Declared,
        })
        .expect("other family Type A");
    definitions
}

fn fixture_with(definitions: BimDefinitions) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_bim_definitions(definitions).unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn fixture() -> (Application, SessionState) {
    fixture_with(family_definitions())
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

fn edit_command(family: &str, type_name: &str, parameter: &str, value: &str) -> Command {
    make_command(
        CommandId::FamilyTypeEdit,
        CommandPayload::Architecture(ArchCommand::FamilyTypeEdit(FamilyTypeEditInput {
            family: family.to_string(),
            type_name: type_name.to_string(),
            parameter: parameter.to_string(),
            value: value.to_string(),
        })),
    )
}

fn edit(
    app: &mut Application,
    session: &mut SessionState,
    family: &str,
    type_name: &str,
    parameter: &str,
    value: &str,
) -> CadResult<CommandOutcome> {
    app.family_type_edit(session, &edit_command(family, type_name, parameter, value))
}

fn stored_definitions(app: &Application) -> &BimDefinitions {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .bim_definitions()
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn text_value<'a>(
    app: &'a Application,
    id: &str,
    set: &str,
    name: &str,
) -> Option<&'a BimValue> {
    let BimDefinition::Type { psets, .. } = stored_definitions(app).get(id)? else {
        return None;
    };
    psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .map(|property| &property.value)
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

fn snapshot(app: &Application) -> cad_db::DocumentSnapshot {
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
fn familytypeedit_updates_one_parameter_with_one_revision_and_undo_redo() {
    let (mut app, mut session) = fixture();
    let before_table = stored_definitions(&app).clone();
    let before_type_b = before_table.get(TYPE_B_ID).cloned().expect("Type B");
    let before_other = before_table
        .get(OTHER_FAMILY_TYPE_A_ID)
        .cloned()
        .expect("other family Type A");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = edit(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "Width",
        "12.5",
    )
    .expect("edit");
    assert!(
        outcome.changes.is_some(),
        "a real edit reports its change set"
    );
    assert!(outcome.objects.is_empty());
    let message = diagnostic_message(&outcome, "familytypeedit.applied");
    for fragment in ["Family A", "Type A", "Width", "800.00", "12.5", "->"] {
        assert!(message.contains(fragment), "{message}");
    }
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Width"),
        Some(&BimValue::Text("12.5".into()))
    );
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Height"),
        Some(&BimValue::Text("2100.00".into()))
    );
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Nominal Width"),
        Some(&BimValue::Text("800.00".into()))
    );
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Identity Data", "Description"),
        Some(&BimValue::Text("Original".into()))
    );
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Identity Data", "Width"),
        Some(&BimValue::Text("shadow".into())),
        "the fallback pset is not touched when the preferred pset matched"
    );
    assert_eq!(
        text_value(
            &app,
            TYPE_A_ID,
            "Revit Type Parameter Metadata",
            "Width.displayName"
        ),
        Some(&BimValue::Text("Width (mm)".into()))
    );
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Family", "Name"),
        Some(&BimValue::Text("Family A".into()))
    );
    assert_eq!(
        stored_definitions(&app).get(TYPE_B_ID),
        Some(&before_type_b),
        "another type row is untouched"
    );
    assert_eq!(
        stored_definitions(&app).get(OTHER_FAMILY_TYPE_A_ID),
        Some(&before_other),
        "another family's same-named type is untouched"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    let after_table = stored_definitions(&app).clone();

    app.execute(
        &mut session,
        make_command(CommandId::Undo, CommandPayload::None),
    )
    .expect("undo");
    assert_eq!(stored_definitions(&app), &before_table);
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Width"),
        Some(&BimValue::Text("800.00".into()))
    );

    app.execute(
        &mut session,
        make_command(CommandId::Redo, CommandPayload::None),
    )
    .expect("redo");
    assert_eq!(stored_definitions(&app), &after_table);
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Width"),
        Some(&BimValue::Text("12.5".into()))
    );
}

#[test]
fn familytypeedit_same_value_is_a_noop_without_revision_or_history() {
    let (mut app, mut session) = fixture();
    let before_table = stored_definitions(&app).clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = edit(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "Width",
        "800.00",
    )
    .expect("no-op");
    assert!(outcome.changes.is_none());
    let message = diagnostic_message(&outcome, "familytypeedit.applied");
    assert!(message.contains("nothing written"), "{message}");
    assert!(message.contains("800.00"), "{message}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(stored_definitions(&app), &before_table);

    // After a real edit, repeating the same value is a no-op too.
    edit(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "Width",
        "12.5",
    )
    .expect("edit");
    let after_revision = revision(&app);
    let after_undo = undo_depth(&app);
    let after_table = stored_definitions(&app).clone();
    let outcome = edit(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "Width",
        "12.5",
    )
    .expect("no-op");
    assert!(outcome.changes.is_none());
    assert!(diagnostic_message(&outcome, "familytypeedit.applied").contains("nothing written"));
    assert_eq!(revision(&app), after_revision);
    assert_eq!(undo_depth(&app), after_undo);
    assert_eq!(stored_definitions(&app), &after_table);
}

#[test]
fn familytypeedit_accepts_quoted_fields_with_spaces_and_an_empty_quoted_value() {
    let (mut app, mut session) = fixture();
    let input = parse_family_type_edit_argument(r#""Family A" "Type A" "Nominal Width" "12.5 mm""#)
        .expect("quoted fields parse");
    let request = make_command(
        CommandId::FamilyTypeEdit,
        CommandPayload::Architecture(ArchCommand::FamilyTypeEdit(input)),
    );
    let outcome = app
        .family_type_edit(&mut session, &request)
        .expect("quoted edit");
    assert!(outcome.changes.is_some());
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Nominal Width"),
        Some(&BimValue::Text("12.5 mm".into()))
    );

    // An empty quoted value is allowed and writes `Text("")`.
    let input = parse_family_type_edit_argument("\"Family A\" \"Type A\" \"Width\" \"\"")
        .expect("empty quoted value parses");
    assert_eq!(input.value, "");
    let before_revision = revision(&app);
    let request = make_command(
        CommandId::FamilyTypeEdit,
        CommandPayload::Architecture(ArchCommand::FamilyTypeEdit(input)),
    );
    let outcome = app
        .family_type_edit(&mut session, &request)
        .expect("empty value edits");
    assert!(outcome.changes.is_some());
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Width"),
        Some(&BimValue::Text(String::new()))
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
}

#[test]
fn familytypeedit_prefers_revit_type_parameters_and_falls_back_to_other_psets() {
    let (mut app, mut session) = fixture();
    // `Width` exists in both sets on Type A; the preferred set wins and the
    // other set's same-named property stays untouched.
    edit(&mut app, &mut session, "Family A", "Type A", "Width", "600").expect("edit preferred");
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Revit Type Parameters", "Width"),
        Some(&BimValue::Text("600".into()))
    );
    assert_eq!(
        text_value(&app, TYPE_A_ID, "Identity Data", "Width"),
        Some(&BimValue::Text("shadow".into()))
    );

    // `Mark` exists only in `Identity Data` on Type B; the fallback finds it.
    edit(&mut app, &mut session, "Family A", "Type B", "Mark", "B-2").expect("edit fallback");
    assert_eq!(
        text_value(&app, TYPE_B_ID, "Identity Data", "Mark"),
        Some(&BimValue::Text("B-2".into()))
    );

    // `Family/Name` and metadata are not editable parameter targets.
    let before_table = stored_definitions(&app).clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    for parameter in ["Name", "Width.displayName"] {
        let error = edit(&mut app, &mut session, "Family A", "Type A", parameter, "X")
            .expect_err("not a type parameter");
        assert!(
            error
                .to_string()
                .contains("familytypeedit.parameter_not_found"),
            "{parameter}: {error}"
        );
    }
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(stored_definitions(&app), &before_table);
}

#[test]
fn familytypeedit_refuses_unknown_family_type_and_parameter_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before_table = stored_definitions(&app).clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let cases = [
        ("Family Z", "Type A", "Width", "familytypeedit.not_found"),
        ("Family A", "Type Z", "Width", "familytypeedit.not_found"),
        ("Family B", "Type B", "Width", "familytypeedit.not_found"),
        (
            "Family A",
            "Type A",
            "Depth",
            "familytypeedit.parameter_not_found",
        ),
        (
            "Family A",
            "Type A",
            "width",
            "familytypeedit.parameter_not_found",
        ),
        ("family A", "Type A", "Width", "familytypeedit.not_found"),
    ];
    for (family, type_name, parameter, marker) in cases {
        let error =
            edit(&mut app, &mut session, family, type_name, parameter, "1").expect_err("refused");
        assert!(
            error.to_string().contains(marker),
            "{family:?}/{type_name:?}/{parameter:?}: {error}"
        );
    }
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(stored_definitions(&app), &before_table);
}

#[test]
fn familytypeedit_refuses_invalid_fields_and_bad_payloads_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before_table = stored_definitions(&app).clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let cases = [
        ("", "Type A", "Width", "12.5", "familytypeedit.family"),
        ("   ", "Type A", "Width", "12.5", "familytypeedit.family"),
        ("Family A", "", "Width", "12.5", "familytypeedit.type"),
        ("Family A", "   ", "Width", "12.5", "familytypeedit.type"),
        ("Family A", "Type A", "", "12.5", "familytypeedit.parameter"),
        (
            "Family A",
            "Type A",
            "   ",
            "12.5",
            "familytypeedit.parameter",
        ),
        (
            "Family\nA",
            "Type A",
            "Width",
            "12.5",
            "familytypeedit.family",
        ),
        (
            "Family A",
            "Type\u{0}A",
            "Width",
            "12.5",
            "familytypeedit.type",
        ),
        (
            "Family A",
            "Type A",
            "Wid\u{7f}th",
            "12.5",
            "familytypeedit.parameter",
        ),
        (
            "Family A",
            "Type A",
            "Width",
            "12\n5",
            "familytypeedit.value",
        ),
        (
            "Family A",
            "Type A",
            "Width",
            "12\u{0}5",
            "familytypeedit.value",
        ),
    ];
    for (family, type_name, parameter, value, marker) in cases {
        let error = edit(&mut app, &mut session, family, type_name, parameter, value)
            .expect_err("invalid field");
        assert!(
            error.to_string().contains(marker),
            "{family:?}/{type_name:?}/{parameter:?}/{value:?}: {error}"
        );
    }
    let error = app
        .family_type_edit(
            &mut session,
            &make_command(CommandId::FamilyTypeEdit, CommandPayload::None),
        )
        .expect_err("missing payload");
    assert!(
        error.to_string().contains("familytypeedit.payload"),
        "{error}"
    );
    let error = app
        .family_type_edit(
            &mut session,
            &make_command(
                CommandId::FamilyTypeEdit,
                CommandPayload::Architecture(ArchCommand::Sync),
            ),
        )
        .expect_err("wrong architecture payload");
    assert!(
        error.to_string().contains("familytypeedit.payload"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(stored_definitions(&app), &before_table);
}

#[test]
fn familytypeedit_selects_the_first_matching_type_by_id_deterministically() {
    let duplicate = |id: &str, type_name: &str, width: &str| BimDefinition::Type {
        id: id.into(),
        name: type_name.into(),
        class: Some("FamilyType".into()),
        category: Some("Doors".into()),
        psets: vec![
            pset("Family", vec![text("Name", "Family A")]),
            pset("Revit Type Parameters", vec![text("Width", width)]),
        ],
        source: rvt_source("Family A:Type A"),
        evidence: BimEvidence::Declared,
    };
    let mut definitions = BimDefinitions::new();
    definitions
        .insert(duplicate("type:z:Family A:Type A", "Type A", "222"))
        .unwrap();
    definitions
        .insert(duplicate("type:a:Family A:Type A", "Type A", "111"))
        .unwrap();
    definitions
        .insert(duplicate("type:m:Family A:type a", "type a", "333"))
        .unwrap();
    let (mut app, mut session) = fixture_with(definitions);
    edit(&mut app, &mut session, "Family A", "Type A", "Width", "999").expect("first match");
    assert_eq!(
        text_value(
            &app,
            "type:a:Family A:Type A",
            "Revit Type Parameters",
            "Width"
        ),
        Some(&BimValue::Text("999".into()))
    );
    assert_eq!(
        text_value(
            &app,
            "type:z:Family A:Type A",
            "Revit Type Parameters",
            "Width"
        ),
        Some(&BimValue::Text("222".into()))
    );
    assert_eq!(
        text_value(
            &app,
            "type:m:Family A:type a",
            "Revit Type Parameters",
            "Width"
        ),
        Some(&BimValue::Text("333".into()))
    );
    // A second edit deterministically selects the same lowest-id row.
    edit(&mut app, &mut session, "Family A", "Type A", "Width", "888").expect("same row");
    assert_eq!(
        text_value(
            &app,
            "type:a:Family A:Type A",
            "Revit Type Parameters",
            "Width"
        ),
        Some(&BimValue::Text("888".into()))
    );
    assert_eq!(
        text_value(
            &app,
            "type:z:Family A:Type A",
            "Revit Type Parameters",
            "Width"
        ),
        Some(&BimValue::Text("222".into()))
    );
}

#[test]
fn familytypeedit_value_survives_a_snapshot_round_trip() {
    let (mut app, mut session) = fixture();
    edit(
        &mut app,
        &mut session,
        "Family A",
        "Type A",
        "Width",
        "12.5 mm",
    )
    .expect("edit");
    let snapshot = snapshot(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("decode snapshot");
    assert_eq!(reopened.bim_definitions(), stored_definitions(&app));
    let BimDefinition::Type { psets, .. } = reopened
        .bim_definitions()
        .get(TYPE_A_ID)
        .expect("Type A in reopened document")
    else {
        panic!("Type A is a Type row");
    };
    let value = psets
        .iter()
        .find(|set| set.name == "Revit Type Parameters")
        .and_then(|set| {
            set.properties
                .iter()
                .find(|property| property.name == "Width")
        })
        .map(|property| &property.value);
    assert_eq!(value, Some(&BimValue::Text("12.5 mm".into())));
}

#[test]
fn family_type_edit_argument_grammar_quotes_escapes_and_whitespace() {
    let parsed =
        parse_family_type_edit_argument("FamilyA TypeA Width 12.5").expect("unquoted four fields");
    assert_eq!(parsed.family, "FamilyA");
    assert_eq!(parsed.type_name, "TypeA");
    assert_eq!(parsed.parameter, "Width");
    assert_eq!(parsed.value, "12.5");

    let parsed =
        parse_family_type_edit_argument("  \"Family A\"   \"Type A\"    Width    \"12.5 mm\"  ")
            .expect("quoted fields and extra whitespace");
    assert_eq!(parsed.family, "Family A");
    assert_eq!(parsed.type_name, "Type A");
    assert_eq!(parsed.parameter, "Width");
    assert_eq!(parsed.value, "12.5 mm");

    let parsed = parse_family_type_edit_argument("\"Family A\" \"Type A\" \"Width\" \"\"")
        .expect("empty quoted value");
    assert_eq!(parsed.value, "");

    let parsed = parse_family_type_edit_argument("\"\" \"\" \"Width\" \"1\"")
        .expect("empty quoted fields parse; the application rejects them");
    assert_eq!(parsed.family, "");
    assert_eq!(parsed.type_name, "");
    assert_eq!(parsed.parameter, "Width");
    assert_eq!(parsed.value, "1");

    let parsed = parse_family_type_edit_argument(r#""Fam\"ily\\" "Type A" "Width" "1\"2""#)
        .expect("quoted escapes");
    assert_eq!(parsed.family, "Fam\"ily\\");
    assert_eq!(parsed.type_name, "Type A");
    assert_eq!(parsed.parameter, "Width");
    assert_eq!(parsed.value, "1\"2");

    let parsed = parse_family_type_edit_argument(r#""A\nB" TypeA Width 1"#)
        .expect("unknown backslash stays literal");
    assert_eq!(parsed.family, r"A\nB");

    let parsed = parse_family_type_edit_argument(r#"Fam"ily TypeA Width 1"#)
        .expect("a quote inside an unquoted token is literal");
    assert_eq!(parsed.family, "Fam\"ily");
}

#[test]
fn family_type_edit_argument_rejects_missing_extra_unclosed_and_control_input() {
    let error = parse_family_type_edit_argument("")
        .err()
        .expect("empty argument is refused");
    assert_eq!(error, FamilyTypeEditArgumentError::Empty);
    let error = parse_family_type_edit_argument("   ")
        .err()
        .expect("blank argument is refused");
    assert_eq!(error, FamilyTypeEditArgumentError::Empty);

    for bad in ["FamilyA TypeA Width", "FamilyA TypeA", "FamilyA"] {
        let error = parse_family_type_edit_argument(bad)
            .err()
            .expect("too few fields");
        assert_eq!(
            error,
            FamilyTypeEditArgumentError::FieldCount(bad.split_whitespace().count())
        );
    }

    let error = parse_family_type_edit_argument("FamilyA TypeA Width 1 extra")
        .err()
        .expect("extra field");
    assert_eq!(error, FamilyTypeEditArgumentError::FieldCount(5));
    let error = parse_family_type_edit_argument("Family A TypeA Width 1")
        .err()
        .expect("unquoted whitespace splits fields");
    assert_eq!(error, FamilyTypeEditArgumentError::FieldCount(5));

    let error = parse_family_type_edit_argument(r#""Family A" "Type A" "Width" "12.5"#)
        .err()
        .expect("unclosed quote");
    assert_eq!(error, FamilyTypeEditArgumentError::UnclosedQuote);
    let error = parse_family_type_edit_argument(r#""Family A"x "Type A" "Width" "12.5""#)
        .err()
        .expect("characters after closing quote");
    assert_eq!(error, FamilyTypeEditArgumentError::TrailingCharacters);

    for bad in [
        "FamilyA TypeA Width 1\u{0}",
        "FamilyA TypeA Width \"1\n2\"",
        "FamilyA\tTypeA Width 1",
    ] {
        let error = parse_family_type_edit_argument(bad)
            .err()
            .expect("raw control character");
        assert_eq!(
            error,
            FamilyTypeEditArgumentError::ControlCharacter,
            "{bad:?}"
        );
    }

    assert!(FamilyTypeEditArgumentError::FieldCount(3)
        .to_string()
        .contains("got 3"));
    assert!(FamilyTypeEditArgumentError::UnclosedQuote
        .to_string()
        .contains("unterminated"));
}

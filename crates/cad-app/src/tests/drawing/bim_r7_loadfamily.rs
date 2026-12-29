//! Round-7 BIM family loader: `LOADFAMILY` / `LOADFAMILYTYPE`.
//!
//! The command layer parses one `.rfa`/`.rft` file with the connector's
//! `read_family_bytes` (PartAtom metadata), maps the named family types with
//! the same `RvtSemantics::from_family` mapping the RVT importer uses, and
//! merges those rows into the document's `BimDefinitions` table as one revision
//! / one undo step. These contracts cover the metadata schema, deterministic
//! ids, added/updated/skipped counts, the single-type selector, every refusal
//! with zero writes/revision/undo, undo/redo restore, and the synthetic CFB
//! fixture's full parse path.

#![cfg(feature = "formats-rvt")]

use super::bim_r1_foundation::undo_depth;
use super::*;
use cad_connector_rvt::{FamilyMetadata, FamilyParameter, FamilyTaxonomy, FamilyType};
use cad_db::{
    BimDefinition, BimDefinitionKind, BimEvidence, BimSource, BimValue, DrawingDatabaseBuilder,
    Layer,
};
use std::sync::Arc;

fn empty_fixture() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn sample_metadata() -> FamilyMetadata {
    FamilyMetadata {
        name: "Family A".into(),
        id: Some("family-guid-1".into()),
        updated: Some("2026-01-01T00:00:00Z".into()),
        categories: vec!["Doors".into()],
        taxonomies: vec![FamilyTaxonomy {
            term: "UniFormat".into(),
            label: "Doors".into(),
        }],
        omniclass: Some("23.40.20.14.17".into()),
        types: vec![
            FamilyType {
                name: "Type A".into(),
                parameters: vec![FamilyParameter {
                    name: "Width".into(),
                    display_name: Some("Width (mm)".into()),
                    kind: Some("system".into()),
                    type_of_parameter: Some("Length".into()),
                    units: Some("mm".into()),
                    value: "800.00".into(),
                }],
            },
            FamilyType {
                name: "Type B".into(),
                parameters: Vec::new(),
            },
        ],
        skipped_unnamed_types: 1,
        skipped_unnamed_parameters: 0,
    }
}

fn fixture_command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn fixture_bytes() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/rvt/synthetic-family.rfa");
    std::fs::read(path).expect("synthetic family fixture is committed")
}

fn definitions(app: &Application) -> &cad_db::BimDefinitions {
    &app.workspace.documents[&DocumentId(1)]
        .drawing
        .bim_definitions()
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn applied_message(outcome: &CommandOutcome) -> &str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "loadfamily.applied")
        .unwrap_or_else(|| panic!("missing loadfamily.applied: {:?}", outcome.diagnostics))
        .message
        .as_str()
}

fn type_row<'a>(app: &'a Application, id: &str) -> &'a cad_db::BimDefinition {
    definitions(app)
        .get(id)
        .unwrap_or_else(|| panic!("definition {id} is stored"))
}

fn text_value<'a>(
    psets: &'a [cad_db::BimPropertySet],
    set: &str,
    name: &str,
) -> Option<&'a BimValue> {
    psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .map(|property| &property.value)
}

#[test]
fn loadfamily_merges_all_named_types_with_deterministic_ids_and_schema() {
    let (mut app, _session) = empty_fixture();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let metadata = sample_metadata();
    let outcome = app
        .apply_family_metadata(DocumentId(1), &metadata, None, "/tmp/Family A.rfa")
        .expect("load family");
    let message = applied_message(&outcome);
    assert!(message.contains("Family A"), "{message}");
    assert!(message.contains("2 added"), "{message}");
    assert!(message.contains("0 updated"), "{message}");
    assert!(message.contains("1 skipped"), "{message}");
    assert!(message.contains("Type A, Type B"), "{message}");
    assert!(
        outcome.changes.is_some(),
        "the write reports its change set"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(definitions(&app).len(), 2);

    let id = "type:rvt-family:Family A:Type A";
    match type_row(&app, id) {
        BimDefinition::Type {
            name,
            class,
            category,
            psets,
            source,
            evidence,
            ..
        } => {
            assert_eq!(name, "Type A");
            assert_eq!(class.as_deref(), Some("FamilyType"));
            assert_eq!(category.as_deref(), Some("Doors"));
            assert_eq!(
                source,
                &BimSource {
                    connector: "rvt".into(),
                    document_id: None,
                    id: Some("Family A:Type A".into()),
                    native_id: None,
                }
            );
            assert_eq!(evidence, &BimEvidence::Declared);
            assert_eq!(
                text_value(psets, "Family", "Name"),
                Some(&BimValue::Text("Family A".into()))
            );
            assert_eq!(
                text_value(psets, "Family", "Categories"),
                Some(&BimValue::Text("Doors".into()))
            );
            assert_eq!(
                text_value(psets, "Family", "OmniClass"),
                Some(&BimValue::Text("23.40.20.14.17".into()))
            );
            assert_eq!(
                text_value(psets, "Family", "Taxonomies"),
                Some(&BimValue::Text("UniFormat: Doors".into()))
            );
            assert_eq!(
                text_value(psets, "Revit Type Parameters", "Width"),
                Some(&BimValue::Text("800.00".into()))
            );
            let metadata_set = psets
                .iter()
                .find(|set| set.name == "Revit Type Parameter Metadata")
                .expect("parameter metadata pset");
            let metadata_value = |name: &str| {
                metadata_set
                    .properties
                    .iter()
                    .find(|property| property.name == name)
                    .map(|property| &property.value)
            };
            assert_eq!(
                metadata_value("Width.displayName"),
                Some(&BimValue::Text("Width (mm)".into()))
            );
            assert_eq!(
                metadata_value("Width.typeOfParameter"),
                Some(&BimValue::Text("Length".into()))
            );
            assert_eq!(
                metadata_value("Width.units"),
                Some(&BimValue::Text("mm".into()))
            );
            assert_eq!(
                metadata_value("Width.kind"),
                Some(&BimValue::Text("system".into()))
            );
        }
        other => panic!("expected a type row, got {other:?}"),
    }
    assert!(matches!(
        type_row(&app, "type:rvt-family:Family A:Type B"),
        BimDefinition::Type { name, .. } if name.as_str() == "Type B"
    ));
    assert_eq!(
        type_row(&app, "type:rvt-family:Family A:Type B").kind(),
        BimDefinitionKind::Type
    );
}

#[test]
fn loadfamily_is_idempotent_and_updates_an_existing_row_in_place() {
    let (mut app, _session) = empty_fixture();
    let metadata = sample_metadata();
    app.apply_family_metadata(DocumentId(1), &metadata, None, "/tmp/Family A.rfa")
        .expect("first load");
    let revision_after_first = revision(&app);
    let undo_after_first = undo_depth(&app);

    // The same family metadata again changes nothing: no revision, no undo, no
    // change set, and `skipped` counts the two identical rows plus the unnamed
    // type the reader skipped.
    let outcome = app
        .apply_family_metadata(DocumentId(1), &metadata, None, "/tmp/Family A.rfa")
        .expect("idempotent load");
    let message = applied_message(&outcome);
    assert!(message.contains("0 added"), "{message}");
    assert!(message.contains("0 updated"), "{message}");
    assert!(message.contains("3 skipped"), "{message}");
    assert!(message.contains("no document change"), "{message}");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), revision_after_first);
    assert_eq!(undo_depth(&app), undo_after_first);

    // A changed parameter value updates the existing deterministic id; Type B
    // stays identical and is skipped.
    let mut changed = metadata.clone();
    changed.types[0].parameters[0].value = "900.00".into();
    let outcome = app
        .apply_family_metadata(DocumentId(1), &changed, None, "/tmp/Family A.rfa")
        .expect("update load");
    let message = applied_message(&outcome);
    assert!(message.contains("0 added"), "{message}");
    assert!(message.contains("1 updated"), "{message}");
    assert!(message.contains("2 skipped"), "{message}");
    assert_eq!(revision(&app), Revision(revision_after_first.0 + 1));
    assert_eq!(undo_depth(&app), undo_after_first + 1);
    match type_row(&app, "type:rvt-family:Family A:Type A") {
        BimDefinition::Type { psets, .. } => assert_eq!(
            text_value(psets, "Revit Type Parameters", "Width"),
            Some(&BimValue::Text("900.00".into()))
        ),
        other => panic!("expected a type row, got {other:?}"),
    }
}

#[test]
fn loadfamilytype_writes_only_the_exact_named_type_and_refuses_missing_or_empty() {
    let (mut app, _session) = empty_fixture();
    let metadata = sample_metadata();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let outcome = app
        .apply_family_metadata(
            DocumentId(1),
            &metadata,
            Some("  Type B  "),
            "/tmp/Family A.rfa",
        )
        .expect("load one type");
    let message = applied_message(&outcome);
    assert!(message.contains("LOADFAMILYTYPE"), "{message}");
    assert!(message.contains("1 added"), "{message}");
    assert!(message.contains("[Type B]"), "{message}");
    assert_eq!(definitions(&app).len(), 1);
    assert!(definitions(&app)
        .get("type:rvt-family:Family A:Type B")
        .is_some());
    assert!(definitions(&app)
        .get("type:rvt-family:Family A:Type A")
        .is_none());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);

    let after = revision(&app);
    let undo_after = undo_depth(&app);
    let before_table = definitions(&app).clone();
    let error = app
        .apply_family_metadata(
            DocumentId(1),
            &metadata,
            Some("Type C"),
            "/tmp/Family A.rfa",
        )
        .expect_err("missing type");
    assert!(
        error.to_string().contains("loadfamily.type_missing"),
        "{error}"
    );
    assert_eq!(revision(&app), after);
    assert_eq!(undo_depth(&app), undo_after);
    assert_eq!(definitions(&app), &before_table);

    let mut empty = metadata.clone();
    empty.types.clear();
    let error = app
        .apply_family_metadata(DocumentId(1), &empty, None, "/tmp/Family A.rfa")
        .expect_err("empty family");
    assert!(error.to_string().contains("loadfamily.empty"), "{error}");
    assert_eq!(revision(&app), after);
    assert_eq!(undo_depth(&app), undo_after);
    assert_eq!(definitions(&app), &before_table);
}

#[test]
fn loadfamily_undo_and_redo_restore_the_definition_table_in_one_step() {
    let (mut app, mut session) = empty_fixture();
    let metadata = sample_metadata();
    app.apply_family_metadata(DocumentId(1), &metadata, None, "/tmp/Family A.rfa")
        .expect("load family");
    let loaded = definitions(&app).clone();
    assert_eq!(loaded.len(), 2);

    app.execute(
        &mut session,
        fixture_command(CommandId::Undo, CommandPayload::None),
    )
    .expect("undo");
    assert!(definitions(&app).is_empty(), "undo removes the whole table");
    app.execute(
        &mut session,
        fixture_command(CommandId::Redo, CommandPayload::None),
    )
    .expect("redo");
    assert_eq!(definitions(&app), &loaded, "redo restores the whole table");
}

#[test]
fn loadfamily_command_parses_the_committed_synthetic_cfb_fixture() {
    let (mut app, mut session) = empty_fixture();
    let bytes = fixture_bytes();
    let outcome = app
        .execute(
            &mut session,
            fixture_command(
                CommandId::Extended(ExtendedCommandId::LoadFamily),
                CommandPayload::LoadFamily(crate::LoadFamilyCommand {
                    path: "fixtures/rvt/synthetic-family.rfa".into(),
                    bytes: bytes.clone(),
                    type_name: None,
                }),
            ),
        )
        .expect("the synthetic family parses and merges");
    let message = applied_message(&outcome);
    assert!(message.contains("Family A"), "{message}");
    assert!(message.contains("2 added"), "{message}");
    match type_row(&app, "type:rvt-family:Family A:Type A") {
        BimDefinition::Type {
            category, psets, ..
        } => {
            assert_eq!(category.as_deref(), Some("Doors"));
            assert_eq!(
                text_value(psets, "Revit Type Parameters", "W"),
                Some(&BimValue::Text("800.00".into()))
            );
        }
        other => panic!("expected a type row, got {other:?}"),
    }
    assert!(definitions(&app)
        .get("type:rvt-family:Family A:Type B")
        .is_some());

    // The single-type form keeps only the selected type.
    let outcome = app
        .execute(
            &mut session,
            fixture_command(
                CommandId::Extended(ExtendedCommandId::LoadFamilyType),
                CommandPayload::LoadFamily(crate::LoadFamilyCommand {
                    path: "fixtures/rvt/synthetic-family.rfa".into(),
                    bytes,
                    type_name: Some("Type B".into()),
                }),
            ),
        )
        .expect("the single-type command is idempotent for Type B");
    let message = applied_message(&outcome);
    assert!(message.contains("0 added"), "{message}");
    assert!(message.contains("1 skipped"), "{message}");
    assert_eq!(definitions(&app).len(), 2);
}

#[test]
fn loadfamily_command_refuses_bad_bytes_and_a_missing_payload_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_table = definitions(&app).clone();

    let error = app
        .execute(
            &mut session,
            fixture_command(
                CommandId::Extended(ExtendedCommandId::LoadFamily),
                CommandPayload::LoadFamily(crate::LoadFamilyCommand {
                    path: "bad.rfa".into(),
                    bytes: b"not an OLE compound file".to_vec(),
                    type_name: None,
                }),
            ),
        )
        .expect_err("bad family bytes");
    assert!(error.to_string().contains("loadfamily.parse"), "{error}");
    let error = app
        .execute(
            &mut session,
            fixture_command(
                CommandId::Extended(ExtendedCommandId::LoadFamily),
                CommandPayload::None,
            ),
        )
        .expect_err("missing payload");
    assert!(error.to_string().contains("loadfamily.payload"), "{error}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(definitions(&app), &before_table);
}

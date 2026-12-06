//! `ATTIN` import payload contracts (ADR-0055 file lane).
//!
//! The session has already parsed the CSV; these tests drive the command layer
//! directly, pinning the two promises it makes:
//!
//! * every row is validated against the drawing **before** any row is written;
//! * a successful multi-reference import is one transaction and one undo step.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::BlockId;

fn import_row(block: &str, entity: u128, tag: &str, value: &str) -> AttributeImportRow {
    AttributeImportRow {
        block: block.into(),
        entity,
        tag: tag.into(),
        value: value.into(),
    }
}

fn import_payload(rows: Vec<AttributeImportRow>) -> AttributeCommand {
    AttributeCommand::Import(AttributeImportCommand { rows })
}

fn definitions() -> Vec<(&'static str, &'static str, AttributeFlags, u32)> {
    vec![
        ("ROOM", "A", AttributeFlags::default(), 0),
        ("FLOOR", "A", AttributeFlags::default(), 1),
    ]
}

fn two_inserts() -> Vec<Vec<AttributeValue>> {
    vec![
        vec![
            attribute_value("ROOM", "A1", AttributeFlags::default()),
            attribute_value("FLOOR", "1", AttributeFlags::default()),
        ],
        vec![
            attribute_value("ROOM", "B1", AttributeFlags::default()),
            attribute_value("FLOOR", "2", AttributeFlags::default()),
        ],
    ]
}

#[test]
fn attin_imports_multiple_values_across_two_inserts_in_one_undo_step() {
    let (mut app, mut session) = application_with_attributes(&definitions(), &two_inserts());
    let (first, second) = {
        let model = drawing(&app).model_space();
        (model[0].id, model[1].id)
    };
    let before = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::Attribute(import_payload(vec![
            import_row("TITLE", first.0, "ROOM", "C1"),
            import_row("TITLE", first.0, "FLOOR", "7"),
            import_row("TITLE", second.0, "ROOM", "C2"),
            import_row("TITLE", second.0, "FLOOR", "8"),
        ])),
    )
    .expect("the import writes");

    assert_eq!(revision_of(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some(), "one ChangeSet");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    assert_eq!(
        tags_and_values(drawing(&app), first),
        vec![("ROOM".into(), "C1".into()), ("FLOOR".into(), "7".into())]
    );
    assert_eq!(
        tags_and_values(drawing(&app), second),
        vec![("ROOM".into(), "C2".into()), ("FLOOR".into(), "8".into())]
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        tags_and_values(drawing(&app), first),
        vec![("ROOM".into(), "A1".into()), ("FLOOR".into(), "1".into())],
        "one undo restores both references"
    );
    assert_eq!(
        tags_and_values(drawing(&app), second),
        vec![("ROOM".into(), "B1".into()), ("FLOOR".into(), "2".into())]
    );
}

#[test]
fn attin_refuses_an_unknown_entity_or_tag_without_writing() {
    let (mut app, mut session) = application_with_attributes(&definitions(), &two_inserts());
    let first = drawing(&app).model_space()[0].id;
    for (label, row, code) in [
        (
            "unknown entity",
            import_row("TITLE", 999_999, "ROOM", "Z"),
            "attin.unknown_entity",
        ),
        (
            "unknown tag",
            import_row("TITLE", first.0, "MISSING", "Z"),
            "attin.unknown_tag",
        ),
        (
            "block mismatch",
            import_row("OTHER", first.0, "ROOM", "Z"),
            "attin.block_mismatch",
        ),
    ] {
        let before = revision_of(&app);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::AttIn),
            CommandPayload::Attribute(import_payload(vec![row])),
        )
        .expect_err(label);
        assert!(error.to_string().contains(code), "{label}: {error}");
        assert_eq!(revision_of(&app), before, "{label} writes nothing");
        assert_eq!(
            tags_and_values(drawing(&app), first),
            vec![("ROOM".into(), "A1".into()), ("FLOOR".into(), "1".into())],
            "{label} leaves the values untouched"
        );
    }
}

#[test]
fn attin_refuses_a_non_insert_and_a_duplicate_without_writing() {
    let (mut app, mut session) = application_with_attributes(&definitions(), &two_inserts());
    let first = drawing(&app).model_space()[0].id;
    // The block's first member is a LINE, not an INSERT.
    let line = drawing(&app).block_entities(BlockId(1))[0].id;
    let before = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::Attribute(import_payload(vec![import_row(
            "TITLE", line.0, "ROOM", "Z",
        )])),
    )
    .expect_err("a LINE is not an INSERT");
    assert!(error.to_string().contains("attin.not_insert"), "{error}");
    assert_eq!(revision_of(&app), before);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::Attribute(import_payload(vec![
            import_row("TITLE", first.0, "ROOM", "Z"),
            import_row("TITLE", first.0, "room", "Y"),
        ])),
    )
    .expect_err("the duplicate tag refuses the file");
    assert!(error.to_string().contains("attin.duplicate"), "{error}");
    assert_eq!(revision_of(&app), before, "nothing was written");
    assert_eq!(
        tags_and_values(drawing(&app), first),
        vec![("ROOM".into(), "A1".into()), ("FLOOR".into(), "1".into())]
    );
}

#[test]
fn attin_with_no_rows_is_refused_and_a_viewer_cannot_import() {
    let (mut app, mut session) = application_with_attributes(&definitions(), &two_inserts());
    let before = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::Attribute(import_payload(Vec::new())),
    )
    .expect_err("no rows");
    assert!(error.to_string().contains("attin.empty"), "{error}");
    assert_eq!(revision_of(&app), before);

    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let first = drawing(&app).model_space()[0].id;
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::Attribute(import_payload(vec![import_row(
            "TITLE", first.0, "ROOM", "Z",
        )])),
    )
    .expect_err("Viewer cannot write");
    assert_eq!(error, CadError::PermissionDenied);
    assert_eq!(revision_of(&app), before);
}

#[test]
fn attin_payload_is_not_the_wave5_fallback_but_a_bare_attin_still_is() {
    let (mut app, mut session) = application_with_attributes(&definitions(), &two_inserts());
    // A bare `ATTIN` (no payload) keeps the published Wave-5 reason.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::None,
    )
    .expect_err("the bare form stays a refusal");
    assert_eq!(
        error,
        CadError::Unsupported(
            "attin.unsupported: importing attributes from an external file is not implemented"
                .to_string()
        )
    );
    // A non-import payload keeps the old "needs no payload" shape.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttIn),
        CommandPayload::Mode(AppMode::Work),
    )
    .expect_err("a stray payload is refused");
    assert!(matches!(error, CadError::InvalidInput(_)));
    assert!(error.to_string().contains("ATTIN needs no payload"));
}

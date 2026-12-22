//! Non-block `ADCINSERT` contracts (`LAYER`, `LINETYPE`, `STYLE`).
//!
//! The source DXF carries `DASHED` (dash/space), layer `WALLS` using `DASHED`,
//! layer `BROKEN` using the missing linetype `NOSUCH`, and text style `NOTES`.
//! The target starts with only layer `0`; tests cover the copied row and its
//! dependency, local linetype reuse, one revision / ChangeSet / undo step,
//! save/reopen, same-name refusal, missing dependency/source, non-block
//! `REDEFINE`, unsupported kinds and host file-source errors — all zero-write
//! on refusal.

use super::*;
use crate::{
    DesignCenterFileError, DesignCenterFileSource, DesignCenterInsertCommand, ExtendedCommandId,
};
use cad_connector_acadrust::design_center_definition::{
    DesignCenterDefinitionBundle, DesignCenterDefinitionKind,
};
use cad_connector_acadrust::design_center_insert::DesignCenterTextStyleCopy;
use cad_db::{
    DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder, Layer, LineType, LinetypePattern,
    Style, StyleAttributes, TableKind,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, LinetypeId, StyleId};
use std::path::Path;
use std::sync::Arc;

/// Source DXF with LTYPE `DASHED`, layers `0`/`WALLS`/`BROKEN`, STYLE `NOTES`.
fn source_dxf() -> Vec<u8> {
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
     0\nSECTION\n2\nTABLES\n\
     0\nTABLE\n2\nLTYPE\n5\n5\n100\nAcDbSymbolTable\n70\n1\n\
     0\nLTYPE\n5\n14\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nDASHED\n70\n0\n3\nDashed\n72\n65\n73\n2\n40\n0.75\n49\n0.5\n74\n0\n49\n-0.25\n74\n0\n\
     0\nENDTAB\n\
     0\nTABLE\n2\nLAYER\n5\n2\n100\nAcDbSymbolTable\n70\n3\n\
     0\nLAYER\n5\n10\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\n0\n70\n0\n62\n7\n6\nContinuous\n\
     0\nLAYER\n5\n11\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\nWALLS\n70\n0\n62\n1\n6\nDASHED\n\
     0\nLAYER\n5\n12\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\nBROKEN\n70\n0\n62\n3\n6\nNOSUCH\n\
     0\nENDTAB\n\
     0\nTABLE\n2\nSTYLE\n5\n3\n100\nAcDbSymbolTable\n70\n1\n\
     0\nSTYLE\n5\n13\n100\nAcDbSymbolTableRecord\n100\nAcDbTextStyleTableRecord\n2\nNOTES\n70\n0\n40\n0.0\n41\n1.0\n50\n0.0\n71\n0\n3\ntxt.shx\n4\n\n\
     0\nENDTAB\n0\nENDSEC\n\
     0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
     0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n"
        .to_string()
        .into_bytes()
}

struct MemorySource {
    bytes: Vec<u8>,
}

impl DesignCenterFileSource for MemorySource {
    fn read(
        &self,
        _path: &Path,
        max_bytes: u64,
    ) -> Result<Option<Arc<[u8]>>, DesignCenterFileError> {
        if self.bytes.len() as u64 > max_bytes {
            return Err(DesignCenterFileError::TooLarge {
                size: self.bytes.len() as u64,
                limit: max_bytes,
            });
        }
        Ok(Some(Arc::from(self.bytes.clone().into_boxed_slice())))
    }
}

fn source() -> Option<Arc<dyn DesignCenterFileSource>> {
    Some(Arc::new(MemorySource {
        bytes: source_dxf(),
    }))
}

fn source_bytes(bytes: Vec<u8>) -> Option<Arc<dyn DesignCenterFileSource>> {
    Some(Arc::new(MemorySource { bytes }))
}

fn payload(
    kind: &str,
    name: &str,
    redefine: bool,
    source: Option<Arc<dyn DesignCenterFileSource>>,
) -> CommandPayload {
    CommandPayload::DesignCenterInsert(DesignCenterInsertCommand {
        path: "/work/drawings/plan.dxf".to_string(),
        kind: kind.to_string(),
        name: name.to_string(),
        redefine,
        source,
    })
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    kind: &str,
    name: &str,
    redefine: bool,
    source: Option<Arc<dyn DesignCenterFileSource>>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::AdcInsert),
            payload(kind, name, redefine, source),
        ),
    )
}

fn set_drawing(app: &mut Application, drawing: DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

/// Target with only layer `0`: `WALLS`/`DASHED`/`NOTES` are absent.
fn target_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    set_drawing(&mut app, builder.finish().expect("valid target fixture"));
    (app, session)
}

/// Target with a local `DASHED` linetype whose pattern differs from the source.
fn target_app_with_linetype() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_linetype(LineType {
            id: LinetypeId(5),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([2.0, -2.0]),
            complex: false,
        })
        .unwrap();
    set_drawing(&mut app, builder.finish().expect("valid target fixture"));
    (app, session)
}

/// Target with a local `NOTES` text style (old font token).
fn target_app_with_style() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(7),
            name: "NOTES".into(),
            resource_keys: vec!["old.shx".into()],
        })
        .unwrap();
    set_drawing(&mut app, builder.finish().expect("valid target fixture"));
    (app, session)
}

fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    db_of(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn snapshot_of(app: &Application) -> DocumentSnapshot {
    let document = &app.workspace.documents[&DocumentId(1)];
    document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot")
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|row| row.code == code)
}

fn refusal_message(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(reason) => reason.clone(),
        other => format!("{other}"),
    }
}

#[test]
fn adcinsert_layer_copies_the_layer_and_missing_linetype_in_one_undo() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let outcome =
        run(&mut app, &mut session, "LAYER", "WALLS", false, source()).expect("copy WALLS");
    assert_eq!(
        revision(&app).0,
        before_revision.0 + 1,
        "one revision for the layer and its linetype"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(has_diagnostic(&outcome, "adcinsert.summary"));
    let change_set = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(change_set.scope.tables.contains(&TableKind::Layers));
    assert!(change_set.scope.tables.contains(&TableKind::Linetypes));
    assert!(
        change_set.scope.header,
        "new layer/linetype ids move the watermarks"
    );
    assert!(!change_set.scope.is_empty());

    let db = db_of(&app);
    let walls_id = db
        .layers()
        .find(|layer| layer.name == "WALLS")
        .expect("WALLS copied")
        .id;
    assert_eq!(walls_id, LayerId(1), "fresh layer id after layer 0");
    let attributes = db.layer_attributes(walls_id);
    assert_eq!(attributes.linetype, "DASHED");
    assert_eq!(attributes.color.aci, Some(1));
    assert_eq!(attributes.color.rgb, [255, 0, 0]);
    let dashed = db
        .linetypes()
        .find(|row| row.name == "DASHED")
        .expect("DASHED copied from the source");
    assert_eq!(dashed.pattern.elements, vec![0.5, -0.25]);
    assert!((dashed.pattern.cycle - 0.75).abs() < 1e-9);
    assert_ne!(dashed.id.0, 0, "the copied linetype got a fresh target id");
    assert!(
        !db.layers().any(|layer| layer.name == "BROKEN"),
        "only the selected layer was copied"
    );

    // Save/reopen keeps both rows.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert!(reopened.layers().any(|layer| layer.name == "WALLS"));
    assert!(reopened.linetypes().any(|row| row.name == "DASHED"));

    // One undo removes the layer and the copied linetype together.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let db = db_of(&app);
    assert!(!db.layers().any(|layer| layer.name == "WALLS"));
    assert!(!db.linetypes().any(|row| row.name == "DASHED"));
    assert!(db.layers().any(|layer| layer.name == "0"));

    // Redo restores both in one step.
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let db = db_of(&app);
    assert!(db.layers().any(|layer| layer.name == "WALLS"));
    assert!(db.linetypes().any(|row| row.name == "DASHED"));
    assert_eq!(
        db.layer_attributes(db.layers().find(|layer| layer.name == "WALLS").unwrap().id)
            .linetype,
        "DASHED"
    );
}

#[test]
fn adcinsert_layer_reuses_a_local_linetype_and_reports_it() {
    let (mut app, mut session) = target_app_with_linetype();
    let before_revision = revision(&app);
    let outcome =
        run(&mut app, &mut session, "LAYER", "WALLS", false, source()).expect("copy WALLS");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);
    let reused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == "adcinsert.dependency_reused")
        .map(|row| row.message.as_str())
        .collect();
    assert!(
        reused.iter().any(|message| message.contains("DASHED")),
        "{reused:?}"
    );
    let change_set = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(change_set.scope.tables.contains(&TableKind::Layers));
    assert!(
        !change_set.scope.tables.contains(&TableKind::Linetypes),
        "the local linetype row was reused, not rewritten"
    );
    let db = db_of(&app);
    assert_eq!(
        db.linetypes().filter(|row| row.name == "DASHED").count(),
        1,
        "no duplicate linetype row"
    );
    assert_eq!(
        db.linetypes()
            .find(|row| row.name == "DASHED")
            .unwrap()
            .pattern
            .elements,
        vec![2.0, -2.0],
        "the local linetype definition is kept, not overwritten"
    );
    let walls = db
        .layers()
        .find(|layer| layer.name == "WALLS")
        .expect("WALLS copied");
    assert_eq!(db.layer_attributes(walls.id).linetype, "DASHED");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let db = db_of(&app);
    assert!(!db.layers().any(|layer| layer.name == "WALLS"));
    assert!(
        db.linetypes().any(|row| row.name == "DASHED"),
        "the pre-existing linetype survives undo"
    );
}

#[test]
fn adcinsert_layer_refuses_a_missing_linetype_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "LAYER", "BROKEN", false, source())
        .expect_err("missing linetype dependency must refuse");
    let message = refusal_message(&error);
    assert!(
        message.starts_with("adcinsert.dependency_missing"),
        "{message}"
    );
    assert!(message.contains("NOSUCH"), "{message}");
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert!(!db.layers().any(|layer| layer.name == "BROKEN"));
    assert!(!db.linetypes().any(|row| row.name == "NOSUCH"));
}

#[test]
fn adcinsert_linetype_copies_the_row_and_refuses_the_default_name() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        "LINETYPE",
        "dashed",
        false,
        source(),
    )
    .expect("copy DASHED");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);
    assert!(has_diagnostic(&outcome, "adcinsert.summary"));
    let change_set = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(change_set.scope.tables.contains(&TableKind::Linetypes));
    assert!(change_set.scope.header);

    let db = db_of(&app);
    let dashed = db
        .linetypes()
        .find(|row| row.name == "DASHED")
        .expect("DASHED copied with its stored spelling");
    assert_eq!(dashed.pattern.elements, vec![0.5, -0.25]);
    assert!((dashed.pattern.cycle - 0.75).abs() < 1e-9);
    assert!(!dashed.complex);
    let copied_id = dashed.id;

    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_dashed = reopened
        .linetypes()
        .find(|row| row.name == "DASHED")
        .expect("DASHED persisted");
    assert_eq!(reopened_dashed.id, copied_id);
    assert_eq!(reopened_dashed.pattern.elements, vec![0.5, -0.25]);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(!db_of(&app).linetypes().any(|row| row.name == "DASHED"));
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert!(db_of(&app).linetypes().any(|row| row.name == "DASHED"));
    assert_eq!(
        db_of(&app)
            .linetypes()
            .find(|row| row.name == "DASHED")
            .unwrap()
            .id,
        copied_id,
        "redo restores the same row id"
    );

    // `Continuous` is the drawing's implicit default and cannot be inserted as
    // a new table row; the refusal happens before the source is read.
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "LINETYPE",
        "Continuous",
        false,
        source(),
    )
    .expect_err("Continuous cannot be created as a new row");
    assert!(
        refusal_message(&error).starts_with("adcinsert.definition_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 1, "no new undo step for the refusal");
}

#[test]
fn adcinsert_text_style_copies_font_names_and_accepts_the_alias() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let outcome =
        run(&mut app, &mut session, "STYLE", "notes", false, source()).expect("copy NOTES");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);
    assert!(has_diagnostic(&outcome, "adcinsert.summary"));
    let change_set = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(change_set.scope.tables.contains(&TableKind::Styles));
    assert!(change_set.scope.header);

    let db = db_of(&app);
    let notes = db
        .style_by_name("NOTES")
        .expect("NOTES copied with its stored name");
    assert_eq!(notes.resource_keys, vec!["txt.shx".to_string()]);
    assert_eq!(
        db.style_attributes_ref(notes.id),
        None,
        "a source without an attribute row keeps no attributes"
    );

    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_notes = reopened.style_by_name("NOTES").expect("NOTES persisted");
    assert_eq!(reopened_notes.resource_keys, vec!["txt.shx".to_string()]);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(db_of(&app).style_by_name("NOTES").is_none());
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert!(db_of(&app).style_by_name("NOTES").is_some());

    // The `TEXTSTYLE` alias maps to the same text-style table.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(db_of(&app).style_by_name("NOTES").is_none());
    run(
        &mut app,
        &mut session,
        "TEXTSTYLE",
        "NOTES",
        false,
        source(),
    )
    .expect("copy NOTES through the alias");
    assert!(db_of(&app).style_by_name("NOTES").is_some());
}

#[test]
fn adcinsert_text_style_copies_stored_attribute_rows_and_restores_them_with_undo() {
    let (mut app, mut session) = target_app();
    let attributes = StyleAttributes {
        font_name: Some("arial.ttf".into()),
        height: 2.5,
        width_factor: 0.8,
        oblique_angle: 15.0,
        vertical: true,
        annotative: true,
        ..Default::default()
    };
    let bundle = DesignCenterDefinitionBundle {
        kind: DesignCenterDefinitionKind::TextStyle,
        name: "NOTES".into(),
        layers: Vec::new(),
        linetypes: Vec::new(),
        text_styles: vec![DesignCenterTextStyleCopy {
            style: Style {
                id: StyleId(0),
                name: "NOTES".into(),
                resource_keys: vec!["arial.ttf".into()],
            },
            attributes: Some(attributes.clone()),
        }],
    };
    let drawing = db_of(&app).clone();
    let insert = command(
        CommandId::Extended(ExtendedCommandId::AdcInsert),
        payload("STYLE", "NOTES", false, None),
    );
    let outcome = crate::design_center_definition::merge_design_center_definition(
        &mut app,
        &insert,
        &drawing,
        &bundle,
        "/work/drawings/plan.dxf",
    )
    .expect("merge NOTES");
    assert!(has_diagnostic(&outcome, "adcinsert.summary"));

    let db = db_of(&app);
    let notes = db.style_by_name("NOTES").expect("NOTES copied");
    assert_eq!(notes.resource_keys, vec!["arial.ttf".to_string()]);
    assert_eq!(db.style_attributes_ref(notes.id), Some(&attributes));

    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_notes = reopened.style_by_name("NOTES").expect("NOTES persisted");
    assert_eq!(
        reopened.style_attributes_ref(reopened_notes.id),
        Some(&attributes)
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(db_of(&app).style_by_name("NOTES").is_none());
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let db = db_of(&app);
    let notes = db.style_by_name("NOTES").expect("NOTES restored by redo");
    assert_eq!(db.style_attributes_ref(notes.id), Some(&attributes));
}

#[test]
fn adcinsert_nonblock_refuses_same_name_definitions_without_writes() {
    // Layer: the default fixture already carries WALLS.
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "LAYER", "WALLS", false, source())
        .expect_err("existing layer name must refuse");
    let message = refusal_message(&error);
    assert!(message.starts_with("adcinsert.item_exists"), "{message}");
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    assert!(!db_of(&app).linetypes().any(|row| row.name == "DASHED"));

    // Linetype.
    let (mut app, mut session) = target_app_with_linetype();
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "LINETYPE",
        "dashed",
        false,
        source(),
    )
    .expect_err("existing linetype name must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.item_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(
        db_of(&app)
            .linetypes()
            .find(|row| row.name == "DASHED")
            .unwrap()
            .pattern
            .elements,
        vec![2.0, -2.0],
        "the existing linetype is untouched"
    );

    // Text style.
    let (mut app, mut session) = target_app_with_style();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "STYLE", "Notes", false, source())
        .expect_err("existing text style name must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.item_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
    let notes = db_of(&app)
        .style_by_name("NOTES")
        .expect("existing style kept");
    assert_eq!(notes.resource_keys, vec!["old.shx".to_string()]);
}

#[test]
fn adcinsert_nonblock_refuses_a_missing_source_definition_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    for (kind, name) in [
        ("LAYER", "MISSING"),
        ("LINETYPE", "MISSING"),
        ("STYLE", "MISSING"),
    ] {
        let error = run(&mut app, &mut session, kind, name, false, source())
            .expect_err("unknown source definition must refuse");
        let message = refusal_message(&error);
        assert!(
            message.starts_with("adcinsert.definition_missing"),
            "{message}"
        );
        assert_eq!(revision(&app).0, before_revision.0, "{kind}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{kind}: no history");
    }
}

#[test]
fn adcinsert_refuses_redefine_for_non_block_kinds_and_unsupported_kinds() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    for (kind, name) in [
        ("LAYER", "WALLS"),
        ("LINETYPE", "DASHED"),
        ("STYLE", "NOTES"),
    ] {
        let error = run(&mut app, &mut session, kind, name, true, None)
            .expect_err("non-block REDEFINE must refuse");
        let message = refusal_message(&error);
        assert!(
            message.starts_with("adcinsert.redefine_unsupported"),
            "{kind}: {message}"
        );
        assert_eq!(revision(&app).0, before_revision.0, "{kind}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{kind}: no history");
    }

    let error = run(
        &mut app,
        &mut session,
        "DIMSTYLE",
        "Standard",
        false,
        source(),
    )
    .expect_err("DIMSTYLE stays unsupported");
    assert!(
        refusal_message(&error).starts_with("adcinsert.kind_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn adcinsert_nonblock_without_file_source_refuses_by_name() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "LAYER", "WALLS", false, None)
        .expect_err("no file source must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.no-file-access"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn adcinsert_nonblock_source_errors_refuse_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);

    struct Failing(&'static str);
    impl DesignCenterFileSource for Failing {
        fn read(
            &self,
            _path: &Path,
            _max_bytes: u64,
        ) -> Result<Option<Arc<[u8]>>, DesignCenterFileError> {
            match self.0 {
                "too_large" => Err(DesignCenterFileError::TooLarge {
                    size: 99,
                    limit: 16,
                }),
                "missing" => Err(DesignCenterFileError::Missing("no such file".into())),
                _ => Err(DesignCenterFileError::Unreadable(
                    "permission denied".into(),
                )),
            }
        }
    }

    for (case, code) in [
        ("too_large", "adcinsert.too_large"),
        ("missing", "adcinsert.path_missing"),
        ("unreadable", "adcinsert.unreadable"),
    ] {
        let source: Option<Arc<dyn DesignCenterFileSource>> = Some(Arc::new(Failing(case)));
        let error = run(&mut app, &mut session, "STYLE", "NOTES", false, source)
            .expect_err("failing source must refuse");
        assert!(refusal_message(&error).starts_with(code), "{case}: {error}");
        assert_eq!(revision(&app).0, before_revision.0, "{case}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{case}: no history");
    }

    // Corrupt source bytes use the existing invalid-drawing code.
    let error = run(
        &mut app,
        &mut session,
        "LINETYPE",
        "DASHED",
        false,
        source_bytes(b"not a drawing at all".to_vec()),
    )
    .expect_err("invalid source bytes must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.invalid_drawing"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);

    // A non-drawing path is refused before any source read.
    let mut bad_path = payload("LAYER", "WALLS", false, None);
    if let CommandPayload::DesignCenterInsert(insert_payload) = &mut bad_path {
        insert_payload.path = "/work/notes.txt".to_string();
    }
    let error = app
        .execute(
            &mut session,
            command(CommandId::Extended(ExtendedCommandId::AdcInsert), bad_path),
        )
        .expect_err("non-drawing path must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.unsupported_format"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
}

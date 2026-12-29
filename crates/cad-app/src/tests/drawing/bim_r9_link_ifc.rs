//! `LINKIFC`: link one IFC file as a real external reference.
//!
//! These contracts drive [`Application::link_ifc`] directly (the extended
//! dispatch entry the registration pass wires to `CommandId::Extended(
//! ExtendedCommandId::LinkIfc)` / `CommandPayload::LinkIfc`) and assert:
//!
//! * one link is one revision, one `ChangeSet` and one undo step; the xref row
//!   (`loaded`, raw/resolved path, block), the xref block, the namespaced
//!   `<name>|0` xref-dependent layer, the merged mesh member and the placement
//!   `INSERT` on host layer `0` all exist, and undo removes them completely
//!   while redo restores the exact rows;
//! * linking the same file again produces a different unique name and never
//!   overwrites the first link;
//! * a pre-existing block or namespaced layer with the stem's name pushes the
//!   generated name to the next `_2` suffix;
//! * a bad extension/path, empty bytes and corrupt IFC bytes refuse with the
//!   stable `linkifc.path` / `linkifc.payload` / `linkifc.import` markers and
//!   leave revision, entities, xrefs, layers and undo depth untouched.
//!
//! The fixture is the committed synthetic IFC wall (one 12-triangle mesh), so
//! this is a contract test of the link/merge path, not a real-model or BIM
//! semantics evidence.

#![cfg(feature = "formats-ifc")]

use super::*;
use crate::command_payload::LinkIfcCommand;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, ExternalReferenceStatus};

const WALL_IFC: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/ifc/synthetic-wall.ifc"
));

const IFC_PATH: &str = "fixtures/ifc/synthetic-wall.ifc";

fn wall_bytes() -> Vec<u8> {
    WALL_IFC.to_vec()
}

/// Host document with only the default layer `0` and no content.
fn host() -> (Application, SessionState) {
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

/// Drive the link command through `Application::link_ifc` with a neutral
/// command id: the method reads only `command.document`, and the extended
/// dispatch wrapper added by the registration pass forwards the same payload.
fn link(
    app: &mut Application,
    session: &mut SessionState,
    path: &str,
    bytes: Vec<u8>,
) -> CadResult<CommandOutcome> {
    let cmd = command(CommandId::Regen, CommandPayload::None);
    let payload = LinkIfcCommand {
        path: path.to_string(),
        bytes,
    };
    app.link_ifc(session, &cmd, &payload)
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
}

fn redo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
}

/// `(revision, entity count, xref row count, layer count, undo depth)`.
fn state(app: &Application) -> (Revision, usize, usize, usize, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    (
        drawing.revision(),
        drawing.entity_count(),
        drawing.external_references().count(),
        drawing.layers().count(),
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
    )
}

fn diagnostic_message<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
        .message
        .as_str()
}

fn drawing_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn near(actual: Point3, expected: Point3) {
    let epsilon = 1e-9;
    assert!(
        (actual.x - expected.x).abs() < epsilon
            && (actual.y - expected.y).abs() < epsilon
            && (actual.z - expected.z).abs() < epsilon,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn link_ifc_links_a_real_external_reference_in_one_revision_and_undo_step() {
    let (mut app, mut session) = host();
    let (rev0, entities0, xrefs0, layers0, undo0) = state(&app);
    assert_eq!(xrefs0, 0);
    assert_eq!(undo0, 0);
    assert_eq!(entities0, 0, "empty host");

    let outcome = link(&mut app, &mut session, IFC_PATH, wall_bytes()).expect("link succeeds");
    let (rev1, entities1, xrefs1, layers1, undo1) = state(&app);
    assert_eq!(rev1, Revision(rev0.0 + 1), "one revision");
    assert_eq!(undo1, undo0 + 1, "one undo step");
    assert!(outcome.changes.is_some(), "one ChangeSet");
    assert_eq!(
        entities1,
        entities0 + 2,
        "one mesh member + one placement INSERT"
    );
    assert_eq!(xrefs1, xrefs0 + 1, "one xref row");
    assert_eq!(layers1, layers0 + 1, "one namespaced xref-dependent layer");

    let applied = diagnostic_message(&outcome, "linkifc.applied");
    assert!(applied.contains("'LINK_synthetic-wall'"), "{applied}");
    assert!(applied.contains(IFC_PATH), "{applied}");
    assert!(applied.contains("added 1 entity row"), "{applied}");
    assert!(
        applied.contains("import.ifc.units_canonicalised"),
        "source import diagnostics are summarised: {applied}"
    );
    assert!(
        applied.contains("xref.merge_tables_not_merged"),
        "merge diagnostics are summarised: {applied}"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.ifc.units_canonicalised"),
        "the IFC importer's own diagnostics are forwarded: {:?}",
        outcome.diagnostics
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "xref.merge_tables_not_merged"),
        "the xref merge limits are reported instead of hidden: {:?}",
        outcome.diagnostics
    );
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "linkifc.side_tables_not_merged"
                && diagnostic.message.contains("1 BIM row")
        }),
        "the wall's BIM element is reported as not merged rather than silently dropped: {:?}",
        outcome.diagnostics
    );

    let (block_id, member_id, placement_id) = {
        let drawing = drawing_of(&app);
        let row = drawing
            .external_reference("LINK_synthetic-wall")
            .expect("new xref row");
        assert_eq!(row.name, "LINK_synthetic-wall");
        assert_eq!(row.raw_path, IFC_PATH);
        assert_eq!(row.resolved_path.as_deref(), Some(IFC_PATH));
        assert_eq!(row.status, ExternalReferenceStatus::Loaded);
        assert_eq!(row.reason, None);
        assert!(
            !row.overlay,
            "a link is a regular attachment, not an overlay"
        );
        assert_eq!(row.depth, 0);
        let block_id = row.block.expect("provenance block");
        let metadata = drawing.block_metadata(block_id).expect("block metadata");
        assert_eq!(metadata.name, "LINK_synthetic-wall");
        let block = drawing.block(block_id).expect("xref block");
        assert_eq!(block.entities.len(), 1, "the wall mesh is the only member");
        let member_id = block.entities[0];
        let member = drawing.entity(member_id).expect("member entity");
        assert_eq!(member.space, SpaceId::Block(block_id));
        let layer_id = drawing
            .layer_id_by_name("LINK_synthetic-wall|0")
            .expect("namespaced xref-dependent layer");
        assert_eq!(member.layer, layer_id);
        assert!(drawing.layer_attributes(layer_id).xref_dependent);
        match &member.geometry {
            SemanticGeometry::Mesh(mesh) => {
                assert_eq!(
                    mesh.triangles.len(),
                    12,
                    "the synthetic wall is a 12-triangle box"
                );
            }
            other => panic!("expected the imported IFC wall mesh, got {other:?}"),
        }
        let placement = drawing
            .entities()
            .find(|entity| {
                entity.space == SpaceId::Model
                    && matches!(
                        &entity.geometry,
                        SemanticGeometry::Insert { block, .. } if *block == block_id
                    )
            })
            .expect("placement INSERT");
        assert_eq!(
            placement.layer,
            LayerId(0),
            "placement lands on host layer 0"
        );
        match &placement.geometry {
            SemanticGeometry::Insert { transform, .. } => {
                near(
                    transform.apply_point(Point3 {
                        x: 1.0,
                        y: 2.0,
                        z: 3.0,
                    }),
                    Point3 {
                        x: 1.0,
                        y: 2.0,
                        z: 3.0,
                    },
                );
            }
            other => panic!("expected placement INSERT, got {other:?}"),
        }
        assert!(
            outcome.objects.contains(&placement.object.id),
            "outcome.objects carries the placement INSERT id: {:?}",
            outcome.objects
        );
        assert!(
            outcome.objects.contains(&member.object.id),
            "outcome.objects carries the merged member id: {:?}",
            outcome.objects
        );
        (block_id, member_id, placement.id)
    };

    // One-step undo removes the row, block, namespaced layer, member and the
    // placement INSERT.
    undo(&mut app, &mut session);
    let (rev2, entities2, xrefs2, layers2, undo2) = state(&app);
    assert_eq!(rev2, Revision(rev1.0 + 1));
    assert_eq!(undo2, undo1 - 1);
    assert_eq!(
        (entities2, xrefs2, layers2),
        (entities0, xrefs0, layers0),
        "undo restores the pre-link counts"
    );
    {
        let drawing = drawing_of(&app);
        assert!(drawing.external_reference("LINK_synthetic-wall").is_none());
        assert!(drawing.block(block_id).is_none());
        assert!(drawing.layer_id_by_name("LINK_synthetic-wall|0").is_none());
        assert!(drawing.entity(placement_id).is_none());
        assert!(drawing.entity(member_id).is_none());
    }

    // Redo restores the exact same rows in one step.
    redo(&mut app, &mut session);
    let (rev3, entities3, xrefs3, layers3, undo3) = state(&app);
    assert_eq!(rev3, Revision(rev2.0 + 1));
    assert_eq!(undo3, undo1);
    assert_eq!(
        (entities3, xrefs3, layers3),
        (entities1, xrefs1, layers1),
        "redo restores the linked content"
    );
    {
        let drawing = drawing_of(&app);
        let row = drawing
            .external_reference("LINK_synthetic-wall")
            .expect("redo restores the xref row");
        assert_eq!(row.block, Some(block_id));
        assert_eq!(
            drawing.block(block_id).expect("block restored").entities,
            vec![member_id]
        );
        assert!(drawing.layer_id_by_name("LINK_synthetic-wall|0").is_some());
        let placement = drawing.entity(placement_id).expect("placement restored");
        assert_eq!(placement.space, SpaceId::Model);
    }
}

#[test]
fn linking_the_same_ifc_again_gets_a_new_unique_name_without_overwriting() {
    let (mut app, mut session) = host();
    let first = link(&mut app, &mut session, IFC_PATH, wall_bytes()).expect("first link");
    assert!(diagnostic_message(&first, "linkifc.applied").contains("'LINK_synthetic-wall'"));
    let second = link(&mut app, &mut session, IFC_PATH, wall_bytes()).expect("second link");
    assert!(
        diagnostic_message(&second, "linkifc.applied").contains("'LINK_synthetic-wall_2'"),
        "the second link gets the next unique name: {:?}",
        second.diagnostics
    );

    let drawing = drawing_of(&app);
    let first_row = drawing
        .external_reference("LINK_synthetic-wall")
        .expect("first row survives");
    let second_row = drawing
        .external_reference("LINK_synthetic-wall_2")
        .expect("second row under the new name");
    assert_eq!(first_row.raw_path, IFC_PATH);
    assert_eq!(second_row.raw_path, IFC_PATH);
    assert_ne!(first_row.block, second_row.block, "distinct xref blocks");
    assert!(drawing.block(first_row.block.unwrap()).is_some());
    assert!(drawing.block(second_row.block.unwrap()).is_some());
    assert!(drawing.layer_id_by_name("LINK_synthetic-wall|0").is_some());
    assert!(drawing
        .layer_id_by_name("LINK_synthetic-wall_2|0")
        .is_some());
    assert_eq!(
        drawing.entities().count(),
        4,
        "two mesh members + two placement INSERTs"
    );
    assert_eq!(state(&app).4, 2, "two link undo steps");
}

#[test]
fn link_ifc_skips_existing_block_and_namespaced_layer_names() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "LINK_synthetic-wall|0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(9),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(9), "LINK_synthetic-wall", Point3::default())
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);

    let outcome = link(&mut app, &mut session, IFC_PATH, wall_bytes()).expect("link succeeds");
    let applied = diagnostic_message(&outcome, "linkifc.applied");
    assert!(applied.contains("'LINK_synthetic-wall_2'"), "{applied}");
    let drawing = drawing_of(&app);
    assert!(
        drawing.external_reference("LINK_synthetic-wall").is_none(),
        "the colliding base name is not reused"
    );
    let row = drawing
        .external_reference("LINK_synthetic-wall_2")
        .expect("link under the next free name");
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert!(drawing.layer_id_by_name("LINK_synthetic-wall|0").is_some());
    assert!(
        drawing
            .layer_id_by_name("LINK_synthetic-wall_2|0")
            .is_some(),
        "the namespaced layer uses the unique link name"
    );
    assert!(
        drawing.block(BlockId(9)).is_some(),
        "pre-existing block untouched"
    );
}

#[test]
fn link_ifc_refusals_write_nothing_and_keep_stable_markers() {
    let (mut app, mut session) = host();
    let before = state(&app);

    let error = link(
        &mut app,
        &mut session,
        "fixtures/ifc/synthetic-wall.dwg",
        wall_bytes(),
    )
    .expect_err("a non-.ifc extension refuses");
    assert!(
        format!("{error:?}").contains("linkifc.path"),
        "expected linkifc.path, got {error:?}"
    );
    assert_eq!(state(&app), before, "bad extension writes nothing");

    let error = link(&mut app, &mut session, "   ", wall_bytes()).expect_err("empty path");
    assert!(
        format!("{error:?}").contains("linkifc.path"),
        "expected linkifc.path, got {error:?}"
    );
    assert_eq!(state(&app), before);

    let error = link(&mut app, &mut session, "bad\nname.ifc", wall_bytes())
        .expect_err("control character path");
    assert!(
        format!("{error:?}").contains("linkifc.path"),
        "expected linkifc.path, got {error:?}"
    );
    assert_eq!(state(&app), before);

    let error = link(&mut app, &mut session, IFC_PATH, Vec::new()).expect_err("empty bytes");
    assert!(
        format!("{error:?}").contains("linkifc.payload"),
        "expected linkifc.payload, got {error:?}"
    );
    assert_eq!(state(&app), before);

    // A header-only IFC reaches the IFC adapter and is refused there with the
    // adapter's own no-geometry reason, wrapped in the stable link marker.
    let header_only =
        b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\nENDSEC;".to_vec();
    let error = link(&mut app, &mut session, IFC_PATH, header_only).expect_err("no geometry");
    let text = format!("{error:?}");
    assert!(
        text.contains("linkifc.import"),
        "expected linkifc.import, got {text}"
    );
    assert!(
        text.contains("import.ifc.no_geometry_products"),
        "the importer's clear refusal reason is preserved: {text}"
    );
    assert_eq!(state(&app), before, "a corrupt IFC writes nothing");
}

#[test]
fn link_ifc_trims_the_path_and_accepts_an_uppercase_extension_without_reading_disk() {
    let (mut app, mut session) = host();
    let raw_path = "  /remote/does-not-exist/Wall.IFC  ";
    let outcome = link(&mut app, &mut session, raw_path, wall_bytes())
        .expect("an already-read payload links even when the path is not on disk");
    assert!(
        diagnostic_message(&outcome, "linkifc.applied").contains("'LINK_Wall'"),
        "{:?}",
        outcome.diagnostics
    );
    let drawing = drawing_of(&app);
    let row = drawing.external_reference("LINK_Wall").expect("row");
    assert_eq!(row.raw_path, "/remote/does-not-exist/Wall.IFC");
    assert_eq!(
        row.resolved_path.as_deref(),
        Some("/remote/does-not-exist/Wall.IFC"),
        "the resolved path is the same validated path; the command never reads disk"
    );
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
}

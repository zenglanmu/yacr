//! Applied part-feature history: saved to `tables/feature-history.json`
//! (minor 38), installed on open, and filtered when its target body is gone.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{FeatureHistoryRow, PersistenceState};
use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, FeatureOperation, Layer,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128) -> DbEntity {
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
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn body(id: u128) -> DbEntity {
    let mut entity = line(id);
    entity.object.type_key = "AcDb3dSolid".into();
    entity.geometry = SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Unavailable {
            reason: "test body".into(),
        },
        display: BodyDisplay {
            mesh: Mesh {
                vertices: Vec::new(),
                triangles: Vec::new(),
                normals: Vec::new(),
                face_sources: Vec::new(),
                colors: Vec::new(),
                uvs: Vec::new(),
                texture: None,
                pbr: None,
            },
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Unverified,
        },
    }));
    entity
}

fn database(suppress_body: bool) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(line(1)).expect("profile");
    builder.insert_entity(body(2)).expect("body");
    if suppress_body {
        let attributes = cad_db::EntityRenderAttributes {
            transparency: cad_domain::EntityTransparency::Explicit(0.0),
            ..Default::default()
        };
        builder
            .set_entity_render_attributes(EntityId(2), attributes)
            .expect("body display state");
    }
    builder.finish().expect("database")
}

fn history(target: u128) -> FeatureHistoryRow {
    FeatureHistoryRow {
        order: 0,
        operation: FeatureOperation::Extrude,
        target: EntityId(target),
        inputs: vec![EntityId(1)],
        value: Some(5.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

#[test]
fn an_applied_feature_saves_with_its_target_and_inputs_and_reloads() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(false));
    controller.session.feature_history = vec![history(2)];
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["order"], 0);
    assert_eq!(rows[0]["operation"], "extrude");
    assert_eq!(rows[0]["target"], 2);
    assert_eq!(rows[0]["inputs"], serde_json::json!([1]));
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install");
    assert_eq!(reopened.session.feature_history.len(), 1);
    let row = &reopened.session.feature_history[0];
    assert_eq!(row.operation, FeatureOperation::Extrude);
    assert_eq!(row.target, EntityId(2));
    assert_eq!(row.value, Some(5.0));
}

#[test]
fn a_feature_whose_target_is_gone_is_not_saved_and_not_installed() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(false));
    // An undone extrusion leaves the session row behind; the body id is gone.
    controller.session.feature_history = vec![history(99)];
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::FeatureHistory)
            .is_none(),
        "a dangling target must not be written"
    );

    let mut stale = controller.snapshot_document().expect("snapshot");
    stale.tables.set(
        cad_db::TableKind::FeatureHistory,
        vec![serde_json::json!({
            "order": 0, "operation": "shell", "target": 99, "inputs": [1]
        })],
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&stale, PersistenceState::untitled(), Some("part".into()))
        .expect("install");
    assert!(reopened.session.feature_history.is_empty());
}

#[test]
fn a_symmetric_flag_saves_and_reloads_and_one_sided_rows_omit_it() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(false));
    let mut row = history(2);
    row.symmetric = true;
    controller.session.feature_history = vec![row];
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["symmetric"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric".into()),
        )
        .expect("install");
    assert!(reopened.session.feature_history[0].symmetric);
    assert_eq!(reopened.session.feature_history[0].value, Some(5.0));

    controller.session.feature_history = vec![history(2)];
    let plain = controller.snapshot_document().expect("snapshot");
    let rows = plain
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert!(rows[0].get("symmetric").is_none());
}

#[test]
fn a_suppressed_flag_and_target_opacity_survive_reopen() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(true));
    let mut row = history(2);
    row.suppressed = true;
    controller.session.feature_history = vec![row];
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["suppressed"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("suppressed".into()),
        )
        .expect("install");
    assert!(reopened.session.feature_history[0].suppressed);
    let state = reopened
        .drawing()
        .expect("drawing")
        .entity_display_state(EntityId(2));
    assert!(matches!(
        state.attributes.transparency,
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
}

#[test]
fn a_shell_opening_saves_and_reloads_and_default_rows_omit_it() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(false));
    let mut row = history(2);
    row.operation = FeatureOperation::Shell;
    row.inputs = Vec::new();
    row.value = Some(2.0);
    row.opening = Some("+X".into());
    controller.session.feature_history = vec![row];
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_feature_history_shell_opening(),
        "a recorded non-default opening raises the minor-98 tier"
    );
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["operation"], "shell");
    assert_eq!(rows[0]["opening"], "+X");
    assert_eq!(rows[0]["value"], 2.0);

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("shell".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.feature_history.len(), 1);
    let reloaded = &reopened.session.feature_history[0];
    assert_eq!(reloaded.operation, FeatureOperation::Shell);
    assert_eq!(reloaded.opening.as_deref(), Some("+X"));
    assert_eq!(reloaded.value, Some(2.0));

    let mut default_row = history(2);
    default_row.operation = FeatureOperation::Shell;
    default_row.inputs = Vec::new();
    default_row.value = Some(2.0);
    controller.session.feature_history = vec![default_row];
    let plain = controller.snapshot_document().expect("snapshot");
    assert!(!plain.has_feature_history_shell_opening());
    let rows = plain
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert!(
        rows[0].get("opening").is_none(),
        "the default +Z opening must not write the key"
    );
}

#[test]
fn a_loft_closed_flag_saves_and_reloads_and_legacy_rows_omit_it() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(false));
    let mut row = history(2);
    row.operation = FeatureOperation::Loft;
    row.inputs = vec![EntityId(1)];
    row.value = None;
    row.loft_closed = Some(true);
    controller.session.feature_history = vec![row];
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_feature_history_loft_closed(),
        "a recorded loft_closed flag raises the minor-100 tier"
    );
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["operation"], "loft");
    assert_eq!(rows[0]["loft_closed"], serde_json::json!(true));
    assert!(rows[0].get("value").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("loft".into()))
        .expect("install");
    assert_eq!(reopened.session.feature_history.len(), 1);
    let reloaded = &reopened.session.feature_history[0];
    assert_eq!(reloaded.operation, FeatureOperation::Loft);
    assert_eq!(reloaded.loft_closed, Some(true));
    assert_eq!(reloaded.inputs, vec![EntityId(1)]);
    assert!(reloaded.value.is_none());

    // An old loft row without the key still installs as `None`; the rebuild
    // chain (not the open path) refuses it with `feature.loft_closed_missing`.
    let mut legacy = controller.session.feature_history[0].clone();
    legacy.loft_closed = None;
    controller.session.feature_history = vec![legacy];
    let plain = controller.snapshot_document().expect("snapshot");
    assert!(!plain.has_feature_history_loft_closed());
    let rows = plain
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["operation"], "loft");
    assert!(
        rows[0].get("loft_closed").is_none(),
        "a legacy loft row must not invent the key"
    );
    let mut old = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    old.install_snapshot(&plain, PersistenceState::untitled(), Some("old".into()))
        .expect("install legacy loft");
    assert_eq!(old.session.feature_history[0].loft_closed, None);

    // A non-loft row carrying the key is rejected by the strict decoder.
    let mut stale = controller.snapshot_document().expect("snapshot");
    stale.tables.set(
        cad_db::TableKind::FeatureHistory,
        vec![serde_json::json!({
            "order": 0,
            "operation": "extrude",
            "target": 2,
            "inputs": [1],
            "value": 5.0,
            "loft_closed": true,
        })],
    );
    let mut invalid = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let error = invalid
        .install_snapshot(&stale, PersistenceState::untitled(), Some("bad".into()))
        .expect_err("a non-loft loft_closed is refused");
    assert!(
        format!("{error}").contains("feature_history.loft_closed"),
        "{error}"
    );
}

#[test]
fn sweep_twist_settings_save_and_reload_and_legacy_rows_omit_them() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(false));
    let mut row = history(2);
    row.operation = FeatureOperation::Sweep;
    row.inputs = vec![EntityId(1)];
    row.value = Some(5.0);
    row.sweep_twist = Some(90.0);
    row.sweep_twist_law = Some(2.0);
    controller.session.feature_history = vec![row];
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_feature_history_sweep_settings(),
        "recorded sweep twist settings raise the minor-101 tier"
    );
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["operation"], "sweep");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    assert_eq!(rows[0]["sweep_twist"], serde_json::json!(90.0));
    assert_eq!(rows[0]["sweep_twist_law"], serde_json::json!(2.0));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("sweep".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.feature_history.len(), 1);
    let reloaded = &reopened.session.feature_history[0];
    assert_eq!(reloaded.operation, FeatureOperation::Sweep);
    assert_eq!(reloaded.sweep_twist, Some(90.0));
    assert_eq!(reloaded.sweep_twist_law, Some(2.0));
    assert_eq!(reloaded.value, Some(5.0));
    assert_eq!(reloaded.inputs, vec![EntityId(1)]);

    // A legacy sweep row without the settings still installs as `None`; the
    // rebuild chain (not the open path) refuses it with
    // `feature.sweep_settings_missing`.
    let mut legacy = controller.session.feature_history[0].clone();
    legacy.sweep_twist = None;
    legacy.sweep_twist_law = None;
    controller.session.feature_history = vec![legacy];
    let plain = controller.snapshot_document().expect("snapshot");
    assert!(!plain.has_feature_history_sweep_settings());
    let rows = plain
        .tables
        .get(cad_db::TableKind::FeatureHistory)
        .expect("history table");
    assert_eq!(rows[0]["operation"], "sweep");
    assert!(rows[0].get("sweep_twist").is_none());
    assert!(rows[0].get("sweep_twist_law").is_none());
    let mut old = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    old.install_snapshot(&plain, PersistenceState::untitled(), Some("old".into()))
        .expect("install legacy sweep");
    assert_eq!(old.session.feature_history[0].sweep_twist, None);
    assert_eq!(old.session.feature_history[0].sweep_twist_law, None);

    // A non-sweep row carrying either key is rejected by the strict decoder.
    for key in ["sweep_twist", "sweep_twist_law"] {
        let mut stale = controller.snapshot_document().expect("snapshot");
        let mut bad = serde_json::json!({
            "order": 0,
            "operation": "extrude",
            "target": 2,
            "inputs": [1],
            "value": 5.0,
        });
        bad[key] = serde_json::json!(1.0);
        stale
            .tables
            .set(cad_db::TableKind::FeatureHistory, vec![bad]);
        let mut invalid = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        let error = invalid
            .install_snapshot(&stale, PersistenceState::untitled(), Some("bad".into()))
            .expect_err("a non-sweep setting is refused");
        assert!(
            format!("{error}").contains(&format!("feature_history.{key}")),
            "{key}: {error}"
        );
    }
}

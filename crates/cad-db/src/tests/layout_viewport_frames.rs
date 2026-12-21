//! Layout viewport objectification (`.ymodel` minor 63): the `PaperViewport`
//! frame link fields round-trip, default rows stay byte-identical, and the 1:1
//! frame rules are enforced on write and load.

use super::*;
use crate::scope::TableKind;

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn frame_entity(id: u128, _layout: u128, type_key: &str, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: Some(format!("{id:X}")),
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 5.0),
                point(0.0, 5.0),
            ],
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        draw_order: 1,
    }
}

fn viewport(frame: Option<EntityId>) -> PaperViewport {
    PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(10.0, 5.0),
            point(0.0, 5.0),
        ],
        model_to_paper: Transform3::scale(1.0),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame,
        source_handle: frame.map(|_| "1F".to_string()),
        locked: frame.is_some(),
        hide_plot: false,
        off: false,
    }
}

fn builder_with(viewports: Vec<PaperViewport>, entities: Vec<DbEntity>) -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    builder
}

#[test]
fn frame_fields_round_trip_and_default_rows_keep_lower_shape() {
    let frame = frame_entity(1, 1, "AcDbViewport", SpaceId::Paper(LayoutId(1)));
    let db = builder_with(vec![viewport(Some(EntityId(1)))], vec![frame])
        .finish()
        .expect("linked viewport database");
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(1),
        )
        .expect("snapshot");
    assert!(snapshot.has_viewport_frames());
    let rows = snapshot
        .tables
        .get(TableKind::Layouts)
        .expect("layouts table");
    let row = &rows[0]["viewports"][0];
    assert_eq!(row["source_handle"], "1F");
    assert_eq!(row["locked"], true);
    assert!(row.get("hide_plot").is_none(), "false is omitted");
    assert!(row.get("frame").is_some(), "frame id is a persistent id");

    let hydrated = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    let vp = &hydrated.layout(LayoutId(1)).expect("layout").viewports[0];
    assert_eq!(vp.frame, Some(EntityId(1)));
    assert_eq!(vp.source_handle.as_deref(), Some("1F"));
    assert!(vp.locked);
    assert!(!vp.hide_plot);

    let again = hydrated
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(1),
        )
        .expect("second snapshot");
    assert_eq!(
        snapshot.tables.get(TableKind::Layouts),
        again.tables.get(TableKind::Layouts)
    );

    // Legacy/default viewport: no minor-63 keys, no frame tier.
    let plain = builder_with(vec![viewport(None)], Vec::new())
        .finish()
        .expect("viewports with no linked frame are legal legacy rows");
    let plain_snapshot = plain
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(1),
        )
        .expect("snapshot");
    assert!(!plain_snapshot.has_viewport_frames());
    let plain_row = &plain_snapshot.tables.get(TableKind::Layouts).unwrap()[0]["viewports"][0];
    for key in ["frame", "source_handle", "locked", "hide_plot"] {
        assert!(
            plain_row.get(key).is_none(),
            "{key} must be omitted at its default"
        );
    }
}

#[test]
fn frame_link_rules_are_enforced_on_finish() {
    let missing = builder_with(vec![viewport(Some(EntityId(9)))], Vec::new());
    let error = missing.finish().expect_err("missing frame is refused");
    assert!(
        error.to_string().contains("viewport.frame_missing"),
        "{error}"
    );

    let wrong_type = builder_with(
        vec![viewport(Some(EntityId(1)))],
        vec![frame_entity(1, 1, "AcDbLine", SpaceId::Paper(LayoutId(1)))],
    );
    let error = wrong_type
        .finish()
        .expect_err("non-viewport frame is refused");
    assert!(
        error.to_string().contains("viewport.frame_wrong_type"),
        "{error}"
    );

    let wrong_space = builder_with(
        vec![viewport(Some(EntityId(1)))],
        vec![frame_entity(1, 1, "AcDbViewport", SpaceId::Model)],
    );
    let error = wrong_space
        .finish()
        .expect_err("frame outside the paper space is refused");
    assert!(
        error.to_string().contains("viewport.frame_wrong_space"),
        "{error}"
    );

    let shared = builder_with(
        vec![viewport(Some(EntityId(1))), viewport(Some(EntityId(1)))],
        vec![frame_entity(
            1,
            1,
            "AcDbViewport",
            SpaceId::Paper(LayoutId(1)),
        )],
    );
    let error = shared
        .finish()
        .expect_err("two viewports sharing a frame are refused");
    assert!(
        error.to_string().contains("viewport.frame_duplicate"),
        "{error}"
    );
}

#[test]
fn set_layout_viewports_refuses_a_dangling_or_shared_frame() {
    let frame = frame_entity(1, 1, "AcDbViewport", SpaceId::Paper(LayoutId(1)));
    let mut db = builder_with(vec![viewport(Some(EntityId(1)))], vec![frame])
        .finish()
        .expect("valid db");
    let before = db.revision();
    let error = db
        .set_layout_viewports(
            LayoutId(1),
            vec![viewport(Some(EntityId(1))), viewport(Some(EntityId(1)))],
            TransactionId(1),
            "duplicate frame",
        )
        .expect_err("shared frame refused");
    assert!(
        error.to_string().contains("viewport.frame_duplicate"),
        "{error}"
    );
    assert_eq!(db.revision(), before, "refusal changes nothing");

    let error = db
        .set_layout_viewports(
            LayoutId(1),
            vec![viewport(Some(EntityId(99)))],
            TransactionId(2),
            "dangling frame",
        )
        .expect_err("dangling frame refused");
    assert!(
        error.to_string().contains("viewport.frame_missing"),
        "{error}"
    );
    assert_eq!(db.revision(), before);
}

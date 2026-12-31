//! A rebuilt associative HATCH survives a `.ymodel` save/reopen snapshot and
//! still rebuilds on the next boundary edit (minor 64 association record).
//!
//! The boundary edit here goes through the shared drawing transaction path
//! (`begin_drawing_transaction` → `commit`), which is the same write path MOVE
//! and STRETCH use in `cad-app`: the dependent hatch row is rebuilt in the same
//! commit.

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder, Layer,
    MemorySink, MemorySource,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, HatchAssocPath, HatchAssociativity, HatchFill,
    HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane, HatchStyle, LayerId,
    ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TransactionId, Transform3, UnitContext,
};
use cad_store_zip::ZipDocumentStore;

fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}

fn line(id: u128, x0: f64, y0: f64, x1: f64, y1: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: Point3 {
                x: x0,
                y: y0,
                z: 0.0,
            },
            end: Point3 {
                x: x1,
                y: y1,
                z: 0.0,
            },
        },
        id as i64,
    )
}

fn database() -> DrawingDatabase {
    let boundary = HatchLoop::new(
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    );
    let hatch = HatchGeometry::new(
        vec![boundary],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch")
    .with_associativity(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
        0,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)],
    )])))
    .expect("association record");
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(line(1, 0.0, 0.0, 10.0, 0.0)).unwrap();
    builder
        .insert_entity(line(2, 10.0, 0.0, 10.0, 10.0))
        .unwrap();
    builder
        .insert_entity(line(3, 10.0, 10.0, 0.0, 10.0))
        .unwrap();
    builder.insert_entity(line(4, 0.0, 10.0, 0.0, 0.0)).unwrap();
    builder
        .insert_entity(ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10))
        .unwrap();
    builder.finish().unwrap()
}

fn hatch_of(db: &DrawingDatabase, id: u128) -> HatchGeometry {
    let entity = db.entity(EntityId(id)).expect("the hatch entity");
    let SemanticGeometry::Hatch(hatch) = &entity.geometry else {
        panic!("entity {id} is a hatch");
    };
    (**hatch).clone()
}

fn translate_boundary(db: &mut DrawingDatabase, transaction: u128, delta: Point3) {
    let mut tx = db
        .begin_drawing_transaction("move boundary", TransactionId(transaction))
        .expect("begin");
    for id in [1u128, 2, 3, 4] {
        tx.transform_entity(EntityId(id), &Transform3::translation(delta))
            .expect("stage boundary move");
    }
    let changes = tx.commit().expect("commit");
    assert_eq!(
        changes.changes.len(),
        5,
        "four boundary rows and the rebuilt hatch are one transaction"
    );
}

#[test]
fn a_rebuilt_associative_hatch_survives_save_reopen_and_rebuilds_again() {
    let mut db = database();
    let before = hatch_of(&db, 10);
    assert!(before.assoc().is_some());
    translate_boundary(
        &mut db,
        1,
        Point3 {
            x: 5.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let after_move = hatch_of(&db, 10);
    assert_eq!(
        after_move.assoc(),
        before.assoc(),
        "the shared write path rebuilt the hatch and kept the association"
    );
    assert_eq!(after_move.loops()[0].points[0], [5.0, 0.0]);
    assert_eq!(after_move.loops()[0].points[2], [15.0, 10.0]);

    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .expect("snapshot");
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    let bytes = sink.committed_bytes().expect("committed").to_vec();
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let mut reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");

    let reopened_hatch = hatch_of(&reopened, 10);
    assert_eq!(
        reopened_hatch.assoc(),
        after_move.assoc(),
        "the association record round-trips"
    );
    assert_eq!(
        reopened_hatch.loops(),
        after_move.loops(),
        "the rebuilt loops round-trip"
    );
    assert_eq!(reopened_hatch.plane(), after_move.plane());
    assert_eq!(reopened_hatch.style(), after_move.style());
    assert_eq!(reopened_hatch.fill(), after_move.fill());

    translate_boundary(
        &mut reopened,
        2,
        Point3 {
            x: 0.0,
            y: 4.0,
            z: 0.0,
        },
    );
    let after_second = hatch_of(&reopened, 10);
    assert_eq!(
        after_second.assoc(),
        after_move.assoc(),
        "the reopened hatch stays associated and rebuilds again"
    );
    assert_eq!(after_second.loops()[0].points[0], [5.0, 4.0]);
    assert_eq!(after_second.loops()[0].points[2], [15.0, 14.0]);
}

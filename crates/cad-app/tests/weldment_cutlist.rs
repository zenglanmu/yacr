//! The derived weldment cut list persists (minor 49).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{PersistenceState, WeldmentMember};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, length: f64) -> DbEntity {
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
                x: 0.0,
                y: 0.0,
                z: length,
            },
        },
        draw_order: id as i64,
    }
}

fn body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    mesh.vertices.push(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only weldment fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only weldment fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

#[test]
fn a_weldment_cut_list_is_written_and_recomputed_on_open() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for id in [10u128, 11] {
        builder.insert_entity(body(id)).unwrap();
    }
    builder.insert_entity(line(1, 100.0)).unwrap();
    builder.insert_entity(line(2, 60.0)).unwrap();
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    source.session.weldment_members = vec![
        WeldmentMember {
            entity: EntityId(10),
            line: EntityId(1),
            size: 5.0,
            profile: None,
            end_trim: None,
        },
        WeldmentMember {
            entity: EntityId(11),
            line: EntityId(2),
            size: 5.0,
            profile: Some("T40x4".into()),
            end_trim: None,
        },
    ];
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::WeldmentCutList)
        .expect("cut-list rows");
    assert_eq!(rows.len(), 2);
    let square = rows
        .iter()
        .find(|row| row["section"] == "SQUARE 5")
        .expect("square row");
    assert_eq!(square["quantity"], 1);
    assert_eq!(square["length"], 100.0);
    let profile = rows
        .iter()
        .find(|row| row["section"] == "T40x4")
        .expect("profile row");
    assert_eq!(profile["length"], 60.0);
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("cutlist".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let derived = cad_app::weldment_cut_rows(&reopened.session.weldment_members, drawing.as_ref());
    assert_eq!(derived.len(), 2);
    assert_eq!(derived[1].section, "T40x4");
    assert_eq!(derived[1].length, 60.0);
}

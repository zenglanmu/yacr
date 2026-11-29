//! Weldment end caps persist in the `.ymodel` (minor 45).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{PersistenceState, WeldmentEndCap, WeldmentMember};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};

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
fn weldment_end_caps_survive_save_and_reinstall() {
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
    builder.insert_entity(body(10)).unwrap();
    builder.insert_entity(body(11)).unwrap();
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    source.session.weldment_members = vec![WeldmentMember {
        entity: EntityId(10),
        line: EntityId(3),
        size: 5.0,
        profile: None,
        end_trim: None,
    }];
    source.session.weldment_caps = vec![WeldmentEndCap {
        entity: EntityId(11),
        member: EntityId(10),
        thickness: 3.0,
    }];
    let snapshot = source.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::WeldmentFeatures)
            .expect("cap rows")[0]["thickness"],
        3.0
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("caps".into()))
        .expect("install");
    assert_eq!(reopened.session.weldment_caps.len(), 1);
    assert_eq!(reopened.session.weldment_caps[0].member, EntityId(10));
    assert_eq!(reopened.session.weldment_caps[0].thickness, 3.0);
}

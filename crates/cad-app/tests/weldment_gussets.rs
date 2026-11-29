//! Weldment gussets persist in the `.ymodel` (minor 46).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{PersistenceState, WeldmentGusset, WeldmentMember};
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
fn weldment_gussets_survive_save_and_reinstall() {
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
    for id in [10u128, 11, 12] {
        builder.insert_entity(body(id)).unwrap();
    }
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
            line: EntityId(3),
            size: 5.0,
            profile: None,
            end_trim: None,
        },
        WeldmentMember {
            entity: EntityId(11),
            line: EntityId(4),
            size: 5.0,
            profile: None,
            end_trim: None,
        },
    ];
    source.session.weldment_gussets = vec![WeldmentGusset {
        entity: EntityId(12),
        member_a: EntityId(10),
        member_b: EntityId(11),
        height: 40.0,
        thickness: 4.0,
    }];
    let snapshot = source.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::WeldmentGussets)
            .expect("gusset rows")[0]["height"],
        40.0
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("gusset".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.weldment_gussets.len(), 1);
    assert_eq!(reopened.session.weldment_gussets[0].height, 40.0);
    assert_eq!(reopened.session.weldment_gussets[0].member_b, EntityId(11));
}

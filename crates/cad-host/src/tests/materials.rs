//! The Materials tray read: the document's own `tables/materials.json` rows.
//!
//! Host content only: the read projects what `PAINT` wrote and never paints.
//! Contract level: no GUI, no GPU.

use super::*;
use cad_app::{ExtendedCommandId, SelectionSet};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::material::MaterialDocument;
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId, SubElementId, TransactionId,
};

/// A canonical `<32 lowercase hex>.png` document texture key.
const TEXTURE_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
/// The painted face's `Mesh.face_sources` key.
const FACE_KEY: &str = "face-a";

fn mesh_point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn mesh_entity(id: u64) -> DbEntity {
    let face = |key: &str| SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    };
    DbEntity {
        object: DbObject {
            id: ObjectId(id as u128),
            type_key: "AcDbSubDMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id as u128),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(cad_domain::Mesh {
            vertices: vec![
                mesh_point(0.0, 0.0),
                mesh_point(1.0, 0.0),
                mesh_point(0.0, 1.0),
                mesh_point(1.0, 1.0),
            ],
            triangles: vec![[0, 1, 2], [1, 3, 2]],
            normals: Vec::new(),
            face_sources: vec![Some(face("face-a")), Some(face("face-b"))],
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        }),
        draw_order: id as i64,
    }
}

/// A one-mesh document whose material row is textured and paints both one
/// whole entity and one face.
fn painted_mesh_drawing() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(mesh_entity(7)).unwrap();
    let mut drawing = builder.finish().unwrap();

    let mut materials = MaterialDocument::default();
    let seq = materials.ensure("Red", [178, 34, 34], 0.0).unwrap();
    materials
        .set_texture(seq, Some(TEXTURE_KEY.into()))
        .expect("the canonical texture key is accepted");
    materials
        .assign(EntityId(7), seq)
        .expect("the mesh row is painted whole");
    materials
        .assign_face(EntityId(7), FACE_KEY, seq)
        .expect("the mesh face is painted");
    drawing
        .apply_material_document(materials, TransactionId(1), "test paint")
        .expect("the painted table is valid");
    drawing
}

fn install_drawing(core: &HostCore, drawing: DrawingDatabase) {
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the host always has a document")
        .drawing = std::sync::Arc::new(drawing);
}

#[test]
fn the_materials_read_lists_what_paint_wrote() {
    let core = core();
    assert!(
        core.materials().rows.is_empty(),
        "the demo document starts without materials"
    );
    let (document, entity) = {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("the demo document");
        let entity = drawing
            .model_space()
            .last()
            .map(|entity| entity.id)
            .expect("the demo document has an entity");
        (controller.document_id, entity)
    };
    core.controller.borrow_mut().session.selection = SelectionSet::from_refs([SelectionRef {
        document,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    core.command(
        CommandId::Extended(ExtendedCommandId::Paint),
        CommandPayload::PaintMaterial("Red".into()),
    )
    .expect("the paint writes the first material row");

    let list = core.materials();
    assert_eq!(list.total, list.rows.len(), "the table is not truncated");
    assert_eq!(list.rows.len(), 1);
    let row = &list.rows[0];
    assert_eq!(row.name, "Red");
    assert_eq!(row.color, [178, 34, 34]);
    assert_eq!(row.transparency, 0.0);
    assert_eq!(row.texture, None, "a flat material has no texture key");
    assert_eq!(
        row.entities,
        vec![entity.0 as u64],
        "the painted entity is listed"
    );
    assert!(row.faces.is_empty(), "no face was painted");
    assert!(!list.truncated);
}

#[test]
fn painting_another_builtin_keeps_both_rows() {
    let core = core();
    let (document, entity) = {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("the demo document");
        let entity = drawing
            .model_space()
            .last()
            .map(|entity| entity.id)
            .expect("the demo document has an entity");
        (controller.document_id, entity)
    };
    core.controller.borrow_mut().session.selection = SelectionSet::from_refs([SelectionRef {
        document,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    for name in ["Red", "Blue"] {
        core.command(
            CommandId::Extended(ExtendedCommandId::Paint),
            CommandPayload::PaintMaterial(name.into()),
        )
        .expect("paint");
    }
    let list = core.materials();
    let names: Vec<&str> = list.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        ["Red", "Blue"],
        "both rows are listed in table order"
    );
    assert_eq!(list.total, 2);
    assert!(
        list.rows[0].entities.is_empty(),
        "repainting moved the entity off Red"
    );
    assert_eq!(
        list.rows[1].entities,
        vec![entity.0 as u64],
        "Blue owns the painted entity"
    );
}

#[test]
fn the_materials_read_reports_texture_and_entity_and_face_assignments() {
    let core = core();
    install_drawing(&core, painted_mesh_drawing());

    let list = core.materials();
    assert_eq!(list.total, 1);
    assert!(!list.truncated);
    let row = &list.rows[0];
    assert_eq!(row.name, "Red");
    assert_eq!(
        row.texture.as_deref(),
        Some(TEXTURE_KEY),
        "the document texture key is reported verbatim"
    );
    assert_eq!(row.entities, vec![7], "the whole-entity paint is listed");
    assert_eq!(row.faces.len(), 1);
    assert_eq!(row.faces[0].entity, 7);
    assert_eq!(row.faces[0].face, FACE_KEY);
}

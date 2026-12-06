//! Block fixtures for the nested-candidate contract tests: two-level nesting,
//! a paper-space INSERT, a cyclic chain, an over-deep chain and a candidate
//! budget overrun.
//!
//! Every fixture replaces the document drawing built by
//! [`application_with_document`] with a small hand-built database so the test
//! asserts exact entity ids and instance paths.

#![allow(unused_imports, unused_macros)]
use super::*;

/// Install `drawing` as the open document's drawing.
fn replace_drawing(app: &mut Application, drawing: cad_db::DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

/// Insert layers `0` and `WALLS` used by the block fixtures.
fn layers(builder: &mut DrawingDatabaseBuilder) {
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
}

/// A block-space `INSERT` member row.
fn block_insert(id: u128, block: u128, parent: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Block(cad_domain::BlockId(parent)),
        geometry: SemanticGeometry::Insert {
            block: cad_domain::BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 0,
    }
}

/// A block-space `LINE` member row on layer `0`.
fn block_line(id: u128, parent: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Block(cad_domain::BlockId(parent)),
        geometry: line((0.0, 0.0), (1.0, 0.0)),
        draw_order: 0,
    }
}

/// Top-level model `INSERT` row on layer `0`.
fn top_insert(id: u128, block: u128) -> DbEntity {
    entity(
        EntityId(id),
        "AcDbBlockReference",
        LayerId(0),
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    )
}

/// `OUTER` (block 1) contains an `INNER` (block 2) INSERT, which contains a
/// LINE. The top-level INSERT of `OUTER` sits on `WALLS`; both members are on
/// layer `0`, so the whole chain resolves to `WALLS`.
pub(crate) fn two_level_block_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    for (block, member, name) in [(1_u128, 101_u128, "OUTER"), (2_u128, 102_u128, "INNER")] {
        builder
            .insert_block(BlockDefinition {
                id: cad_domain::BlockId(block),
                entities: vec![EntityId(member)],
                dynamic_visibility: None,
            })
            .unwrap();
        builder
            .set_block_metadata(
                cad_domain::BlockId(block),
                name,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
            )
            .unwrap();
    }
    builder.insert_entity(block_insert(101, 2, 1)).unwrap();
    builder.insert_entity(block_line(102, 2)).unwrap();
    let mut top = top_insert(1, 1);
    top.layer = LayerId(3);
    builder.insert_entity(top).unwrap();
    replace_drawing(&mut app, builder.finish().unwrap());
    (app, session)
}

/// A `DOOR` block referenced from a paper layout. The member is on layer `0`
/// and the INSERT on `WALLS`.
pub(crate) fn paper_block_app() -> (Application, SessionState) {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            cad_domain::BlockId(1),
            "DOOR",
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    builder.insert_entity(block_line(100, 1)).unwrap();
    let mut insert = top_insert(3, 1);
    insert.space = SpaceId::Paper(LayoutId(1));
    insert.layer = LayerId(3);
    builder.insert_entity(insert).unwrap();
    replace_drawing(&mut app, builder.finish().unwrap());
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

/// Block 1 contains an INSERT of block 1 (a direct cycle), plus a top-level
/// LINE (id 2) the test uses as a prior selection.
pub(crate) fn cyclic_block_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    builder
        .insert_block(BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: vec![EntityId(101)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder.insert_entity(block_insert(101, 1, 1)).unwrap();
    builder
        .insert_entity(entity(
            EntityId(2),
            "AcDbLine",
            LayerId(0),
            line((0.0, 0.0), (1.0, 0.0)),
        ))
        .unwrap();
    builder.insert_entity(top_insert(1, 1)).unwrap();
    replace_drawing(&mut app, builder.finish().unwrap());
    (app, session)
}

/// A chain of `MAX_INSTANCE_DEPTH + 1` nested blocks. The INSERT that would
/// descend past the depth limit is a member of block `MAX_INSTANCE_DEPTH`.
pub(crate) fn deep_block_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    let depth = cad_db::MAX_INSTANCE_DEPTH + 1;
    for level in 0..depth {
        let block = level as u128 + 1;
        let member = 1000 + level as u128;
        builder
            .insert_block(BlockDefinition {
                id: cad_domain::BlockId(block),
                entities: vec![EntityId(member)],
                dynamic_visibility: None,
            })
            .unwrap();
        let entity = if level + 1 < depth {
            block_insert(member, block + 1, block)
        } else {
            block_line(member, block)
        };
        builder.insert_entity(entity).unwrap();
    }
    builder.insert_entity(top_insert(1, 1)).unwrap();
    replace_drawing(&mut app, builder.finish().unwrap());
    (app, session)
}

/// Block 1's member list repeats one LINE more times than the candidate budget
/// allows. The repetition is synthetic: it only needs an over-budget candidate
/// stream, not a plausible drawing.
pub(crate) fn budget_block_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    builder
        .insert_block(BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: vec![EntityId(100); crate::select_filter::MAX_QUERY_CANDIDATES + 1],
            dynamic_visibility: None,
        })
        .unwrap();
    builder.insert_entity(block_line(100, 1)).unwrap();
    builder.insert_entity(top_insert(1, 1)).unwrap();
    replace_drawing(&mut app, builder.finish().unwrap());
    (app, session)
}

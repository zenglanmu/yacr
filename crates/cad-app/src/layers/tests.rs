#![allow(unused_imports, unused_macros)]
use super::*;

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, EntityId, InstancePath, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId, Transform3,
};

fn database_with_layers() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(1),
        name: "WALLS".into(),
        visible: false,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(1),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(2),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(2),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }),
        draw_order: 1,
    })
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn rows_come_from_the_database_and_honour_the_stored_flag() {
    let db = database_with_layers();
    let rows = layer_rows(&db, &LayerOverrideSet::new());
    assert_eq!(rows.len(), 2);
    // Layer 0 is stored visible, layer 1 is stored hidden: no invention.
    assert!(rows[0].database_visible);
    assert!(!rows[1].database_visible);
    assert!(rows[0].effective_visible);
    assert!(!rows[1].effective_visible);
    assert!(!rows[1].is_overridden());
}

#[test]
fn override_can_show_a_hidden_layer_without_touching_the_database() {
    let db = database_with_layers();
    let before = db.revision();
    let mut overrides = LayerOverrideSet::new();
    overrides.set(LayerId(1), true);

    let rows = layer_rows(&db, &overrides);
    let walls = rows.iter().find(|r| r.id == LayerId(1)).unwrap();
    // Effective visibility flipped, but the stored flag is untouched.
    assert!(walls.effective_visible);
    assert!(!walls.database_visible);
    assert_eq!(walls.override_visible, Some(true));
    assert_eq!(db.revision(), before);
    assert!(!database_layer(&db, LayerId(1)).unwrap().visible);
}

#[test]
fn override_can_hide_a_visible_layer() {
    let mut overrides = LayerOverrideSet::new();
    overrides.set(LayerId(0), false);
    assert!(!overrides.effective(LayerId(0), true));
    // Clearing restores the database flag.
    overrides.remove(LayerId(0));
    assert!(overrides.effective(LayerId(0), true));
}

#[test]
fn entity_visibility_follows_the_override_set() {
    let db = database_with_layers();
    let hidden_layer_entity = db.entity(EntityId(1)).unwrap();
    let visible_layer_entity = db.entity(EntityId(2)).unwrap();

    // No override: the entity's layer visibility decides.
    let empty = LayerOverrideSet::new();
    assert!(!empty.is_entity_visible(&db, hidden_layer_entity));
    assert!(empty.is_entity_visible(&db, visible_layer_entity));

    // Override shows the hidden-layer entity without touching the DB.
    let mut shown = LayerOverrideSet::new();
    shown.set(LayerId(1), true);
    assert!(shown.is_entity_visible(&db, hidden_layer_entity));

    // Override hides the visible-layer entity; unrelated layers are safe.
    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(0), false);
    assert!(!hidden.is_entity_visible(&db, visible_layer_entity));
    assert!(!hidden.is_entity_visible(&db, hidden_layer_entity));
}

#[test]
fn restore_layers_reports_whether_anything_changed() {
    let mut overrides = LayerOverrideSet::new();
    assert!(!overrides.clear_changed());
    overrides.set(LayerId(3), false);
    assert!(overrides.clear_changed());
    assert!(overrides.is_empty());
    assert!(!overrides.clear_changed());
}

#[test]
fn fingerprint_tracks_override_state_only() {
    let a = LayerOverrideSet::new();
    let b = LayerOverrideSet::new();
    assert_eq!(a.fingerprint(), b.fingerprint());

    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(1), false);
    assert_ne!(a.fingerprint(), hidden.fingerprint());

    // Order of insertion must not affect the fingerprint (BTreeMap).
    let mut one = LayerOverrideSet::new();
    one.set(LayerId(1), false);
    one.set(LayerId(2), true);
    let mut two = LayerOverrideSet::new();
    two.set(LayerId(2), true);
    two.set(LayerId(1), false);
    assert_eq!(one.fingerprint(), two.fingerprint());
}

#[test]
fn search_filters_by_name_case_insensitively() {
    let db = database_with_layers();
    let rows = layer_rows(&db, &LayerOverrideSet::new());
    assert_eq!(filter_layer_rows(&rows, "").len(), 2);
    assert_eq!(filter_layer_rows(&rows, "wall").len(), 1);
    assert_eq!(filter_layer_rows(&rows, "WALLS")[0].id, LayerId(1));
    // A miss is an empty list, never a fabricated row.
    assert!(filter_layer_rows(&rows, "roof").is_empty());
}

#[test]
fn visible_model_entities_filters_hidden_layers() {
    let db = database_with_layers();
    // Entity 1 is on hidden layer 1, entity 2 on visible layer 0.
    let none = LayerOverrideSet::new();
    let visible = visible_model_entities(&db, &none);
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].id, EntityId(2));

    // Override layer 1 visible: both entities are now in the scene.
    let mut shown = LayerOverrideSet::new();
    shown.set(LayerId(1), true);
    assert_eq!(visible_model_entities(&db, &shown).len(), 2);

    // Override layer 0 hidden: nothing remains.
    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(0), false);
    assert!(visible_model_entities(&db, &hidden).is_empty());
}

#[test]
fn visible_model_entities_excludes_baked_hidden_entities() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in [(LayerId(0), "0", true), (LayerId(1), "HIDDEN_LAYER", false)] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible,
        })
        .unwrap();
    }
    // Entity 1 is on a visible layer but baked hidden by the source.
    let mut baked_hidden = line_on(1, SpaceId::Model, LayerId(0));
    baked_hidden.geometry = SemanticGeometry::Point(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    b.insert_entity(baked_hidden).unwrap();
    // Entity 2 is visible; entity 3 is only on the hidden layer.
    b.insert_entity(line_on(2, SpaceId::Model, LayerId(0)))
        .unwrap();
    b.insert_entity(line_on(3, SpaceId::Model, LayerId(1)))
        .unwrap();
    b.set_hidden_entities([EntityId(1)]).unwrap();
    let db = b.finish().unwrap();

    let none = LayerOverrideSet::new();
    let visible: Vec<EntityId> = visible_model_entities(&db, &none)
        .iter()
        .map(|entity| entity.id)
        .collect();
    assert_eq!(
        visible,
        vec![EntityId(2)],
        "entity 1 is baked hidden, entity 3 is on a hidden layer"
    );
    assert!(db.entity_hidden(EntityId(1)));

    // Showing the hidden layer cannot revive a baked-hidden entity.
    let mut show_layer = LayerOverrideSet::new();
    show_layer.set(LayerId(1), true);
    let visible: Vec<EntityId> = visible_model_entities(&db, &show_layer)
        .iter()
        .map(|entity| entity.id)
        .collect();
    assert_eq!(visible, vec![EntityId(2), EntityId(3)]);

    // Hiding every layer still hides the baked-hidden entity (both reasons).
    let mut all_hidden = LayerOverrideSet::new();
    all_hidden.set(LayerId(0), false);
    all_hidden.set(LayerId(1), false);
    assert!(visible_model_entities(&db, &all_hidden).is_empty());
}

#[test]
fn paged_query_is_revision_bound_and_matches_rows() {
    let db = database_with_layers();
    let query = QueryService::new();
    let request = QueryRequest {
        document: cad_domain::DocumentId(1),
        revision: Revision(0),
        request: cad_domain::RequestId(1),
        offset: 0,
        limit: 10,
    };
    let page = query_layers(&query, &db, request).unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(page.rows[0].name, "0");
    assert_eq!(page.request.revision, layer_revision(&db));
}

// ---- Layer `0` inside a block: the effective-layer rule ----

/// A line `id` on `layer` inside `space`.
fn line_on(id: u128, space: SpaceId, layer: LayerId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    }
}

/// Layers `0`(0)/BLUE(2, on)/RED(3, off) and block 9 with two members: 30 on
/// layer `0` and 31 on RED. Two model INSERTs of that block: entity 2 on
/// BLUE, entity 3 on RED.
fn database_with_a_layer_zero_block_member() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in [
        (LayerId(0), "0", true),
        (LayerId(2), "BLUE", true),
        (LayerId(3), "RED", false),
    ] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible,
        })
        .unwrap();
    }
    b.insert_block(cad_db::BlockDefinition {
        id: BlockId(9),
        entities: vec![EntityId(30), EntityId(31)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(line_on(30, SpaceId::Block(BlockId(9)), LayerId(0)))
        .unwrap();
    b.insert_entity(line_on(31, SpaceId::Block(BlockId(9)), LayerId(3)))
        .unwrap();
    for (id, layer) in [(2u128, LayerId(2)), (3, LayerId(3))] {
        let mut insert = line_on(id, SpaceId::Model, layer);
        insert.geometry = SemanticGeometry::Insert {
            block: BlockId(9),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        };
        b.insert_entity(insert).unwrap();
    }
    b.finish().unwrap()
}

fn block_member_ref(insert: u128, member: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(member),
        instance: InstancePath(vec![EntityId(insert)]),
        sub_element: None,
    }
}

#[test]
fn a_layer_zero_block_member_follows_the_insert_layer_for_visibility() {
    // The one visibility answer: a member stored on layer `0` inside an INSERT
    // is drawn/selected under the INSERT's layer, so hiding that layer hides
    // the member even though layer `0` itself is on.
    let db = database_with_a_layer_zero_block_member();
    let root = db.root_layer_scope();
    let member = block_member_ref(2, 30);
    assert_eq!(
        crate::picking::ref_visibility(
            &db,
            &LayerOverrideSet::new(),
            &crate::SelectionSet::new(),
            root,
            &member
        ),
        Some(true),
        "BLUE (the INSERT's layer) and layer 0 are both on"
    );
    assert_eq!(
        crate::picking::ref_effective_layer(&db, root, &member),
        Some(LayerId(2)),
        "the member belongs to the INSERT's layer, not to layer 0"
    );

    let mut hide_insert_layer = LayerOverrideSet::new();
    hide_insert_layer.set(LayerId(2), false);
    assert_eq!(
        crate::picking::ref_visibility(
            &db,
            &hide_insert_layer,
            &crate::SelectionSet::new(),
            root,
            &member
        ),
        Some(false),
        "hiding the INSERT's layer hides its layer-0 member"
    );
    assert!(
        hide_insert_layer.is_entity_visible(&db, db.entity(EntityId(30)).unwrap()),
        "the stored-layer predicate alone still says 'on': only the shared \
         effective-layer walk follows the INSERT"
    );

    // A member on a non-zero layer keeps its own layer: RED is off, so it is
    // hidden even though its INSERT (BLUE) is visible.
    assert_eq!(
        crate::picking::ref_visibility(
            &db,
            &LayerOverrideSet::new(),
            &crate::SelectionSet::new(),
            root,
            &block_member_ref(2, 31)
        ),
        Some(false)
    );
}

#[test]
fn a_hidden_layer_zero_does_not_hide_a_member_of_a_visible_insert() {
    // The mirror case: layer `0` itself off. The member is drawn on BLUE, so it
    // stays visible — again only through the shared walk.
    let db = database_with_a_layer_zero_block_member();
    let root = db.root_layer_scope();
    let mut hide_zero = LayerOverrideSet::new();
    hide_zero.set(LayerId(0), false);
    let member = block_member_ref(2, 30);
    assert!(!hide_zero.is_entity_visible(&db, db.entity(EntityId(30)).unwrap()));
    assert_eq!(
        crate::picking::ref_visibility(&db, &hide_zero, &crate::SelectionSet::new(), root, &member),
        Some(true),
        "the layer-0 row being off must not hide a member drawn on BLUE"
    );
    // A model-space entity stored on layer `0` has no INSERT to inherit from,
    // so the same override does hide it.
    let mut solo = block_member_ref(2, 30);
    solo.instance = InstancePath::default();
    assert_eq!(
        crate::picking::ref_visibility(&db, &hide_zero, &crate::SelectionSet::new(), root, &solo),
        Some(false),
        "no containing INSERT means no inheritance"
    );
}

#[test]
fn an_unresolvable_instance_step_reports_no_visibility_answer() {
    // Never fabricate `true`/`false` for a ref whose path does not resolve.
    let db = database_with_a_layer_zero_block_member();
    let reference = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(30),
        instance: InstancePath(vec![EntityId(999)]),
        sub_element: None,
    };
    assert_eq!(
        crate::picking::ref_visibility(
            &db,
            &LayerOverrideSet::new(),
            &crate::SelectionSet::new(),
            db.root_layer_scope(),
            &reference
        ),
        None
    );
    assert!(!crate::picking::ref_is_visible(
        &db,
        &LayerOverrideSet::new(),
        &crate::SelectionSet::new(),
        &reference
    ));
}

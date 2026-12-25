//! Construction-geometry dashed display (minor 81 `render_attributes.construction`).
//!
//! The representation layer replaces the resolved linetype with the fixed
//! construction dash `[4.0, -2.0]` when `construction == true`, keeping the
//! resolved `linetype_scale`. It never changes the stored entity linetype, and
//! block-instance members go through the same entity expansion.

use super::*;
use cad_db::LinetypePattern;

fn construction_attrs(linetype_scale: f64) -> EntityRenderAttributes {
    // `ByLayer` resolves through the entity's own stored scale (an `Explicit`
    // variant's embedded scale stays authoritative and would ignore this field).
    let mut attributes = attrs_linetype(EntityLineType::ByLayer);
    attributes.linetype_scale = linetype_scale;
    attributes.construction = true;
    attributes
}

fn line_db_with(line: DbEntity, attributes: EntityRenderAttributes) -> cad_db::DrawingDatabase {
    let mut b = empty_db();
    let id = line.id;
    b.insert_entity(line).unwrap();
    b.set_entity_render_attributes(id, attributes).unwrap();
    b.finish().unwrap()
}

#[test]
fn construction_line_is_dashed_while_an_ordinary_line_stays_continuous() {
    let registry = ProviderRegistry::with_default_provider();
    let line = line_entity(1, SpaceId::Model, p(0.0, 0.0), p(10.0, 0.0));
    let ordinary = line_db(
        line_entity(1, SpaceId::Model, p(0.0, 0.0), p(10.0, 0.0)),
        EntityLineType::Explicit {
            name: "Continuous".into(),
            pattern: LinetypePattern::continuous(),
            scale: 1.0,
        },
    );
    let ordinary_rep = registry
        .build_expanded(&ordinary, ordinary.entity(EntityId(1)).unwrap(), &context())
        .unwrap();
    assert_eq!(line_primitives(&ordinary_rep).len(), 1);

    let dashed = line_db_with(line, construction_attrs(1.0));
    let rep = registry
        .build_expanded(&dashed, dashed.entity(EntityId(1)).unwrap(), &context())
        .unwrap();
    let runs = line_primitives(&rep);
    assert!(
        runs.len() > 1,
        "a construction line must be split into dashes"
    );
    assert_eq!(rep.completeness, Completeness::Complete);
    assert_eq!(rep.fragments[0].linetype.elements, vec![4.0, -2.0]);
    assert!(!rep.fragments[0].linetype_unresolved);
}

#[test]
fn construction_keeps_the_resolved_linetype_scale() {
    let registry = ProviderRegistry::with_default_provider();
    let line = line_entity(1, SpaceId::Model, p(0.0, 0.0), p(10.0, 0.0));
    let db = line_db_with(line, construction_attrs(2.0));
    let rep = registry
        .build_expanded(&db, db.entity(EntityId(1)).unwrap(), &context())
        .unwrap();
    assert_eq!(rep.fragments[0].linetype.elements, vec![4.0, -2.0]);
    assert_eq!(rep.fragments[0].linetype_scale, 2.0);
    // Scale 2 -> dash 8 / gap 4 over 10 units -> 1 dash (unlike scale 1's 2).
    assert_eq!(line_primitives(&rep).len(), 1);
}

#[test]
fn construction_circle_leaves_the_sdf_path_and_is_chord_dashed() {
    let registry = ProviderRegistry::with_default_provider();
    let circle = circle_geometry(p(0.0, 0.0), 5.0);
    let mut b = empty_db();
    let line = curve_entity(11, "AcDbCircle", circle);
    b.insert_entity(line).unwrap();
    b.set_entity_render_attributes(EntityId(11), construction_attrs(1.0))
        .unwrap();
    let db = b.finish().unwrap();
    let rep = registry
        .build_expanded(&db, db.entity(EntityId(11)).unwrap(), &context())
        .unwrap();
    assert!(
        emitted_conics(&rep).is_empty(),
        "a dashed construction circle cannot travel as a continuous SDF conic"
    );
    let runs = line_primitives(&rep);
    assert!(runs.len() > 1, "the chord circle must be dash-subdivided");
    assert!(rep
        .fragments
        .iter()
        .all(|fragment| fragment.linetype.elements == vec![4.0, -2.0]));
}

#[test]
fn construction_inside_an_insert_is_also_dashed() {
    let registry = ProviderRegistry::with_default_provider();
    let mut b = empty_db();
    b.insert_block(BlockDefinition {
        id: BlockId(5),
        entities: vec![EntityId(12)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(line_entity(
        12,
        SpaceId::Block(BlockId(5)),
        p(0.0, 0.0),
        p(10.0, 0.0),
    ))
    .unwrap();
    b.set_entity_render_attributes(EntityId(12), construction_attrs(1.0))
        .unwrap();
    b.insert_entity(insert_entity(2, SpaceId::Model, 5, 0.0))
        .unwrap();
    let db = b.finish().unwrap();
    let rep = registry
        .build_expanded(&db, db.entity(EntityId(2)).unwrap(), &context())
        .unwrap();
    assert!(
        line_primitives(&rep).len() > 1,
        "a construction entity inside a block must be dashed too"
    );
}

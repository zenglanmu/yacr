#![allow(unused_imports, unused_macros)]
use super::*;

/// Attributes for a layer with this linetype name and stored weight.
pub(crate) fn layer_attributes(linetype: &str, lineweight: LayerLineWeight) -> LayerAttributes {
    LayerAttributes {
        linetype: linetype.into(),
        lineweight,
        ..LayerAttributes::default()
    }
}
/// Insert a layer row plus its stored attributes.
pub(crate) fn add_layer(
    builder: &mut DrawingDatabaseBuilder,
    id: u128,
    name: &str,
    attributes: LayerAttributes,
) -> LayerId {
    builder
        .insert_layer(Layer {
            id: LayerId(id),
            name: name.into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(id), attributes)
        .unwrap();
    LayerId(id)
}
/// Insert a named linetype row in the drawing's table.
pub(crate) fn add_linetype(
    builder: &mut DrawingDatabaseBuilder,
    id: u128,
    name: &str,
    elements: &[f64],
) {
    builder
        .insert_linetype(DbLineType {
            id: LinetypeId(id),
            name: name.into(),
            pattern: LinetypePattern::from_elements(elements.iter().copied()),
            complex: false,
        })
        .unwrap();
}
/// A model-space line on `layer`.
pub(crate) fn line_on_layer(id: u128, layer: LayerId) -> DbEntity {
    let mut entity = line_entity(id, SpaceId::Model, p(0.0, 0.0), p(10.0, 0.0));
    entity.layer = layer;
    entity
}
/// Store this entity's import attributes: symbolic linetype + lineweight.
pub(crate) fn set_symbolic(builder: &mut DrawingDatabaseBuilder, id: u128, source: EntityLineType) {
    set_style(builder, id, source, EntityLineWeight::ByLayer);
}
/// Store this entity's import attributes with an explicit provenance per field.
pub(crate) fn set_style(
    builder: &mut DrawingDatabaseBuilder,
    id: u128,
    linetype: EntityLineType,
    lineweight: EntityLineWeight,
) {
    builder
        .set_entity_render_attributes(
            EntityId(id),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::Explicit(1.0),
                color: cad_db::EntityColor::Explicit([1, 2, 3]),
                lineweight,
                linetype,
                ..Default::default()
            },
        )
        .unwrap();
}
/// Store this entity's import attributes plus the entity's own linetype scale
/// (the source's DXF group `48`), which is independent of the linetype variant.
pub(crate) fn set_style_with_scale(
    builder: &mut DrawingDatabaseBuilder,
    id: u128,
    linetype: EntityLineType,
    linetype_scale: f64,
) {
    builder
        .set_entity_render_attributes(
            EntityId(id),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::Explicit(1.0),
                color: cad_db::EntityColor::Explicit([1, 2, 3]),
                lineweight: EntityLineWeight::ByLayer,
                linetype,
                linetype_scale,
                ..Default::default()
            },
        )
        .unwrap();
}
pub(crate) fn expand(db: &DrawingDatabase, id: u128) -> DisplayRepresentation {
    ProviderRegistry::with_default_provider()
        .build_expanded(db, db.entity(EntityId(id)).unwrap(), &context())
        .unwrap()
}
#[test]
pub(crate) fn by_layer_lineweight_resolves_from_the_owning_layer_row() {
    let mut b = empty_db();
    // The importer stores the source's 1/100 mm integer, so 35 -> exactly 0.35.
    let thin = add_layer(
        &mut b,
        1,
        "THIN",
        layer_attributes("Continuous", LayerLineWeight::Hundredths(35)),
    );
    let hairline = add_layer(
        &mut b,
        2,
        "HAIRLINE",
        layer_attributes("Continuous", LayerLineWeight::Hundredths(0)),
    );
    // DXF 370 = -3 on the layer: a real value, the documented default weight.
    let by_default = add_layer(
        &mut b,
        3,
        "BYDEFAULT",
        layer_attributes("Continuous", LayerLineWeight::Default),
    );
    // DXF 370 = -1 on a *layer* is degenerate: the layer has no weight to give.
    let no_weight = add_layer(
        &mut b,
        4,
        "NOWEIGHT",
        layer_attributes("Continuous", LayerLineWeight::ByLayer),
    );
    for (id, layer) in [
        (10u128, thin),
        (11, hairline),
        (12, by_default),
        (13, no_weight),
    ] {
        b.insert_entity(line_on_layer(id, layer)).unwrap();
        set_symbolic(&mut b, id, EntityLineType::ByLayer);
    }
    let db = b.finish().unwrap();

    let thin_fragment = &expand(&db, 10).fragments[0];
    assert_eq!(thin_fragment.lineweight, 0.35);
    assert!(
        !thin_fragment.lineweight_unresolved,
        "a weight read from the layer row is a resolved value"
    );

    assert_eq!(expand(&db, 11).fragments[0].lineweight, 0.0);
    assert!(!expand(&db, 11).fragments[0].lineweight_unresolved);

    let default_fragment = &expand(&db, 12).fragments[0];
    assert_eq!(default_fragment.lineweight, DEFAULT_LINEWEIGHT_MM);
    assert!(
        !default_fragment.lineweight_unresolved,
        "the layer's own `Default` (-3) is a value the source really carries"
    );

    let nothing_fragment = &expand(&db, 13).fragments[0];
    assert_eq!(nothing_fragment.lineweight, DEFAULT_LINEWEIGHT_MM);
    assert!(
        nothing_fragment.lineweight_unresolved,
        "a layer whose own lineweight is ByLayer has no value to give"
    );
}
#[test]
pub(crate) fn by_layer_linetype_resolves_the_layer_pattern_from_the_linetype_table() {
    let mut b = empty_db();
    // The layer stores a *name*; the pattern lives in the drawing's table.
    add_linetype(&mut b, 1, "DASHED", &[2.0, -1.0]);
    let dashed = add_layer(
        &mut b,
        1,
        "DASHED-LAYER",
        layer_attributes("DASHED", LayerLineWeight::Hundredths(35)),
    );
    b.insert_entity(line_on_layer(20, dashed)).unwrap();
    set_symbolic(&mut b, 20, EntityLineType::ByLayer);
    let db = b.finish().unwrap();

    let rep = expand(&db, 20);
    let fragment = &rep.fragments[0];
    assert_eq!(fragment.linetype.elements, vec![2.0, -1.0]);
    assert!(
        !fragment.linetype_unresolved,
        "the layer's named pattern is a resolved value"
    );
    // And the dashes are really drawn: a 10-unit line with a 2/1 pattern.
    assert!(
        line_primitives(&rep).len() > 1,
        "the resolved layer linetype must subdivide the line"
    );
    assert_eq!(rep.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn by_layer_linetype_name_absent_from_the_table_is_continuous_and_unresolved() {
    let mut b = empty_db();
    // The layer names a linetype this drawing does not define: no pattern can be
    // resolved, so the line is continuous and the fragment says so.
    let ghost = add_layer(
        &mut b,
        1,
        "GHOST",
        layer_attributes("GHOSTLINE", LayerLineWeight::Hundredths(35)),
    );
    b.insert_entity(line_on_layer(21, ghost)).unwrap();
    set_symbolic(&mut b, 21, EntityLineType::ByLayer);
    let db = b.finish().unwrap();

    let rep = expand(&db, 21);
    assert_eq!(line_primitives(&rep).len(), 1);
    assert!(rep.fragments[0].linetype.is_continuous());
    assert!(
        rep.fragments[0].linetype_unresolved,
        "an undefined layer linetype name is never turned into invented dashes"
    );
}
#[test]
pub(crate) fn a_missing_layer_attribute_row_uses_the_documented_defaults() {
    // A row inserted with no attribute set at all: `layer_attributes` documents
    // `LayerAttributes::default()` (Continuous, ByLayer weight) for it. The
    // default therefore comes from the existing fallback, not a second one.
    let documented = LayerAttributes::default();
    assert_eq!(documented.linetype, "Continuous");
    assert_eq!(
        documented.lineweight,
        LayerLineWeight::ByLayer,
        "the default row itself carries no weight"
    );

    // (a) The drawing defines `Continuous`, so the layer's name resolves.
    let mut b = empty_db();
    b.insert_layer(Layer {
        id: LayerId(4),
        name: "NO-ROW".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(line_on_layer(22, LayerId(4))).unwrap();
    set_symbolic(&mut b, 22, EntityLineType::ByLayer);
    add_linetype(&mut b, 1, "Continuous", &[]);
    let db = b.finish().unwrap();

    let fragment = &expand(&db, 22).fragments[0];
    assert!(fragment.linetype.is_continuous());
    assert!(
        !fragment.linetype_unresolved,
        "`Continuous` is defined by the table, so the name resolves"
    );
    // The default row's own lineweight is symbolic, so the weight falls back to
    // the documented millimetres and is flagged rather than claimed.
    assert_eq!(fragment.lineweight, DEFAULT_LINEWEIGHT_MM);
    assert!(fragment.lineweight_unresolved);

    // (b) A drawing whose table does not define `Continuous` still invents no
    // pattern: continuous, flagged.
    let mut b = empty_db();
    b.insert_layer(Layer {
        id: LayerId(5),
        name: "NO-ROW-NO-TABLE".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(line_on_layer(23, LayerId(5))).unwrap();
    set_symbolic(&mut b, 23, EntityLineType::ByLayer);
    let db = b.finish().unwrap();

    let no_table_fragment = &expand(&db, 23).fragments[0];
    assert!(no_table_fragment.linetype.is_continuous());
    assert!(
        no_table_fragment.linetype_unresolved,
        "a drawing that does not define `Continuous` cannot resolve the name"
    );
    assert_eq!(no_table_fragment.lineweight, DEFAULT_LINEWEIGHT_MM);
    assert!(no_table_fragment.lineweight_unresolved);
}
#[test]
pub(crate) fn explicit_linetype_and_lineweight_are_untouched_by_the_layer_table() {
    let mut b = empty_db();
    add_linetype(&mut b, 1, "DASHED", &[2.0, -1.0]);
    let dashed = add_layer(
        &mut b,
        1,
        "DASHED-LAYER",
        layer_attributes("DASHED", LayerLineWeight::Hundredths(35)),
    );
    b.insert_entity(line_on_layer(24, dashed)).unwrap();
    let stored = EntityLineType::Explicit {
        name: "DOTTED".into(),
        pattern: LinetypePattern::from_elements([0.5, -0.5]),
        scale: 2.5,
    };
    b.set_entity_render_attributes(
        EntityId(24),
        EntityRenderAttributes {
            clip: None,
            transparency: EntityTransparency::Explicit(1.0),
            color: cad_db::EntityColor::Explicit([1, 2, 3]),
            lineweight: EntityLineWeight::Explicit(0.13),
            linetype: stored.clone(),
            ..Default::default()
        },
    )
    .unwrap();
    let db = b.finish().unwrap();

    let fragment = &expand(&db, 24).fragments[0];
    // Byte-identical: the layer's pattern/weight never replaces an explicit one.
    let EntityLineType::Explicit { pattern, scale, .. } = &stored else {
        panic!("the fixture stores an explicit linetype");
    };
    assert_eq!(&fragment.linetype, pattern);
    assert!(!fragment.linetype_unresolved);
    assert_eq!(fragment.linetype_scale, *scale as f32);
    assert_eq!(fragment.lineweight, 0.13);
    assert!(!fragment.lineweight_unresolved);
}
#[test]
pub(crate) fn editing_a_layer_linetype_and_lineweight_changes_both_with_no_entity_write() {
    let mut b = empty_db();
    add_linetype(&mut b, 1, "DASHED", &[2.0, -1.0]);
    add_linetype(&mut b, 2, "DASHDOT", &[1.0, -1.0, 0.0, -1.0]);
    let walls = add_layer(
        &mut b,
        1,
        "WALLS",
        layer_attributes("DASHED", LayerLineWeight::Hundredths(35)),
    );
    b.insert_entity(line_on_layer(25, walls)).unwrap();
    set_symbolic(&mut b, 25, EntityLineType::ByLayer);
    let mut db = b.finish().unwrap();

    let before = expand(&db, 25);
    assert_eq!(before.fragments[0].linetype.elements, vec![2.0, -1.0]);
    assert_eq!(before.fragments[0].lineweight, 0.35);

    let entity_before = db.entity(EntityId(25)).unwrap().clone();
    let revision_before = db.revision();

    // The same post-import write `SETLAYERPROPERTY linetype/lineweight`
    // performs.
    let change_set = db
        .set_layer_attributes(
            walls,
            layer_attributes("DASHDOT", LayerLineWeight::Hundredths(50)),
            TransactionId(1),
            "SETLAYERPROPERTY linetype lineweight",
        )
        .expect("a layer style edit is allowed");
    assert!(
        change_set.changes.is_empty(),
        "a layer edit publishes no object change: {:?}",
        change_set.changes
    );
    assert_eq!(
        db.entity(EntityId(25)).unwrap(),
        &entity_before,
        "the entity row (including its revision) is untouched"
    );
    assert_eq!(db.revision(), Revision(revision_before.0 + 1));

    // Same stored attributes on the entity, new layer style: no re-import, no
    // entity update.
    let after = expand(&db, 25);
    assert_eq!(
        after.fragments[0].linetype.elements,
        vec![1.0, -1.0, 0.0, -1.0]
    );
    assert_eq!(after.fragments[0].lineweight, 0.5);
    assert!(!after.fragments[0].linetype_unresolved);
    assert!(!after.fragments[0].lineweight_unresolved);
}

//! `XREFOVERRIDE` contracts for the open-time splice and the runtime merge
//! plans.
//!
//! With `XREFOVERRIDE = 1`, entities merged from a referenced drawing are
//! treated as if their colour, linetype, lineweight and transparency were
//! ByLayer; with `0` (the initial/default value) their explicit properties are
//! kept. Layer ownership, geometry, linetype scale, host entities and xref
//! layer rows are never changed by the conversion.

use super::*;

use crate::{
    load_runtime_xref, plan_xref_attach, plan_xref_merge, XrefAttachJob, XrefMergeJob,
    XrefMergeOutcome,
};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, EntityColor,
    EntityLineType, EntityLineWeight, EntityRenderAttributes, EntityTransparency,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, LayerLineWeight,
};
use cad_domain::{BlockId, EntityId, LayerId, ObjectId, Point3, SemanticGeometry, SpaceId};

const EXPLICIT_SCALE: f64 = 2.5;

fn add_named_linetype(document: &mut acadrust::CadDocument, name: &str) {
    if document.line_types.get(name).is_some() {
        return;
    }
    let mut linetype = acadrust::tables::LineType::new(name);
    linetype.handle = document.allocate_handle();
    linetype.elements = vec![acadrust::tables::LineTypeElement {
        length: 0.5,
        complex: None,
    }];
    linetype.pattern_length = 0.5;
    document.line_types.add_or_replace(linetype);
}

/// Append a LINE carrying explicit colour, linetype, lineweight, transparency
/// and linetype scale. `owner` makes it a block member.
fn append_explicit_line(
    document: &mut acadrust::CadDocument,
    layer: &str,
    owner: Option<acadrust::Handle>,
    y: f64,
) -> acadrust::Handle {
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, y, 0.0);
    line.end = acadrust::types::Vector3::new(1.0, y, 0.0);
    line.common.layer = layer.to_string();
    line.common.color = acadrust::Color::Index(1);
    line.common.linetype = "DASHED".to_string();
    line.common.line_weight = acadrust::LineWeight::Value(50);
    line.common.transparency = acadrust::Transparency::new(128);
    line.common.linetype_scale = EXPLICIT_SCALE;
    if let Some(owner) = owner {
        line.common.owner_handle = owner;
    }
    document
        .add_entity(acadrust::EntityType::Line(line))
        .expect("add explicit line")
}

fn source_layer(document: &mut acadrust::CadDocument, name: &str) {
    add_layer(document, name, acadrust::Color::Index(3));
    let layer = document.layers.get_mut(name).expect("source layer");
    layer.color = acadrust::Color::Index(3);
    layer.line_type = "DASHED".into();
    layer.line_weight = acadrust::LineWeight::Value(50);
    layer.transparency = acadrust::Transparency::new(100);
}

/// Host with one explicit model line and an xref `SITE`; the referenced
/// `site.dxf` has an explicit model line, an explicit block member and a
/// nested xref `NEST` whose `nested.dxf` has an explicit model line.
fn explicit_fixture() -> (
    acadrust::CadDocument,
    acadrust::CadDocument,
    acadrust::CadDocument,
) {
    let mut host = host_with_xref(
        "SITE",
        XrefSpec {
            path: "site.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    add_layer(&mut host, "HOST", acadrust::Color::Index(5));
    append_explicit_line(&mut host, "HOST", None, 9.0);

    let mut site = acadrust::CadDocument::new();
    add_named_linetype(&mut site, "DASHED");
    source_layer(&mut site, "WALLS");
    append_explicit_line(&mut site, "WALLS", None, 0.0);
    let part = add_block(&mut site, "PART");
    append_explicit_line(&mut site, "WALLS", Some(part), 3.0);
    add_model_insert(&mut site, "PART", acadrust::types::Vector3::ZERO);
    add_xref_block(
        &mut site,
        "NEST",
        XrefSpec {
            path: "nested.dxf",
            ..XrefSpec::default()
        },
    );
    add_model_insert(&mut site, "NEST", acadrust::types::Vector3::ZERO);

    let mut nested = acadrust::CadDocument::new();
    source_layer(&mut nested, "DEEP");
    append_explicit_line(&mut nested, "DEEP", None, 5.0);
    (host, site, nested)
}

fn import_fixture(enabled: bool) -> ImportedDrawing {
    let (host, site, nested) = explicit_fixture();
    let source = Arc::new(MemorySource::new(&[
        ("site.dxf", dxf_bytes(&site)),
        ("nested.dxf", dxf_bytes(&nested)),
    ]));
    let options = options(source).with_xref_override(enabled);
    run_import(&host, Some(Arc::new(options))).expect("import succeeds")
}

fn line_member(drawing: &ImportedDrawing, block_name: &str, y: f64) -> EntityId {
    let block = block_named(drawing, block_name);
    block
        .entities
        .iter()
        .copied()
        .find(|id| {
            matches!(
                &entity(drawing, *id).geometry,
                SemanticGeometry::Line { start, .. } if (start.y - y).abs() < 1e-9
            )
        })
        .unwrap_or_else(|| panic!("line at y={y} in block {block_name}"))
}

fn model_line(drawing: &ImportedDrawing, y: f64) -> EntityId {
    drawing
        .database
        .entities()
        .find(|candidate| {
            candidate.space == SpaceId::Model
                && matches!(
                    &candidate.geometry,
                    SemanticGeometry::Line { start, .. } if (start.y - y).abs() < 1e-9
                )
        })
        .map(|candidate| candidate.id)
        .unwrap_or_else(|| panic!("model line at y={y}"))
}

fn layer_id_named(database: &DrawingDatabase, name: &str) -> LayerId {
    database
        .layers()
        .find(|layer| layer.name == name)
        .map(|layer| layer.id)
        .unwrap_or_else(|| panic!("layer '{name}' exists"))
}

fn assert_by_layer(attributes: &EntityRenderAttributes) {
    assert_eq!(attributes.color, EntityColor::ByLayer);
    assert_eq!(attributes.linetype, EntityLineType::ByLayer);
    assert_eq!(attributes.lineweight, EntityLineWeight::ByLayer);
    assert_eq!(attributes.transparency, EntityTransparency::ByLayer);
    assert_eq!(attributes.linetype_scale, EXPLICIT_SCALE);
}

fn assert_explicit(attributes: &EntityRenderAttributes) {
    assert!(matches!(&attributes.color, EntityColor::Explicit(_)));
    assert!(attributes.linetype.is_explicit());
    assert!(matches!(
        &attributes.lineweight,
        EntityLineWeight::Explicit(_)
    ));
    assert!(matches!(
        &attributes.transparency,
        EntityTransparency::Explicit(_)
    ));
    assert_eq!(attributes.linetype_scale, EXPLICIT_SCALE);
}

#[test]
pub(crate) fn open_import_xref_override_forces_imported_members_to_by_layer() {
    for enabled in [false, true] {
        let drawing = import_fixture(enabled);
        let site_line = line_member(&drawing, "SITE", 0.0);
        let part_line = line_member(&drawing, "SITE$0$PART", 3.0);
        let nested_line = line_member(&drawing, "SITE$0$NEST", 5.0);

        // The owning xref layer is preserved and is the namespaced row.
        assert_eq!(
            entity(&drawing, site_line).layer,
            layer_id_named(&drawing.database, "SITE|WALLS")
        );
        assert_eq!(
            entity(&drawing, part_line).layer,
            layer_id_named(&drawing.database, "SITE|WALLS")
        );
        assert_eq!(
            entity(&drawing, nested_line).layer,
            layer_id_named(&drawing.database, "SITE|NEST|DEEP")
        );

        for id in [site_line, part_line, nested_line] {
            let attributes = drawing.database.entity_render_attributes(id);
            if enabled {
                assert_by_layer(&attributes);
            } else {
                assert_explicit(&attributes);
            }
        }

        // A host entity is never touched.
        let host_attributes = drawing
            .database
            .entity_render_attributes(model_line(&drawing, 9.0));
        assert_eq!(host_attributes.color, EntityColor::Explicit([255, 0, 0]));
        assert!(host_attributes.linetype.is_explicit());
        assert!(matches!(
            &host_attributes.lineweight,
            EntityLineWeight::Explicit(_)
        ));
        assert!(matches!(
            &host_attributes.transparency,
            EntityTransparency::Explicit(_)
        ));
        assert_eq!(host_attributes.linetype_scale, EXPLICIT_SCALE);
    }
}

#[test]
pub(crate) fn xref_override_does_not_change_xref_layer_rows_or_host_entities() {
    let off = import_fixture(false);
    let on = import_fixture(true);
    let xref_rows = |drawing: &ImportedDrawing| -> Vec<(String, LayerAttributes)> {
        drawing
            .database
            .layers()
            .filter(|layer| drawing.database.layer_attributes(layer.id).xref_dependent)
            .map(|layer| {
                (
                    layer.name.clone(),
                    drawing.database.layer_attributes(layer.id),
                )
            })
            .collect()
    };
    assert_eq!(xref_rows(&off), xref_rows(&on));
    // The referenced layer's own attributes survive under XREFOVERRIDE = 1.
    let walls = on
        .database
        .layers()
        .find(|layer| layer.name == "SITE|WALLS")
        .expect("namespaced WALLS layer");
    let attributes = on.database.layer_attributes(walls.id);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [0, 255, 0]);
    assert_eq!(attributes.linetype, "DASHED");
    assert_eq!(attributes.lineweight, LayerLineWeight::Hundredths(50));

    let off_host = off.database.entity_render_attributes(model_line(&off, 9.0));
    let on_host = on.database.entity_render_attributes(model_line(&on, 9.0));
    assert_eq!(off_host, on_host);
}

#[test]
pub(crate) fn default_xref_options_keep_explicit_xref_attributes() {
    let (host, site, nested) = explicit_fixture();
    let source = Arc::new(MemorySource::new(&[
        ("site.dxf", dxf_bytes(&site)),
        ("nested.dxf", dxf_bytes(&nested)),
    ]));
    let options = options(source);
    assert!(!options.xref_override, "XREFOVERRIDE defaults to 0");
    let drawing = run_import(&host, Some(Arc::new(options))).expect("import succeeds");
    assert_explicit(
        &drawing
            .database
            .entity_render_attributes(line_member(&drawing, "SITE", 0.0)),
    );
}

fn runtime_line_entity(id: u128, layer: LayerId, space: SpaceId, order: i64) -> DbEntity {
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
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

fn runtime_insert_entity(id: u128, block: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

fn runtime_reload_host() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(0), LayerAttributes::default())
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "SITE", Point3::default())
        .unwrap();
    builder
        .insert_entity(runtime_line_entity(
            10,
            LayerId(0),
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(runtime_insert_entity(1, 1, 1))
        .unwrap();
    builder
        .insert_external_reference(ExternalReference {
            name: "SITE".into(),
            raw_path: "site.dxf".into(),
            resolved_path: Some("/drawings/site.dxf".into()),
            block: Some(BlockId(1)),
            overlay: false,
            depth: 0,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type: None,
        })
        .unwrap();
    builder.finish().expect("host")
}

fn runtime_source_drawing() -> ImportedDrawing {
    let (_, site, nested) = explicit_fixture();
    let source = Arc::new(MemorySource::new(&[
        ("site.dxf", dxf_bytes(&site)),
        ("nested.dxf", dxf_bytes(&nested)),
    ]));
    let options = Arc::new(options(source));
    load_runtime_xref("site.dxf", Some(&options), None)
        .expect("runtime source loads")
        .drawing
}

fn outcome_line(outcome: &XrefMergeOutcome, y: f64) -> &DbEntity {
    outcome
        .entity_rows
        .iter()
        .find(|candidate| {
            matches!(
                &candidate.geometry,
                SemanticGeometry::Line { start, .. } if (start.y - y).abs() < 1e-9
            )
        })
        .unwrap_or_else(|| panic!("merged line at y={y}"))
}

fn outcome_attributes(outcome: &XrefMergeOutcome, id: EntityId) -> EntityRenderAttributes {
    outcome
        .display_states
        .iter()
        .find(|(candidate, _)| *candidate == id)
        .map(|(_, state)| state.attributes.clone())
        .unwrap_or_else(|| panic!("display state for {id:?}"))
}

fn assert_merged_members(outcome: &XrefMergeOutcome, enabled: bool) {
    for y in [0.0, 3.0, 5.0] {
        let entity = outcome_line(outcome, y);
        let attributes = outcome_attributes(outcome, entity.id);
        if enabled {
            assert_by_layer(&attributes);
        } else {
            assert_explicit(&attributes);
        }
        assert_ne!(entity.layer, LayerId(0), "the xref layer is a new row");
    }
    let walls = outcome
        .new_layers
        .iter()
        .find(|row| row.layer.name == "SITE|WALLS")
        .expect("new xref layer SITE|WALLS");
    assert!(walls.attributes.xref_dependent);
    assert_eq!(walls.attributes.color.rgb, [0, 255, 0]);
    assert_eq!(walls.attributes.linetype, "DASHED");
    assert_eq!(outcome_line(outcome, 0.0).layer, walls.layer.id);
    assert_eq!(outcome_line(outcome, 3.0).layer, walls.layer.id);
    let deep = outcome
        .new_layers
        .iter()
        .find(|row| row.layer.name == "SITE|NEST|DEEP")
        .expect("new nested xref layer SITE|NEST|DEEP");
    assert_eq!(outcome_line(outcome, 5.0).layer, deep.layer.id);
}

fn plan_reload(enabled: bool) -> XrefMergeOutcome {
    let host = runtime_reload_host();
    let job = XrefMergeJob {
        replace: host
            .plan_xref_replace("SITE", "reload")
            .expect("replace plan"),
        drawing: runtime_source_drawing(),
        new_raw_path: "site.dxf".into(),
        resolved_path: "/drawings/site.dxf".into(),
        path_type: None,
        visretain: true,
        visretain_mode: 0,
        xref_override: enabled,
    };
    plan_xref_merge(&host, "reload", &[job]).expect("merge plan")
}

fn plan_attach(enabled: bool) -> XrefMergeOutcome {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(0), LayerAttributes::default())
        .unwrap();
    let host = builder.finish().expect("host");
    let job = XrefAttachJob {
        name: "SITE".into(),
        overlay: false,
        new_raw_path: "site.dxf".into(),
        resolved_path: "/drawings/site.dxf".into(),
        path_type: None,
        visretain: true,
        visretain_mode: 0,
        xref_override: enabled,
        drawing: runtime_source_drawing(),
        placement_layer: LayerId(0),
        placement_transform: Transform3::identity(),
    };
    plan_xref_attach(&host, "attach", &[job]).expect("attach plan")
}

#[test]
pub(crate) fn runtime_reload_xref_override_switches_members_between_by_layer_and_explicit() {
    let mut layer_rows = Vec::new();
    for enabled in [false, true] {
        let outcome = plan_reload(enabled);
        assert_merged_members(&outcome, enabled);
        let target = outcome
            .target_block_rows
            .first()
            .expect("target block updated");
        assert_eq!(target.0, BlockId(1));
        assert!(
            target.2.definition.entities.len() >= 3,
            "target members kept"
        );
        assert!(outcome.block_rows.iter().any(|(_, _, row)| {
            row.metadata
                .as_ref()
                .is_some_and(|metadata| metadata.name == "SITE$0$NEST")
        }));
        layer_rows.push(
            outcome
                .new_layers
                .iter()
                .map(|row| (row.layer.name.clone(), row.attributes.clone()))
                .collect::<Vec<_>>(),
        );
        layer_rows.last_mut().unwrap().sort_by(|a, b| a.0.cmp(&b.0));
    }
    assert_eq!(
        layer_rows[0], layer_rows[1],
        "xref layer rows are independent of XREFOVERRIDE"
    );
}

#[test]
pub(crate) fn runtime_attach_xref_override_switches_members_between_by_layer_and_explicit() {
    let mut layer_rows = Vec::new();
    for enabled in [false, true] {
        let outcome = plan_attach(enabled);
        assert_merged_members(&outcome, enabled);
        // The new target xref block owns the merged members, including the
        // nested xref member in its own namespaced block.
        let target = outcome
            .block_rows
            .iter()
            .find(|(_, before, row)| {
                before.is_none()
                    && row
                        .metadata
                        .as_ref()
                        .is_some_and(|metadata| metadata.name == "SITE")
            })
            .expect("new target block row");
        assert!(target.2.definition.entities.len() >= 3);
        assert!(outcome.xref_rows.iter().any(|(name, before, row)| {
            name.as_str() == "SITE"
                && before.is_none()
                && row.block == Some(target.0)
                && row.status == ExternalReferenceStatus::Loaded
        }));
        // The host placement INSERT is not an imported member and keeps the
        // default ByLayer attributes.
        let placement = outcome
            .entity_rows
            .iter()
            .find(|candidate| {
                candidate.space == SpaceId::Model
                    && matches!(&candidate.geometry, SemanticGeometry::Insert { .. })
            })
            .expect("placement INSERT");
        assert_eq!(placement.space, SpaceId::Model);
        assert_eq!(placement.layer, LayerId(0));
        assert_eq!(
            outcome_attributes(&outcome, placement.id),
            EntityRenderAttributes::default()
        );
        layer_rows.push(
            outcome
                .new_layers
                .iter()
                .map(|row| (row.layer.name.clone(), row.attributes.clone()))
                .collect::<Vec<_>>(),
        );
        layer_rows.last_mut().unwrap().sort_by(|a, b| a.0.cmp(&b.0));
    }
    assert_eq!(
        layer_rows[0], layer_rows[1],
        "xref layer rows are independent of XREFOVERRIDE"
    );
}

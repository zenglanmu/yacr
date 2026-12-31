//! Decomposed annotative block references, dimensions and hatches: 0.7.0's
//! reader rebuilds the object from its down-save INSERT before the connector
//! sees it. The connector must import the rebuilt entity, mark it annotative
//! and keep its base geometry with a named `Partial` -- never claim exact
//! per-scale placement.

use super::reader_rewrites::*;
use super::*;

use acadrust::entities::{Dimension, DimensionLinear, Insert};
use acadrust::tables::DimStyle;
use acadrust::types::{Handle, Vector3};
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use acadrust::{CadDocument, EntityType};

/// The decomposition INSERT that replaces the annotative object in a
/// down-save: anonymous block `*X1`, marker XDATA, listed in
/// `ACDB_RECOMPOSE_DATA`.
fn decomposition_insert(doc: &mut CadDocument, block_name: &str, layer: &str) -> Handle {
    let mut insert = Insert::new(block_name, Vector3::new(100.0, 200.0, 0.0));
    insert.common.layer = layer.into();
    let mut marker = ExtendedDataRecord::new("AcadAnnotativeDecomposition");
    marker.add_value(XDataValue::String("Autodesk".into()));
    insert.common.extended_data.add_record(marker);
    doc.add_entity(EntityType::Insert(insert))
        .expect("the decomposition INSERT is placed in model space")
}

/// Copy layers and the anonymous block of one decomposed object.
fn decomposition_setup(doc: &mut CadDocument, block: &str) -> (Handle, Handle) {
    let original = layer_with_handle(doc, "ANN");
    let s1 = scale_object(doc, "1:1", 1.0);
    let s2 = scale_object(doc, "1:2", 2.0);
    annotative_scale_layer(doc, "ANN @ 1:1", s1, original);
    annotative_scale_layer(doc, "ANN @ 1:2", s2, original);
    (block_record_with_handle(doc, block), original)
}

fn decomposed_annotative_block_document() -> CadDocument {
    let mut doc = CadDocument::new();
    block_record_with_handle(&mut doc, "MARK");
    let (block, _original) = decomposition_setup(&mut doc, "*X1");
    for (layer, x) in [("ANN @ 1:1", 10.0), ("ANN @ 1:2", 20.0)] {
        let mut copy = Insert::new("MARK", Vector3::new(x, 0.0, 0.0));
        copy.common.layer = layer.into();
        copy.common.owner_handle = block;
        // An annotative block reference carries the marker; the rebuilt object
        // is the first copy with its XDATA intact.
        copy.common.extended_data.add_record(annotative_marker());
        doc.add_entity(EntityType::Insert(copy))
            .expect("the copy belongs to the anonymous block");
    }
    let handle = decomposition_insert(&mut doc, "*X1", "ANN");
    add_recompose_record(&mut doc, &[handle]);
    doc
}

#[test]
fn decomposed_annotative_block_reference_is_rebuilt_and_reported_partial() {
    let drawing = import_dwg_doc(&decomposed_annotative_block_document());
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(
        entities.len(),
        1,
        "the decomposition INSERT is replaced by the real block reference: {entities:?}"
    );
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbBlockReference");
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the rebuilt block reference is annotative"
    );
    assert!(
        attributes.annotative.overrides.is_empty(),
        "block contexts are not placed: {:?}",
        attributes.annotative.overrides
    );
    assert!(
        drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "annotative.context_unsupported"),
        "the rebuilt block reference's contexts are reported Partial: {:?}",
        drawing.report.diagnostics
    );
}

fn decomposed_annotative_dimension_document() -> CadDocument {
    let mut doc = CadDocument::new();
    let mut style = DimStyle::new("ANNO");
    style.handle = doc.allocate_handle();
    style.annotative = true;
    doc.dim_styles.add_or_replace(style);
    block_record_with_handle(&mut doc, "*D1");
    let (block, _original) = decomposition_setup(&mut doc, "*X1");
    for (layer, factor) in [("ANN @ 1:1", 1.0), ("ANN @ 1:2", 2.0)] {
        let mut dimension = DimensionLinear::horizontal(
            Vector3::new(10.0 * factor, 0.0, 0.0),
            Vector3::new(20.0 * factor, 0.0, 0.0),
        );
        dimension.base.style_name = "ANNO".into();
        dimension.base.block_name = "*D1".into();
        dimension.base.common.layer = layer.into();
        dimension.base.common.owner_handle = block;
        doc.add_entity(EntityType::Dimension(Box::new(Dimension::Linear(
            dimension,
        ))))
        .expect("the copy belongs to the anonymous block");
    }
    let handle = decomposition_insert(&mut doc, "*X1", "ANN");
    add_recompose_record(&mut doc, &[handle]);
    doc
}

#[test]
fn decomposed_annotative_dimension_is_rebuilt_and_reported_partial() {
    let drawing = import_dwg_doc(&decomposed_annotative_dimension_document());
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(
        entities.len(),
        1,
        "the decomposition INSERT is replaced by the real dimension: {entities:?}"
    );
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbDimension");
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the rebuilt dimension is annotative"
    );
    assert!(
        attributes.annotative.overrides.is_empty(),
        "dimension contexts are not placed: {:?}",
        attributes.annotative.overrides
    );
    assert!(
        drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "annotative.context_unsupported"),
        "the rebuilt dimension's contexts are reported Partial: {:?}",
        drawing.report.diagnostics
    );
}

fn decomposed_annotative_hatch_document() -> CadDocument {
    let mut doc = CadDocument::new();
    let (block, _original) = decomposition_setup(&mut doc, "*X1");
    for (layer, size) in [("ANN @ 1:1", 4.0), ("ANN @ 1:2", 8.0)] {
        let mut hatch = Hatch::new();
        hatch.is_solid = true;
        hatch.paths = vec![rectangle_path(0.0, 0.0, size, size)];
        hatch.common.layer = layer.into();
        hatch.common.owner_handle = block;
        doc.add_entity(EntityType::Hatch(Box::new(hatch)))
            .expect("the copy belongs to the anonymous block");
    }
    let handle = decomposition_insert(&mut doc, "*X1", "ANN");
    add_recompose_record(&mut doc, &[handle]);
    doc
}

#[test]
fn decomposed_annotative_hatch_is_rebuilt_and_reported_partial() {
    let drawing = import_dwg_doc(&decomposed_annotative_hatch_document());
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(
        entities.len(),
        1,
        "the decomposition INSERT is replaced by the real hatch: {entities:?}"
    );
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbHatch");
    assert!(
        matches!(entity.geometry, SemanticGeometry::Hatch(_)),
        "the rebuilt hatch keeps its first-class geometry: {:?}",
        entity.geometry
    );
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the rebuilt hatch is annotative"
    );
    assert!(
        attributes.annotative.overrides.is_empty(),
        "hatch contexts are not placed: {:?}",
        attributes.annotative.overrides
    );
    assert!(
        drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "annotative.context_unsupported"),
        "the rebuilt hatch's contexts are reported Partial: {:?}",
        drawing.report.diagnostics
    );
}

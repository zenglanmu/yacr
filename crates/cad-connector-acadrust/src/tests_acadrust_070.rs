//! Contract tests for capabilities unlocked by acadrust 0.7.0.
//!
//! Two upstream additions are exercised end to end through the real DXF writer
//! and reader: the entity-level DSTYLE override (`dim_style_in_effect`) and
//! `Leader::hookline_start`, which together place a leader hook at the size
//! the entity's own override asks for.

use super::*;
use cad_db::DrawingDatabase;

mod decomposed_partial;

fn request() -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

fn import_doc(doc: &acadrust::CadDocument) -> DrawingDatabase {
    let bytes = acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic drawing writes");
    let request = ImportRequest {
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        ..request()
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the synthetic drawing imports")
        .database
}

fn dsttyle_override(arrow_size: f64) -> acadrust::xdata::ExtendedData {
    use acadrust::xdata::{ExtendedData, ExtendedDataRecord, XDataValue};
    let mut record = ExtendedDataRecord::new("ACAD");
    record.add_value(XDataValue::String("DSTYLE".into()));
    record.add_value(XDataValue::ControlString("{".into()));
    record.add_value(XDataValue::Integer16(41)); // DIMASZ
    record.add_value(XDataValue::Real(arrow_size));
    record.add_value(XDataValue::ControlString("}".into()));
    let mut data = ExtendedData::new();
    data.add_record(record);
    data
}

fn leader_with_dstyle(vertices: &[[f64; 2]], override_arrow: Option<f64>) -> acadrust::CadDocument {
    leader_with_dstyle_scaled(vertices, override_arrow, 1.0, false)
}

fn leader_with_dstyle_scaled(
    vertices: &[[f64; 2]],
    override_arrow: Option<f64>,
    dimscale: f64,
    arrow_enabled: bool,
) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut style = acadrust::tables::DimStyle::new("HOOK");
    style.dimasz = 3.0;
    style.dimscale = dimscale;
    doc.dim_styles.add_or_replace(style);

    let mut leader = acadrust::entities::Leader::new();
    leader.dimension_style = "HOOK".into();
    leader.vertices = vertices
        .iter()
        .map(|p| acadrust::Vector3::new(p[0], p[1], 0.0))
        .collect();
    leader.horizontal_direction = acadrust::Vector3::UNIT_X;
    leader.arrow_enabled = arrow_enabled;
    leader.hookline_enabled = true;
    if let Some(size) = override_arrow {
        leader.common.extended_data = dsttyle_override(size);
    }
    doc.add_entity(EntityType::Leader(leader))
        .expect("add leader");
    doc
}

fn polylines(database: &DrawingDatabase) -> Vec<Vec<[f64; 2]>> {
    fn collect(geometry: &SemanticGeometry, out: &mut Vec<Vec<[f64; 2]>>) {
        match geometry {
            SemanticGeometry::Compound(children) => {
                for child in children {
                    collect(child, out);
                }
            }
            SemanticGeometry::Polyline { points, .. } => {
                out.push(points.iter().map(|p| [p.x, p.y]).collect::<Vec<[f64; 2]>>())
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for entity in database.entities() {
        collect(&entity.geometry, &mut out);
    }
    out
}

fn arrow_meshes(database: &DrawingDatabase) -> Vec<Vec<[f64; 3]>> {
    fn collect(geometry: &SemanticGeometry, out: &mut Vec<Vec<[f64; 3]>>) {
        match geometry {
            SemanticGeometry::Compound(children) => {
                for child in children {
                    collect(child, out);
                }
            }
            SemanticGeometry::Mesh(mesh) => {
                out.push(mesh.vertices.iter().map(|p| [p.x, p.y, p.z]).collect());
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for entity in database.entities() {
        collect(&entity.geometry, &mut out);
    }
    out
}

#[test]
fn leader_hook_uses_the_dsty_override_arrow_size() {
    let database = import_doc(&leader_with_dstyle(
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
        Some(4.0),
    ));
    let lines = polylines(&database);
    assert_eq!(lines.len(), 2, "path and hook: {lines:?}");
    let hook = lines
        .iter()
        .find(|line| line.len() == 2)
        .expect("the hook segment");
    assert!(
        (hook[0][0] - 6.0).abs() < 1e-9 && (hook[0][1] - 5.0).abs() < 1e-9,
        "the DSTYLE DIMASZ 4 ends the last segment 4 before the last vertex: {hook:?}"
    );
    assert_eq!(hook[1], [10.0, 5.0]);
}

#[test]
fn leader_hook_falls_back_to_the_table_style_arrow_size() {
    let database = import_doc(&leader_with_dstyle(
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
        None,
    ));
    let lines = polylines(&database);
    let hook = lines
        .iter()
        .find(|line| line.len() == 2)
        .expect("the hook segment");
    assert!(
        (hook[0][0] - 7.0).abs() < 1e-9,
        "the style's DIMASZ 3 places the hook at x = 7: {hook:?}"
    );
}

#[test]
fn leader_arrowhead_and_hook_use_the_scaled_dstyle_arrow_size() {
    let database = import_doc(&leader_with_dstyle_scaled(
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
        Some(4.0),
        2.0,
        true,
    ));
    let lines = polylines(&database);
    let hook = lines
        .iter()
        .find(|line| line.len() == 2)
        .expect("the hook segment");
    assert!(
        (hook[0][0] - 2.0).abs() < 1e-9 && (hook[0][1] - 5.0).abs() < 1e-9,
        "DSTYLE DIMASZ 4 * DIMSCALE 2 ends the last segment 8 before the last vertex: {hook:?}"
    );
    let arrows = arrow_meshes(&database);
    let arrow = arrows.first().expect("the leader arrowhead");
    assert_eq!(arrow.len(), 3, "a triangular arrowhead: {arrow:?}");
    assert!(
        arrow[0][0].abs() < 1e-9 && arrow[0][1].abs() < 1e-9,
        "the tip sits on the first vertex: {arrow:?}"
    );
    let base_x = (arrow[1][0] + arrow[2][0]) / 2.0;
    let base_y = (arrow[1][1] + arrow[2][1]) / 2.0;
    assert!(
        (base_x - 8.0).abs() < 1e-9 && base_y.abs() < 1e-9,
        "the arrow base is 4 * 2 = 8 behind the tip: {arrow:?}"
    );
}

#[test]
fn leader_spline_path_with_dstyle_stays_partial_and_draws_no_hook() {
    let mut doc = acadrust::CadDocument::new();
    let mut style = acadrust::tables::DimStyle::new("HOOK");
    style.dimasz = 3.0;
    style.dimscale = 2.0;
    doc.dim_styles.add_or_replace(style);

    let mut leader = acadrust::entities::Leader::new();
    leader.dimension_style = "HOOK".into();
    leader.path_type = acadrust::entities::LeaderPathType::Spline;
    leader.vertices = vec![
        acadrust::Vector3::new(0.0, 0.0, 0.0),
        acadrust::Vector3::new(5.0, 2.0, 0.0),
        acadrust::Vector3::new(10.0, 5.0, 0.0),
    ];
    leader.horizontal_direction = acadrust::Vector3::UNIT_X;
    leader.arrow_enabled = false;
    leader.hookline_enabled = true;
    leader.common.extended_data = dsttyle_override(4.0);

    let request = request();
    let builder = ImporterBuilder::new(&request, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.leader_semantics(&leader);
    let reasons = match &completeness {
        Completeness::Partial(reasons) => reasons,
        other => panic!("expected Partial, got {other:?}"),
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("leader spline path drawn as straight segments")),
        "the spline degradation stays named: {reasons:?}"
    );
    let SemanticGeometry::Compound(children) = geometry else {
        panic!("expected the leader compound, got {geometry:?}");
    };
    assert_eq!(
        children.len(),
        1,
        "a spline has no hook: only the path polyline, {children:?}"
    );
    let SemanticGeometry::Polyline { points, .. } = &children[0] else {
        panic!("expected the path polyline, got {:?}", children[0]);
    };
    assert_eq!(points.len(), 3);
}

// ── 0.7.0 reader-side rewrites (annotative decomposition, underlay classes,
//    R14 hatch) ────────────────────────────────────────────────────────────
//
// Every fixture below is synthetic: an acadrust `CadDocument` built with its
// types and written with its own `DwgWriter`, then imported through the real
// connector. No vendored sample is involved.

use acadrust::entities::{
    BoundaryPath, Dimension, DimensionLinear, Insert, LineEdge, MText, Text, Underlay, UnderlayType,
};
use acadrust::objects::{
    Dictionary, DimContext, DimSubtype, HatchScaleContext, ObjectContextData, ObjectContextKind,
    Scale as AcadScale, XRecord, XRecordEntry,
};
use acadrust::tables::{BlockRecord, DimStyle, Layer, TextStyle};
use acadrust::types::{Handle, Vector2, Vector3};
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use acadrust::CadDocument;

fn import_bytes(bytes: Vec<u8>) -> ImportedDrawing {
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the synthetic drawing imports")
}

fn dwg_bytes(doc: &CadDocument) -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(doc).expect("the synthetic drawing writes")
}

fn import_dwg_doc(doc: &CadDocument) -> ImportedDrawing {
    import_bytes(dwg_bytes(doc))
}

fn scale_object(doc: &mut CadDocument, name: &str, drawing_units: f64) -> Handle {
    let root = doc.header.named_objects_dict_handle;
    // Keep the scales in the drawing's scale-list dictionary so they have a
    // real owner and a chain from the named objects dictionary (as AutoCAD
    // writes them), not as ownerless objects.
    let list = match doc
        .named_objects_dictionary()
        .and_then(|dictionary| dictionary.get("ACAD_SCALELIST"))
        .filter(|handle| matches!(doc.objects.get(handle), Some(ObjectType::Dictionary(_))))
    {
        Some(handle) => handle,
        None => {
            let handle = doc.allocate_handle();
            let mut dictionary = Dictionary::new();
            dictionary.handle = handle;
            dictionary.owner = root;
            doc.objects
                .insert(handle, ObjectType::Dictionary(dictionary));
            doc.named_objects_dictionary_mut()
                .expect("the synthetic document has a named objects dictionary")
                .add_entry("ACAD_SCALELIST", handle);
            handle
        }
    };
    let handle = doc.allocate_handle();
    let mut scale = AcadScale::new(name, 1.0, drawing_units);
    scale.handle = handle;
    scale.owner_handle = list;
    doc.objects.insert(handle, ObjectType::Scale(scale));
    if let Some(ObjectType::Dictionary(dictionary)) = doc.objects.get_mut(&list) {
        dictionary.add_entry(format!("{:X}", handle.value()), handle);
    }
    handle
}

fn layer_with_handle(doc: &mut CadDocument, name: &str) -> Handle {
    let mut layer = Layer::new(name);
    layer.handle = doc.allocate_handle();
    let handle = layer.handle;
    doc.layers
        .add(layer)
        .expect("the synthetic layer name is unique");
    handle
}

fn block_record_with_handle(doc: &mut CadDocument, name: &str) -> Handle {
    let mut record = BlockRecord::new(name);
    record.handle = doc.allocate_handle();
    let handle = record.handle;
    doc.block_records
        .add(record)
        .expect("the synthetic block record name is unique");
    handle
}

fn rectangle_path(x0: f64, y0: f64, x1: f64, y1: f64) -> BoundaryPath {
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let mut path = BoundaryPath::new();
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) % 4];
        path.add_edge(BoundaryEdge::Line(LineEdge {
            start: Vector2::new(a.0, a.1),
            end: Vector2::new(b.0, b.1),
        }));
    }
    path
}

/// `AcadAnnotative` XDATA `AnnotativeData { 1 1 }`, the marker the 0.7.0
/// recomposition and native annotative blocks/hatches/leaders carry.
fn annotative_marker() -> ExtendedDataRecord {
    let mut record = ExtendedDataRecord::new("AcadAnnotative");
    record.add_value(XDataValue::String("AnnotativeData".into()));
    record.add_value(XDataValue::ControlString("{".into()));
    record.add_value(XDataValue::Integer16(1));
    record.add_value(XDataValue::Integer16(1));
    record.add_value(XDataValue::ControlString("}".into()));
    record
}

/// List the entity in the root dictionary's `ACDB_RECOMPOSE_DATA` record, as
/// an AutoCAD down-save does for the objects it decomposed.
fn add_recompose_record(doc: &mut CadDocument, targets: &[Handle]) {
    let root = doc.header.named_objects_dict_handle;
    let handle = doc.allocate_handle();
    let mut record = XRecord::named("ACDB_RECOMPOSE_DATA");
    record.handle = handle;
    record.owner = root;
    record.add_entry(XRecordEntry::int32(90, 1));
    for target in targets {
        record.add_entry(XRecordEntry::handle(330, *target));
    }
    record.synchronize_object_references();
    doc.objects.insert(handle, ObjectType::XRecord(record));
    doc.named_objects_dictionary_mut()
        .expect("the synthetic document has a named objects dictionary")
        .add_entry("ACDB_RECOMPOSE_DATA", handle);
}

/// A copy layer's `ASDK_XREC_ANNO_SCALE_INFO` record: version, scale, original
/// layer, view (-1 = every view).
fn annotative_scale_layer(
    doc: &mut CadDocument,
    name: &str,
    scale: Handle,
    original: Handle,
) -> Handle {
    let layer = layer_with_handle(doc, name);
    let key = "ASDK_XREC_ANNO_SCALE_INFO";
    doc.ensure_xrecord(layer, key);
    let info = doc
        .xrecord_mut(layer, key)
        .expect("the scale-info record exists");
    info.add_entry(XRecordEntry::int16(70, 1));
    info.add_entry(XRecordEntry::handle(340, scale));
    info.add_entry(XRecordEntry::handle(340, original));
    info.add_entry(XRecordEntry::int16(70, -1));
    info.synchronize_object_references();
    layer
}

/// Attach `entity xdict -> AcDbContextDataManager -> ACDB_ANNOTATIONSCALES ->
/// *An` context leaves, with their classes declared so the writer emits them.
fn attach_annotation_contexts(
    doc: &mut CadDocument,
    owner: Handle,
    contexts: Vec<(Handle, ObjectContextKind)>,
) {
    let outer = doc.ensure_extension_dictionary(owner);
    let manager = doc.allocate_handle();
    let list = doc.allocate_handle();
    let mut scales = Dictionary::new();
    scales.handle = list;
    scales.owner = manager;
    for (index, (scale, kind)) in contexts.into_iter().enumerate() {
        let leaf = doc.allocate_handle();
        scales.add_entry(format!("*A{}", index + 1), leaf);
        let context = ObjectContextData {
            handle: leaf,
            owner_handle: manager,
            reactors: vec![manager],
            xdictionary_handle: None,
            class_version: 4,
            has_file_to_extension_dictionary: true,
            uses_legacy_mleader_context_base: false,
            is_default: index == 0,
            scale,
            kind,
        };
        doc.register_object_context_class(context.class_name());
        doc.objects
            .insert(leaf, ObjectType::ObjectContextData(Box::new(context)));
    }
    doc.objects.insert(list, ObjectType::Dictionary(scales));
    let mut middle = Dictionary::new();
    middle.handle = manager;
    middle.owner = outer;
    middle.add_entry("ACDB_ANNOTATIONSCALES", list);
    doc.objects.insert(manager, ObjectType::Dictionary(middle));
    if let Some(ObjectType::Dictionary(outer)) = doc.objects.get_mut(&outer) {
        outer.add_entry("AcDbContextDataManager", manager);
    }
}

/// A down-saved annotative TEXT or MTEXT: an INSERT of the anonymous block
/// `*X1` carrying the decomposition marker, one copy per annotation scale in
/// the block, each on its own `ANN @ <scale>` layer and listed in
/// `ACDB_RECOMPOSE_DATA`.
fn decomposed_annotative_document(text: bool) -> CadDocument {
    let mut doc = CadDocument::new();
    let mut style = TextStyle::new("ANNO");
    style.handle = doc.allocate_handle();
    style.annotative = true;
    doc.text_styles.add_or_replace(style);
    let original = layer_with_handle(&mut doc, "ANN");
    let s1 = scale_object(&mut doc, "1:1", 1.0);
    let s2 = scale_object(&mut doc, "1:2", 2.0);
    annotative_scale_layer(&mut doc, "ANN @ 1:1", s1, original);
    annotative_scale_layer(&mut doc, "ANN @ 1:2", s2, original);
    let block = block_record_with_handle(&mut doc, "*X1");
    let copies = [
        ("ANN @ 1:1", 10.0, 0.0, 2.5, 0.0),
        ("ANN @ 1:2", 20.0, 5.0, 5.0, 0.5),
    ];
    for (index, (layer, x, y, height, rotation)) in copies.into_iter().enumerate() {
        let insertion = Vector3::new(x, y, 0.0);
        if text {
            let mut copy = Text::new();
            copy.value = format!("TEXT-{index}");
            copy.insertion_point = insertion;
            copy.height = height;
            copy.rotation = rotation;
            copy.style = "ANNO".into();
            copy.common.layer = layer.into();
            copy.common.owner_handle = block;
            doc.add_entity(EntityType::Text(copy))
                .expect("the copy belongs to the anonymous block");
        } else {
            let mut copy = MText::new();
            copy.value = format!("MTEXT-{index}");
            copy.insertion_point = insertion;
            copy.height = height;
            copy.rotation = rotation;
            copy.style = "ANNO".into();
            copy.common.layer = layer.into();
            copy.common.owner_handle = block;
            doc.add_entity(EntityType::MText(Box::new(copy)))
                .expect("the copy belongs to the anonymous block");
        }
    }
    let marker = if text {
        "AcadAnnotativeDecomposition"
    } else {
        "AcadAnnotativeMTextDecomposition"
    };
    let mut insert = Insert::new("*X1", Vector3::new(100.0, 200.0, 0.0));
    insert.common.layer = "ANN".into();
    let mut marker_record = ExtendedDataRecord::new(marker);
    marker_record.add_value(XDataValue::String("Autodesk".into()));
    insert.common.extended_data.add_record(marker_record);
    let handle = doc
        .add_entity(EntityType::Insert(insert))
        .expect("the decomposition INSERT is placed in model space");
    add_recompose_record(&mut doc, &[handle]);
    doc
}

#[test]
fn decomposed_annotative_text_is_rebuilt_with_per_scale_placement() {
    let drawing = import_dwg_doc(&decomposed_annotative_document(true));
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(
        entities.len(),
        1,
        "the decomposition INSERT is no longer imported as an anonymous block reference: {entities:?}"
    );
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbText");
    let SemanticGeometry::Text {
        text,
        position,
        rotation,
        height,
        ..
    } = &entity.geometry
    else {
        panic!("the rebuilt object is a TEXT, got {:?}", entity.geometry);
    };
    assert_eq!(
        text, "TEXT-0",
        "the first copy is the rebuilt text's own fields"
    );
    assert!(
        (height - 2.5).abs() < 1e-9,
        "the paper height is the first copy's height in drawing units: {height}"
    );
    assert!(
        (position.x - 10.0).abs() < 1e-9 && position.y.abs() < 1e-9,
        "{position:?}"
    );
    assert!(rotation.abs() < 1e-9, "{rotation}");

    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the rebuilt TEXT is annotative"
    );
    let scales: Vec<&str> = attributes
        .annotative
        .overrides
        .iter()
        .map(|o| o.scale.as_str())
        .collect();
    assert_eq!(scales, ["1:1", "1:2"]);
    let first = attributes
        .annotative
        .override_for("1:1")
        .expect("a 1:1 context");
    assert!(
        (first.position.x - 10.0).abs() < 1e-9 && first.position.y.abs() < 1e-9,
        "{first:?}"
    );
    assert!(first.rotation.abs() < 1e-9, "{first:?}");
    let second = attributes
        .annotative
        .override_for("1:2")
        .expect("a 1:2 context");
    assert!(
        (second.position.x - 20.0).abs() < 1e-9 && (second.position.y - 5.0).abs() < 1e-9,
        "{second:?}"
    );
    assert!((second.rotation - 0.5).abs() < 1e-9, "{second:?}");
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "annotative.context_unsupported"),
        "TEXT contexts are placed exactly: {:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn decomposed_annotative_mtext_is_rebuilt_and_keeps_its_context_rotation() {
    let drawing = import_dwg_doc(&decomposed_annotative_document(false));
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(
        entities.len(),
        1,
        "the decomposition INSERT is no longer imported as an anonymous block reference: {entities:?}"
    );
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbMText");
    let SemanticGeometry::Text {
        text,
        position,
        rotation,
        ..
    } = &entity.geometry
    else {
        panic!("the rebuilt object is an MTEXT, got {:?}", entity.geometry);
    };
    assert_eq!(
        text, "MTEXT-0",
        "the first copy is the rebuilt MTEXT's own fields"
    );
    assert!(
        (position.x - 10.0).abs() < 1e-9 && position.y.abs() < 1e-9,
        "{position:?}"
    );
    assert!(rotation.abs() < 1e-9, "{rotation}");
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the rebuilt MTEXT is annotative"
    );
    let scales: Vec<&str> = attributes
        .annotative
        .overrides
        .iter()
        .map(|o| o.scale.as_str())
        .collect();
    assert_eq!(scales, ["1:1", "1:2"]);
    let first = attributes
        .annotative
        .override_for("1:1")
        .expect("a 1:1 context");
    assert!(
        (first.position.x - 10.0).abs() < 1e-9 && first.position.y.abs() < 1e-9,
        "{first:?}"
    );
    assert!(first.rotation.abs() < 1e-9, "{first:?}");
    let second = attributes
        .annotative
        .override_for("1:2")
        .expect("a 1:2 context");
    assert!(
        (second.position.x - 20.0).abs() < 1e-9 && (second.position.y - 5.0).abs() < 1e-9,
        "{second:?}"
    );
    assert!(
        (second.rotation - 0.5).abs() < 1e-9,
        "the MTEXT context's X axis direction is its rotation: {second:?}"
    );
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "annotative.context_unsupported"),
        "MTEXT contexts are placed exactly: {:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn annotative_block_reference_is_flagged_and_reported_partial() {
    let mut doc = CadDocument::new();
    let _block = block_record_with_handle(&mut doc, "MARK");
    let scale = scale_object(&mut doc, "1:1", 1.0);
    let mut insert = Insert::new("MARK", Vector3::new(5.0, 5.0, 0.0));
    insert.common.extended_data.add_record(annotative_marker());
    let handle = doc
        .add_entity(EntityType::Insert(insert))
        .expect("the annotative insert");
    attach_annotation_contexts(
        &mut doc,
        handle,
        vec![(
            scale,
            ObjectContextKind::BlkRef {
                rotation: 0.0,
                insertion: Vector3::new(5.0, 5.0, 0.0),
                scale_factor: Vector3::new(1.0, 1.0, 1.0),
            },
        )],
    );
    let drawing = import_dwg_doc(&doc);
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(entities.len(), 1, "{entities:?}");
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbBlockReference");
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the annotative block reference is marked so the representation layer reports it"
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
        "a block context must be reported, not silently dropped: {:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn annotative_dimension_is_flagged_and_reported_partial() {
    let mut doc = CadDocument::new();
    let mut style = DimStyle::new("ANNO");
    style.handle = doc.allocate_handle();
    style.annotative = true;
    doc.dim_styles.add_or_replace(style);
    let block = block_record_with_handle(&mut doc, "*D1");
    let scale = scale_object(&mut doc, "1:1", 1.0);
    let mut dimension = DimensionLinear::horizontal(Vector3::ZERO, Vector3::new(10.0, 0.0, 0.0));
    dimension.base.style_name = "ANNO".into();
    dimension.base.block_name = "*D1".into();
    dimension
        .base
        .common
        .extended_data
        .add_record(annotative_marker());
    let handle = doc
        .add_entity(EntityType::Dimension(Box::new(Dimension::Linear(
            dimension,
        ))))
        .expect("the annotative dimension");
    attach_annotation_contexts(
        &mut doc,
        handle,
        vec![(
            scale,
            ObjectContextKind::Dim(DimContext {
                def_pt: Vector2::new(0.0, 0.0),
                is_def_textloc: true,
                text_rotation: 0.0,
                block,
                b293: false,
                dimtofl: false,
                dimosxd: false,
                dimatfit: false,
                dimtix: false,
                dimtmove: false,
                override_code: 0,
                has_arrow2: false,
                flip_arrow2: false,
                flip_arrow1: false,
                subtype: DimSubtype::Aligned {
                    dimline_pt: Vector3::ZERO,
                },
            }),
        )],
    );
    let drawing = import_dwg_doc(&doc);
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(entities.len(), 1, "{entities:?}");
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbDimension");
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the annotative dimension is marked so the representation layer reports it"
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
        "a dimension context must be reported, not silently dropped: {:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn annotative_hatch_is_flagged_and_reported_partial() {
    let mut doc = CadDocument::new();
    let scale = scale_object(&mut doc, "1:1", 1.0);
    let mut hatch = Hatch::new();
    hatch.is_solid = true;
    hatch.paths = vec![rectangle_path(0.0, 0.0, 4.0, 3.0)];
    hatch.common.extended_data.add_record(annotative_marker());
    let handle = doc
        .add_entity(EntityType::Hatch(Box::new(hatch)))
        .expect("the annotative hatch");
    attach_annotation_contexts(
        &mut doc,
        handle,
        vec![(
            scale,
            ObjectContextKind::HatchScale(HatchScaleContext {
                pattern_lines: Vec::new(),
                pattern_scale: 1.0,
                pattern_base: Vector3::ZERO,
                loops: Vec::new(),
            }),
        )],
    );
    let drawing = import_dwg_doc(&doc);
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(entities.len(), 1, "{entities:?}");
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbHatch");
    assert!(
        matches!(entity.geometry, SemanticGeometry::Hatch(_)),
        "the hatch keeps its first-class geometry: {:?}",
        entity.geometry
    );
    let attributes = drawing.database.entity_render_attributes(entity.id);
    assert!(
        attributes.annotative.annotative,
        "the annotative hatch is marked so the representation layer reports it"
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
        "a hatch context must be reported, not silently dropped: {:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn dwg_underlay_reference_class_names_import_as_underlay_clip_boundaries() {
    for (underlay_type, class_name) in [
        (UnderlayType::Pdf, "PDFREFERENCE"),
        (UnderlayType::Dwf, "DWFREFERENCE"),
        (UnderlayType::Dgn, "DGNREFERENCE"),
    ] {
        let mut doc = CadDocument::new();
        let mut underlay = Underlay::new(underlay_type);
        underlay.clip_boundary_vertices = vec![
            Vector2::new(0.0, 0.0),
            Vector2::new(10.0, 0.0),
            Vector2::new(10.0, 4.0),
            Vector2::new(0.0, 4.0),
        ];
        underlay.insertion_point = Vector3::new(1.0, 2.0, 0.0);
        doc.add_entity(EntityType::Underlay(underlay))
            .expect("the underlay is placed in model space");
        // Write the record under the legacy reference class name; 0.7.0's
        // DWG reader now maps PDFREFERENCE/DWFREFERENCE/DGNREFERENCE to the
        // same underlay object as PDFUNDERLAY/DWFUNDERLAY/DGNUNDERLAY.
        let class = doc
            .classes
            .get_mut_by_name(underlay_type.entity_name())
            .expect("the writer registers the default underlay class");
        class.dxf_name = class_name.to_string();

        let drawing = import_dwg_doc(&doc);
        let entities: Vec<_> = drawing.database.entities().collect();
        assert_eq!(entities.len(), 1, "{class_name}: {entities:?}");
        let entity = entities[0];
        assert_eq!(
            entity.object.type_key, "AcDbUnderlayReference",
            "{class_name}"
        );
        let SemanticGeometry::Polyline { points, closed, .. } = &entity.geometry else {
            panic!(
                "{class_name}: the clip boundary must be a polyline, got {:?}",
                entity.geometry
            );
        };
        assert!(closed, "{class_name}");
        let expected = [(1.0, 2.0), (11.0, 2.0), (11.0, 6.0), (1.0, 6.0)];
        assert_eq!(points.len(), expected.len(), "{class_name}: {points:?}");
        for (point, (x, y)) in points.iter().zip(expected) {
            assert!(
                (point.x - x).abs() < 1e-9 && (point.y - y).abs() < 1e-9,
                "{class_name}: {point:?}"
            );
        }
        let capability = drawing
            .report
            .capabilities
            .iter()
            .find(|capability| capability.type_key == "AcDbUnderlayReference")
            .unwrap_or_else(|| panic!("{class_name}: the underlay capability is reported"));
        assert_eq!(
            capability.semantic,
            SupportStatus::Partial,
            "{class_name}: external content is not loaded"
        );
    }
}

/// The `ACAD` XDATA of an R14 hatch INSERT. `edge_type` 1 is a line edge;
/// 4 is a spline edge, whose layout the reader does not know.
fn r14_hatch_xdata(edge_type: i16) -> ExtendedDataRecord {
    use XDataValue::{Integer16 as s, Integer32 as n, Point3D as p, Real as r};
    let mut values: Vec<XDataValue> = vec![
        XDataValue::String("R14_HATCH_DATA".into()),
        // Optional leading id string, then the INSERT's three axis ends.
        XDataValue::String("117408".into()),
        p(Vector3::ZERO),
        p(Vector3::ZERO),
        p(Vector3::ZERO),
        r(0.0),
        p(Vector3::UNIT_Z),
        XDataValue::String("ANSI31".into()),
        s(0),
        s(0),
        n(1),
        n(1),
    ];
    if edge_type == 4 {
        values.push(n(1));
        values.push(s(4));
    } else {
        values.push(n(4));
        for (a, b) in [
            ((0.0, 0.0), (10.0, 0.0)),
            ((10.0, 0.0), (10.0, 5.0)),
            ((10.0, 5.0), (0.0, 5.0)),
            ((0.0, 5.0), (0.0, 0.0)),
        ] {
            values.push(s(1));
            values.push(r(a.0));
            values.push(r(a.1));
            values.push(r(b.0));
            values.push(r(b.1));
        }
        values.push(n(0)); // no source boundary handles: not associative
        values.push(s(0)); // Normal style
        values.push(s(1)); // Predefined pattern
        values.push(r(0.7853981633974482));
        values.push(r(1.0));
        values.push(s(0)); // not double
        values.push(s(1)); // one pattern line
        values.push(r(0.7853981633974482));
        values.push(r(0.0));
        values.push(r(0.0));
        values.push(r(-1.0));
        values.push(r(1.0));
        values.push(s(0)); // no dashes
        values.push(n(1)); // one seed
        values.push(r(1.0));
        values.push(r(2.0));
        values.push(r(0.0));
    }
    let mut record = ExtendedDataRecord::new("ACAD");
    record.values = values;
    record
}

fn r14_hatch_document(edge_type: i16) -> CadDocument {
    let mut doc = CadDocument::new();
    let mut block = BlockRecord::new("*X1");
    block.handle = doc.allocate_handle();
    doc.block_records
        .add(block)
        .expect("the synthetic block record name is unique");
    let mut insert = Insert::new("*X1", Vector3::ZERO);
    insert.common.layer = "0".into();
    insert
        .common
        .extended_data
        .upsert_record(r14_hatch_xdata(edge_type));
    // A mirrored R14 hatch also tags the block it drew.
    let mut tag = ExtendedDataRecord::new("AcDbBlockRepETag");
    tag.values = vec![XDataValue::Integer16(1), XDataValue::Integer32(324)];
    insert.common.extended_data.upsert_record(tag);
    doc.add_entity(EntityType::Insert(insert))
        .expect("the R14 hatch INSERT is placed in model space");
    doc
}

#[test]
fn r14_hatch_insert_is_rebuilt_as_a_hatch_with_pattern_and_seed() {
    let bytes = dwg_bytes(&r14_hatch_document(1));
    // The reader's own result: the hatch no longer carries the definition
    // XDATA (ACAD) or the mirrored-block tag (AcDbBlockRepETag).
    let parsed = acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes.clone()))
        .read()
        .expect("the synthetic R14 drawing reads");
    let parsed_hatch = parsed
        .entities()
        .find_map(|entity| match entity {
            EntityType::Hatch(hatch) => Some(hatch),
            _ => None,
        })
        .expect("the R14 INSERT is a HATCH after the reader rewrite");
    assert!(
        parsed_hatch
            .common
            .extended_data
            .get_record("ACDbBlockRepETag")
            .is_none(),
        "the mirrored hatch's block tag is dropped with the ACAD hatch data"
    );
    assert!(
        parsed_hatch
            .common
            .extended_data
            .get_record("ACAD")
            .is_none(),
        "the hatch definition XDATA is consumed by the rewrite"
    );

    let drawing = import_bytes(bytes);
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(
        entities.len(),
        1,
        "the INSERT is replaced by the HATCH, no anonymous block reference remains: {entities:?}"
    );
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbHatch");
    let SemanticGeometry::Hatch(hatch) = &entity.geometry else {
        panic!(
            "the R14 hatch must import as a first-class HATCH: {:?}",
            entity.geometry
        );
    };
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        panic!("ANSI31 is a pattern fill: {:?}", hatch.fill());
    };
    assert_eq!(pattern.name, "ANSI31");
    assert!(
        (pattern.scale - 1.0).abs() < 1e-9,
        "the pattern scale survives: {pattern:?}"
    );
    assert_eq!(pattern.lines.len(), 1, "{pattern:?}");
    assert_eq!(hatch.loops().len(), 1, "{:?}", hatch.loops());
    assert_eq!(hatch.seeds().len(), 1, "the seed point survives");
    assert!(
        (hatch.seeds()[0][0] - 1.0).abs() < 1e-9 && (hatch.seeds()[0][1] - 2.0).abs() < 1e-9,
        "{:?}",
        hatch.seeds()
    );
    assert!(
        !hatch.display().is_empty(),
        "the pattern rows are drawn from the rebuilt definition"
    );
}

#[test]
fn r14_hatch_keeps_a_block_another_insert_still_draws() {
    let mut doc = r14_hatch_document(1);
    let other = Insert::new("*X1", Vector3::new(50.0, 0.0, 0.0));
    doc.add_entity(EntityType::Insert(other))
        .expect("the second reference is placed in model space");
    let drawing = import_dwg_doc(&doc);
    let mut keys: Vec<String> = drawing
        .database
        .entities()
        .map(|entity| entity.object.type_key.clone())
        .collect();
    keys.sort();
    assert_eq!(
        keys,
        ["AcDbBlockReference", "AcDbHatch"],
        "the block stays while the other INSERT still draws it"
    );
}

#[test]
fn r14_hatch_with_an_unsupported_spline_edge_stays_an_insert() {
    let drawing = import_dwg_doc(&r14_hatch_document(4));
    let entities: Vec<_> = drawing.database.entities().collect();
    assert_eq!(entities.len(), 1, "{entities:?}");
    assert_eq!(
        entities[0].object.type_key, "AcDbBlockReference",
        "the upstream reader leaves an INSERT with an unreadable (spline) edge as stored"
    );
}

// ---- Proxy graphics: saved graphics of any class (synthetic, acadrust 0.7.0
// encoder-built bytes) ----
//
// These tests build the proxy metafile with acadrust 0.7.0's own
// `CheckedProxyGraphics::encode_checked` (its public typed encoder) and import
// it through the real DXF writer/reader. They are synthetic: no real vendor
// sample was used, so they prove the byte-source selection and the decoder
// layout contract, not vendor compatibility.

fn typed_proxy_graphics() -> Vec<u8> {
    use acadrust::{CheckedProxyGraphicRecord, CheckedProxyGraphics, ProxyGraphicCommand};
    let records = vec![
        CheckedProxyGraphicRecord::Command(ProxyGraphicCommand::XLine([
            acadrust::Vector3::new(0.0, 0.0, 0.0),
            acadrust::Vector3::new(4.0, 0.0, 0.0),
        ])),
        CheckedProxyGraphicRecord::Command(ProxyGraphicCommand::LwPolyline(Box::new(
            acadrust::ProxyLwPolyline {
                flags: 512,
                const_width: None,
                elevation: Some(1.0),
                thickness: None,
                extrusion: None,
                points: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]],
                bulges: Vec::new(),
                vertex_ids: Vec::new(),
                widths: Vec::new(),
            },
        ))),
    ];
    CheckedProxyGraphics { records }
        .encode_checked()
        .expect("the synthetic typed proxy graphics encode")
}

fn proxy_entity_with_graphics(graphics: Vec<u8>, common_graphics: Option<Vec<u8>>) -> EntityType {
    let mut common = EntityCommon::default();
    common.graphic_data = common_graphics;
    let data = acadrust::entities::ProxyEntityData {
        proxy_id: 498,
        class_id: 499,
        dxf_subclass: String::new(),
        version: 0,
        dwg_version: 0,
        maintenance_version: 0,
        from_dxf: false,
        graphics: acadrust::objects::ProxyPayload::from_bytes(&graphics),
        payload: acadrust::objects::ProxyPayload::default(),
        text_payload: acadrust::objects::ProxyPayload::default(),
        object_ids: Vec::new(),
        dxf_data: Vec::new(),
    };
    EntityType::Extended(Box::new(acadrust::entities::ExtendedEntity {
        common,
        data: acadrust::entities::ExtendedEntityData::Proxy(data),
    }))
}

fn empty_import_request() -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

#[test]
fn proxy_entity_saved_graphics_are_imported_as_geometry() {
    let mut doc = acadrust::CadDocument::new();
    doc.add_entity(proxy_entity_with_graphics(typed_proxy_graphics(), None))
        .expect("add the ACAD_PROXY_ENTITY");
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("the synthetic drawing writes");
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the synthetic drawing imports");
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "import.proxy_no_cache"),
        "the saved ACAD_PROXY_ENTITY graphics must be decoded, not reported missing: {:?}",
        imported.report.diagnostics
    );
    let entity = imported
        .database
        .entities()
        .next()
        .expect("the proxy entity reaches the database");
    assert_eq!(entity.object.type_key, "ACAD_PROXY_ENTITY");
    let SemanticGeometry::Compound(children) = &entity.geometry else {
        panic!(
            "expected Compound(Line, Polyline) from the saved graphics, got {:?}",
            entity.geometry
        );
    };
    assert_eq!(
        children.len(),
        2,
        "one saved graphics stream yields XLine + LwPolyline once, not duplicate geometry"
    );
    match &children[0] {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(
                *start,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0
                }
            );
            assert_eq!(
                *end,
                Point3 {
                    x: 4.0,
                    y: 0.0,
                    z: 0.0
                }
            );
        }
        other => panic!("expected the XLine segment, got {other:?}"),
    }
    match &children[1] {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert!(*closed, "the LwPolyline closed flag is kept");
            assert_eq!(points.len(), 3);
            assert_eq!(
                points[0],
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0
                }
            );
            assert_eq!(
                points[1],
                Point3 {
                    x: 2.0,
                    y: 0.0,
                    z: 1.0
                }
            );
            assert_eq!(
                points[2],
                Point3 {
                    x: 2.0,
                    y: 1.0,
                    z: 1.0
                }
            );
        }
        other => panic!("expected the LwPolyline, got {other:?}"),
    }
    let attributes = imported.database.entity_render_attributes(entity.id);
    assert_eq!(attributes.geometry_source, GeometrySource::ProxyCache);
    let capability = imported
        .report
        .capabilities
        .iter()
        .find(|capability| capability.type_key == "ACAD_PROXY_ENTITY")
        .expect("the proxy entity is reported as a capability");
    assert_eq!(
        capability.semantic,
        SupportStatus::Partial,
        "an XLine reduced to its defining segment is Partial, never Complete"
    );
}

#[test]
fn proxy_graphics_bytes_prefer_the_entity_saved_graphics_over_common_data() {
    use acadrust::{CheckedProxyGraphicRecord, CheckedProxyGraphics, ProxyGraphicCommand};
    let xline = |first: [f64; 3], second: [f64; 3]| {
        CheckedProxyGraphics {
            records: vec![CheckedProxyGraphicRecord::Command(
                ProxyGraphicCommand::XLine([
                    acadrust::Vector3::new(first[0], first[1], first[2]),
                    acadrust::Vector3::new(second[0], second[1], second[2]),
                ]),
            )],
        }
        .encode_checked()
        .expect("the synthetic XLine encodes")
    };
    let saved = xline([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let common_graphics = xline([100.0, 0.0, 0.0], [101.0, 0.0, 0.0]);
    let expected_saved = saved.clone();
    let entity = proxy_entity_with_graphics(saved, Some(common_graphics));
    assert_eq!(
        entity.proxy_graphics_bytes().as_deref(),
        Some(expected_saved.as_slice()),
        "acadrust's proxy_graphics_bytes prefers the entity's saved proxy data"
    );
    let request = empty_import_request();
    let acad = acadrust::CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&request, &acad, ReadStats::default(), compute_identity(&[]));
    let common = entity.common().clone();
    let (geometry, completeness) = builder.convert(&entity, &common);
    let SemanticGeometry::Line { start, end } = geometry else {
        panic!("expected exactly the entity-saved XLine, got {geometry:?}");
    };
    assert_eq!(
        start,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert_eq!(
        end,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert!(
        matches!(completeness, Completeness::Partial(_)),
        "the reduced XLine is Partial: {completeness:?}"
    );
}

#[test]
fn proxy_without_cache_is_reported_and_a_malformed_cache_fails_closed() {
    let request = empty_import_request();
    let acad = acadrust::CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&request, &acad, ReadStats::default(), compute_identity(&[]));

    // Empty graphics on both sources counts as no cache: the explicit
    // import.proxy_no_cache diagnostic and a Missing placeholder stay.
    let empty = proxy_entity_with_graphics(Vec::new(), None);
    let common = empty.common().clone();
    let (geometry, completeness) = builder.convert(&empty, &common);
    assert!(matches!(geometry, SemanticGeometry::Opaque { .. }));
    assert!(matches!(completeness, Completeness::Missing(_)));
    assert!(builder
        .diagnostics
        .iter()
        .any(|d| d.code == "import.proxy_no_cache"));

    // A framing-level malformed metafile fails closed with import.proxy_error
    // and never emits guessed geometry.
    let malformed = proxy_entity_with_graphics(vec![0u8, 0, 0], None);
    let common = malformed.common().clone();
    let (geometry, completeness) = builder.convert(&malformed, &common);
    assert!(matches!(geometry, SemanticGeometry::Opaque { .. }));
    assert!(matches!(completeness, Completeness::Partial(_)));
    assert!(builder
        .diagnostics
        .iter()
        .any(|d| d.code == "import.proxy_error"));
}

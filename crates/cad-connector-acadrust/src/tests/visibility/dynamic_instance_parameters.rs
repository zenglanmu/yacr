#![allow(unused_imports, unused_macros)]
use super::*;

use acadrust::objects::{
    BlockDistanceConstraintParameter, BlockEvaluationGraph, BlockEvaluationNode,
    BlockVisibilityParameter, BlockVisibilityState, Dictionary, DynamicBlockData,
    DynamicBlockObject, ObjectType, XRecord, XRecordEntry,
};
use acadrust::types::Vector3;
use cad_db::{DynamicBlockParameter, DynamicBlockParameterValue};

/// Evaluation node id of the radial constraint parameter in the synthetic
/// definition (the key its saved per-reference cache is stored under).
const RADIAL_NODE: i32 = 101;

/// Evaluation node id of the visibility parameter in the visibility-only
/// synthetic definition.
const VISIBILITY_NODE: i32 = 202;

/// Build a dynamic definition "DYN" with a radial constraint parameter
/// (definition distance 5) and two model-space INSERTs of it:
///
/// * `insert_a` — no saved cache, uniform scale 1 → the definition value 5;
/// * `insert_b` — a saved evaluation cache for [`RADIAL_NODE`] at distance 10
///   (points (0,0,0)-(6,8,0)), uniform scale 2 → the scaled instance value 20.
///
/// Returns `(document, definition handle, insert_a handle, insert_b handle)`.
fn synthetic_dynamic_insert_document() -> (
    acadrust::CadDocument,
    acadrust::Handle,
    acadrust::Handle,
    acadrust::Handle,
) {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("DYN");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    line.end = acadrust::types::Vector3::new(0.0, 1.0, 0.0);
    line.common.owner_handle = block_handle;
    doc.add_entity(EntityType::Line(line))
        .expect("add block member");

    let dict_handle = doc.ensure_extension_dictionary(block_handle);
    let graph_handle = doc.allocate_handle();
    let mut graph = BlockEvaluationGraph::default();

    // Radial constraint: 3-4-5 triangle -> definition distance 5.
    let radial_handle = doc.allocate_handle();
    let mut radial = BlockDistanceConstraintParameter::default();
    radial.constraint.parameter.parameter.element.eval.node_id = RADIAL_NODE;
    radial.constraint.parameter.parameter.show_properties = true;
    radial.constraint.parameter.definition_base_point = Vector3::new(0.0, 0.0, 0.0);
    radial.constraint.parameter.definition_end_point = Vector3::new(3.0, 4.0, 0.0);
    radial.expression_name = "Radial".into();
    radial.expression_description = "radius".into();
    radial.value_set.values = vec![5.0, 10.0];
    let mut radial_object = DynamicBlockObject::new(
        "BLOCKRADIALCONSTRAINTPARAMETER",
        "AcDbBlockRadialConstraintParameter",
    );
    radial_object.handle = radial_handle;
    radial_object.owner = graph_handle;
    radial_object.data = DynamicBlockData::RadialConstraintParameter(Box::new(radial));
    doc.objects
        .insert(radial_handle, ObjectType::DynamicBlock(radial_object));
    graph.nodes.push(BlockEvaluationNode {
        id: 1,
        expression: radial_handle,
        ..Default::default()
    });

    let mut graph_object = DynamicBlockObject::new("ACAD_EVALUATION_GRAPH", "AcDbEvalGraph");
    graph_object.handle = graph_handle;
    graph_object.owner = dict_handle;
    graph_object.data = DynamicBlockData::EvaluationGraph(graph);
    doc.objects
        .insert(graph_handle, ObjectType::DynamicBlock(graph_object));
    let Some(ObjectType::Dictionary(dictionary)) = doc.objects.get_mut(&dict_handle) else {
        panic!("extension dictionary exists");
    };
    dictionary
        .entries
        .push(("ACAD_ENHANCEDBLOCK".into(), graph_handle));

    let mut insert_a = acadrust::entities::Insert::new("DYN", Vector3::new(10.0, 0.0, 0.0));
    insert_a.set_x_scale(1.0);
    insert_a.set_y_scale(1.0);
    insert_a.set_z_scale(1.0);
    let insert_a = doc
        .add_entity(EntityType::Insert(insert_a))
        .expect("add insert A");

    let mut insert_b = acadrust::entities::Insert::new("DYN", Vector3::new(20.0, 0.0, 0.0));
    insert_b.set_x_scale(2.0);
    insert_b.set_y_scale(2.0);
    insert_b.set_z_scale(2.0);
    let insert_b = doc
        .add_entity(EntityType::Insert(insert_b))
        .expect("add insert B");
    attach_saved_cache(
        &mut doc,
        insert_b,
        RADIAL_NODE,
        &[(0.0, 0.0, 0.0), (6.0, 8.0, 0.0)],
    );

    (doc, block_handle, insert_a, insert_b)
}

/// Attach a saved parameter evaluation cache at `node_id` to one INSERT: the
/// `AcDbBlockRepresentation`/`AppDataCache`/`ACAD_ENHANCEDBLOCKDATA` dictionary
/// chain under its extension dictionary, holding one point-pair XRecord.
fn attach_saved_cache(
    doc: &mut acadrust::CadDocument,
    insert: acadrust::Handle,
    node_id: i32,
    points: &[(f64, f64, f64)],
) {
    let mut cache = doc.ensure_extension_dictionary(insert);
    for key in [
        "AcDbBlockRepresentation",
        "AppDataCache",
        "ACAD_ENHANCEDBLOCKDATA",
    ] {
        let handle = doc.allocate_handle();
        let mut dictionary = Dictionary::new();
        dictionary.handle = handle;
        dictionary.owner = cache;
        dictionary.hard_owner = true;
        doc.objects
            .insert(handle, ObjectType::Dictionary(dictionary));
        let Some(ObjectType::Dictionary(parent)) = doc.objects.get_mut(&cache) else {
            panic!("parent dictionary exists");
        };
        parent.add_entry(key, handle);
        cache = handle;
    }
    let record_handle = doc.allocate_handle();
    let mut record = XRecord::named(node_id.to_string());
    record.handle = record_handle;
    record.owner = cache;
    record.entries = points
        .iter()
        .map(|(x, y, z)| XRecordEntry::point3d(10, *x, *y, *z))
        .collect();
    doc.objects
        .insert(record_handle, ObjectType::XRecord(record));
    let Some(ObjectType::Dictionary(parent)) = doc.objects.get_mut(&cache) else {
        panic!("cache dictionary exists");
    };
    parent.add_entry(node_id.to_string(), record_handle);
}

/// Attach a saved string evaluation cache (a visibility state name) at
/// `node_id` to one INSERT.
fn attach_saved_text_cache(
    doc: &mut acadrust::CadDocument,
    insert: acadrust::Handle,
    node_id: i32,
    text: &str,
) {
    let mut cache = doc.ensure_extension_dictionary(insert);
    for key in [
        "AcDbBlockRepresentation",
        "AppDataCache",
        "ACAD_ENHANCEDBLOCKDATA",
    ] {
        let handle = doc.allocate_handle();
        let mut dictionary = Dictionary::new();
        dictionary.handle = handle;
        dictionary.owner = cache;
        dictionary.hard_owner = true;
        doc.objects
            .insert(handle, ObjectType::Dictionary(dictionary));
        let Some(ObjectType::Dictionary(parent)) = doc.objects.get_mut(&cache) else {
            panic!("parent dictionary exists");
        };
        parent.add_entry(key, handle);
        cache = handle;
    }
    let record_handle = doc.allocate_handle();
    let mut record = XRecord::named(node_id.to_string());
    record.handle = record_handle;
    record.owner = cache;
    record.entries = vec![XRecordEntry::string(1, text)];
    doc.objects
        .insert(record_handle, ObjectType::XRecord(record));
    let Some(ObjectType::Dictionary(parent)) = doc.objects.get_mut(&cache) else {
        panic!("cache dictionary exists");
    };
    parent.add_entry(node_id.to_string(), record_handle);
}

/// A visibility-only dynamic definition "VIS" (a graph carrying one
/// `BlockVisibilityParameter`; no scalar property besides visibility) with two
/// model-space INSERTs whose saved caches select state "A" and state "B".
fn synthetic_visibility_insert_document() -> (acadrust::CadDocument, acadrust::Handle) {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("VIS");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    let mut line = acadrust::entities::Line::new();
    line.start = Vector3::new(0.0, 0.0, 0.0);
    line.end = Vector3::new(0.0, 1.0, 0.0);
    line.common.owner_handle = block_handle;
    let member = doc.add_entity(EntityType::Line(line)).expect("add member");

    let dict_handle = doc.ensure_extension_dictionary(block_handle);
    let parameter = BlockVisibilityParameter {
        handle: doc.allocate_handle(),
        owner: dict_handle,
        eval_node_id: VISIBILITY_NODE,
        name: "Visibility".into(),
        description: "state".into(),
        show_properties: true,
        all_blocks: vec![member],
        states: vec![
            BlockVisibilityState {
                name: "A".into(),
                visible_blocks: vec![member],
                visible_params: Vec::new(),
            },
            BlockVisibilityState {
                name: "B".into(),
                visible_blocks: Vec::new(),
                visible_params: Vec::new(),
            },
        ],
        ..BlockVisibilityParameter::default()
    };
    doc.block_visibility_params
        .insert(parameter.handle, parameter.clone());
    let parameter_handle = parameter.handle;
    doc.objects.insert(
        parameter_handle,
        ObjectType::BlockVisibilityParameter(Box::new(parameter)),
    );
    let graph_handle = doc.allocate_handle();
    let graph = BlockEvaluationGraph {
        nodes: vec![BlockEvaluationNode {
            id: 1,
            expression: parameter_handle,
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut graph_object = DynamicBlockObject::new("ACAD_EVALUATION_GRAPH", "AcDbEvalGraph");
    graph_object.handle = graph_handle;
    graph_object.owner = dict_handle;
    graph_object.data = DynamicBlockData::EvaluationGraph(graph);
    doc.objects
        .insert(graph_handle, ObjectType::DynamicBlock(graph_object));
    let Some(ObjectType::Dictionary(dictionary)) = doc.objects.get_mut(&dict_handle) else {
        panic!("extension dictionary exists");
    };
    dictionary
        .entries
        .push(("ACAD_ENHANCEDBLOCK".into(), graph_handle));

    let insert_a = doc
        .add_entity(EntityType::Insert(acadrust::entities::Insert::new(
            "VIS",
            Vector3::new(10.0, 0.0, 0.0),
        )))
        .expect("add insert A");
    attach_saved_text_cache(&mut doc, insert_a, VISIBILITY_NODE, "A");
    let insert_b = doc
        .add_entity(EntityType::Insert(acadrust::entities::Insert::new(
            "VIS",
            Vector3::new(20.0, 0.0, 0.0),
        )))
        .expect("add insert B");
    attach_saved_text_cache(&mut doc, insert_b, VISIBILITY_NODE, "B");
    (doc, block_handle)
}

fn import_document(doc: &acadrust::CadDocument) -> ImportedDrawing {
    let req = request(Vec::new());
    let stats = ReadStats::default();
    let importer = ImporterBuilder::new(&req, doc, stats, compute_identity(&[]));
    importer.run().expect("import the synthetic document")
}

/// The imported INSERT entities of the named block, in ascending entity-id
/// order.
fn dynamic_insert_entities(db: &cad_db::DrawingDatabase, block_name: &str) -> Vec<EntityId> {
    let block = db
        .block_by_name(block_name)
        .unwrap_or_else(|| panic!("{block_name} is imported"))
        .id;
    let mut ids: Vec<EntityId> = db
        .entities()
        .filter(|entity| {
            matches!(
                &entity.geometry,
                cad_domain::SemanticGeometry::Insert { block: target, .. } if *target == block
            )
        })
        .map(|entity| entity.id)
        .collect();
    ids.sort();
    ids
}

fn radial_value(parameters: &[DynamicBlockParameter]) -> DynamicBlockParameterValue {
    parameters
        .iter()
        .find(|parameter| parameter.name == "Radial")
        .expect("the Radial parameter is projected")
        .value
        .clone()
}

#[test]
pub(crate) fn importer_projects_per_insert_dynamic_parameter_values() {
    let (doc, _definition, _insert_a, _insert_b) = synthetic_dynamic_insert_document();
    let drawing = import_document(&doc);
    let db = &drawing.database;
    let block = db.block_by_name("DYN").expect("DYN is imported");

    // The definition keeps its default value (the R56 projection is unchanged).
    let definition_parameters = db
        .block_dynamic_parameters(block.id)
        .expect("definition parameters are recorded");
    let radial = definition_parameters
        .iter()
        .find(|parameter| parameter.name == "Radial")
        .expect("Radial on the definition");
    assert_eq!(radial.value, DynamicBlockParameterValue::Real(5.0));
    assert!(radial.read_only);

    // Each INSERT carries its own (read-only) saved state.
    let inserts = dynamic_insert_entities(db, "DYN");
    assert_eq!(inserts.len(), 2, "both synthetic INSERTs are imported");
    let first = db
        .entity_dynamic_parameters(inserts[0])
        .expect("insert A carries instance parameters");
    assert_eq!(radial_value(first), DynamicBlockParameterValue::Real(5.0));
    assert!(first.iter().all(|parameter| parameter.read_only));
    let second = db
        .entity_dynamic_parameters(inserts[1])
        .expect("insert B carries instance parameters");
    assert_eq!(radial_value(second), DynamicBlockParameterValue::Real(20.0));
    assert!(second.iter().all(|parameter| parameter.read_only));
    // The instance value differs from the definition while the definition
    // value stays untouched.
    assert_ne!(radial_value(first), radial_value(second));
    assert_eq!(
        db.block_dynamic_parameters(block.id)
            .expect("definition parameters")
            .iter()
            .find(|parameter| parameter.name == "Radial")
            .unwrap()
            .value,
        DynamicBlockParameterValue::Real(5.0)
    );
}

#[test]
pub(crate) fn per_insert_dynamic_parameter_values_survive_dwg_and_dxf_roundtrips() {
    let (doc, _definition, _insert_a, _insert_b) = synthetic_dynamic_insert_document();
    let dwg = acadrust::DwgWriter::write_to_vec(&doc).expect("write DWG");
    let from_dwg = acadrust::DwgReader::from_stream(std::io::Cursor::new(dwg))
        .read()
        .expect("read DWG");
    let dxf = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF");
    let from_dxf = acadrust::DxfReader::from_reader(std::io::Cursor::new(dxf))
        .expect("DXF reader")
        .read()
        .expect("read DXF");

    for roundtripped in [&from_dwg, &from_dxf] {
        let drawing = import_document(roundtripped);
        let db = &drawing.database;
        let inserts = dynamic_insert_entities(db, "DYN");
        assert_eq!(inserts.len(), 2, "both INSERTs survive the round trip");
        // The round trip may reorder entities; the two distinct instance
        // values (definition default 5 and scaled saved override 20) must both
        // still be present, one per reference.
        let mut values: Vec<DynamicBlockParameterValue> = inserts
            .iter()
            .map(|id| {
                radial_value(
                    db.entity_dynamic_parameters(*id)
                        .expect("each reference carries parameters"),
                )
            })
            .collect();
        values.sort_by(|left, right| {
            let DynamicBlockParameterValue::Real(left) = left else {
                panic!("Radial is a real value");
            };
            let DynamicBlockParameterValue::Real(right) = right else {
                panic!("Radial is a real value");
            };
            left.partial_cmp(right).expect("finite values compare")
        });
        assert_eq!(
            values,
            vec![
                DynamicBlockParameterValue::Real(5.0),
                DynamicBlockParameterValue::Real(20.0)
            ]
        );
    }
}

#[test]
pub(crate) fn an_ordinary_block_insert_has_no_instance_dynamic_parameters() {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("PLAIN");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    line.end = acadrust::types::Vector3::new(0.0, 1.0, 0.0);
    line.common.owner_handle = block_handle;
    doc.add_entity(EntityType::Line(line))
        .expect("add block member");
    let insert = acadrust::entities::Insert::new("PLAIN", Vector3::ZERO);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add insert");
    let drawing = import_document(&doc);
    let db = &drawing.database;
    let block = db.block_by_name("PLAIN").expect("PLAIN is imported");
    assert!(db.block_dynamic_parameters(block.id).is_none());
    assert!(db
        .entities()
        .all(|entity| db.entity_dynamic_parameters(entity.id).is_none()));
    assert!(drawing
        .report
        .diagnostics
        .iter()
        .all(|diagnostic| !diagnostic
            .code
            .starts_with("import.dynamic_block_instance_parameters")));
}

#[test]
pub(crate) fn non_uniformly_scaled_insert_records_no_instance_parameters_with_a_diagnostic() {
    let (mut doc, _definition, _insert_a, insert_b) = synthetic_dynamic_insert_document();
    let EntityType::Insert(reference) = doc.get_entity_mut(insert_b).expect("insert B exists")
    else {
        panic!("insert B is an INSERT");
    };
    reference.set_y_scale(3.0);
    let drawing = import_document(&doc);
    let db = &drawing.database;
    let inserts = dynamic_insert_entities(db, "DYN");
    assert_eq!(inserts.len(), 2);
    // Insert A (uniform) keeps its projected value; insert B has none.
    let projected: Vec<&[DynamicBlockParameter]> = inserts
        .iter()
        .filter_map(|id| db.entity_dynamic_parameters(*id))
        .collect();
    assert_eq!(projected.len(), 1);
    assert_eq!(
        radial_value(projected[0]),
        DynamicBlockParameterValue::Real(5.0)
    );
    let diagnostic = drawing
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.dynamic_block_instance_parameters")
        .expect("a partial diagnostic is recorded for the non-uniform reference");
    assert!(
        diagnostic
            .message
            .contains("dynamic_block_instance_scale_nonuniform"),
        "the diagnostic names the real reason: {}",
        diagnostic.message
    );
}

#[test]
pub(crate) fn visibility_only_dynamic_block_keeps_its_old_definition_shape_and_projects_instance_state(
) {
    let (doc, _definition) = synthetic_visibility_insert_document();
    let drawing = import_document(&doc);
    let db = &drawing.database;
    let block = db.block_by_name("VIS").expect("VIS is imported");
    // The pre-existing block-level contract is unchanged: visibility keeps its
    // own descriptor and the visibility-only definition has no parameter list.
    assert!(db.block_dynamic_parameters(block.id).is_none());
    let visibility = db
        .block_dynamic_visibility(block.id)
        .expect("the visibility descriptor is preserved");
    assert_eq!(visibility.active_state.as_deref(), Some("A"));
    // Each INSERT carries its own saved visibility state read-only.
    let inserts = dynamic_insert_entities(db, "VIS");
    assert_eq!(inserts.len(), 2);
    let state = |id| {
        db.entity_dynamic_parameters(id)
            .expect("the visibility-only reference carries instance parameters")
            .iter()
            .find(|parameter| parameter.name == "Visibility")
            .expect("the Visibility property is projected")
            .value
            .clone()
    };
    assert_eq!(
        state(inserts[0]),
        DynamicBlockParameterValue::Text("A".into())
    );
    assert_eq!(
        state(inserts[1]),
        DynamicBlockParameterValue::Text("B".into())
    );
}

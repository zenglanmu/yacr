#![allow(unused_imports, unused_macros)]
use super::*;

use acadrust::objects::{
    BlockAngularConstraintParameter, BlockDistanceConstraintParameter, BlockEvaluationGraph,
    BlockEvaluationNode, BlockLookupParameter, DynamicBlockData, DynamicBlockObject, ObjectType,
};
use cad_db::DynamicBlockParameterValue;

/// A synthetic dynamic definition whose evaluation graph carries radial,
/// diameter and angular constraint parameters plus a declarative lookup with
/// no action (the upstream empty read-only property).
pub(crate) fn synthetic_constraint_dynamic_document() -> (acadrust::CadDocument, acadrust::Handle) {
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

    // Radial constraint: 3-4-5 triangle -> distance 5.
    let radial_handle = doc.allocate_handle();
    let mut radial = BlockDistanceConstraintParameter::default();
    radial.constraint.parameter.parameter.element.eval.node_id = 101;
    radial.constraint.parameter.parameter.show_properties = true;
    radial.constraint.parameter.definition_base_point =
        acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    radial.constraint.parameter.definition_end_point = acadrust::types::Vector3::new(3.0, 4.0, 0.0);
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

    // Diameter constraint: 6-8-10 triangle -> distance 10.
    let diameter_handle = doc.allocate_handle();
    let mut diameter = BlockDistanceConstraintParameter::default();
    diameter.constraint.parameter.parameter.element.eval.node_id = 102;
    diameter.constraint.parameter.parameter.show_properties = true;
    diameter.constraint.parameter.definition_base_point =
        acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    diameter.constraint.parameter.definition_end_point =
        acadrust::types::Vector3::new(6.0, 8.0, 0.0);
    diameter.expression_name = "Diameter".into();
    diameter.expression_description = "diameter".into();
    diameter.value_set.values = vec![10.0];
    let mut diameter_object = DynamicBlockObject::new(
        "BLOCKDIAMETRICCONSTRAINTPARAMETER",
        "AcDbBlockDiametricConstraintParameter",
    );
    diameter_object.handle = diameter_handle;
    diameter_object.owner = graph_handle;
    diameter_object.data = DynamicBlockData::DiametricConstraintParameter(Box::new(diameter));
    doc.objects
        .insert(diameter_handle, ObjectType::DynamicBlock(diameter_object));
    graph.nodes.push(BlockEvaluationNode {
        id: 2,
        expression: diameter_handle,
        ..Default::default()
    });

    // Angular constraint: +X to +Y about the origin, saved clockwise by
    // AutoCAD, so the exposed counter-clockwise angle is 2*pi - pi/2.
    let angular_handle = doc.allocate_handle();
    let mut angular = BlockAngularConstraintParameter::default();
    angular.constraint.parameter.parameter.element.eval.node_id = 103;
    angular.constraint.parameter.parameter.show_properties = true;
    angular.center_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    angular.constraint.parameter.definition_base_point =
        acadrust::types::Vector3::new(1.0, 0.0, 0.0);
    angular.constraint.parameter.definition_end_point =
        acadrust::types::Vector3::new(0.0, 1.0, 0.0);
    angular.expression_name = "Angle".into();
    angular.expression_description = "angle".into();
    angular.value_set.values = vec![std::f64::consts::FRAC_PI_2];
    let mut angular_object = DynamicBlockObject::new(
        "BLOCKANGULARCONSTRAINTPARAMETER",
        "AcDbBlockAngularConstraintParameter",
    );
    angular_object.handle = angular_handle;
    angular_object.owner = graph_handle;
    angular_object.data = DynamicBlockData::AngularConstraintParameter(Box::new(angular));
    doc.objects
        .insert(angular_handle, ObjectType::DynamicBlock(angular_object));
    graph.nodes.push(BlockEvaluationNode {
        id: 3,
        expression: angular_handle,
        ..Default::default()
    });

    // Declarative lookup with no lookup action: upstream exposes it as an
    // empty read-only text property; our importer records it by name as
    // unresolved/Partial without inventing a value.
    let lookup_handle = doc.allocate_handle();
    let mut lookup = BlockLookupParameter::default();
    lookup.parameter.parameter.element.eval.node_id = 104;
    lookup.index = 77;
    lookup.lookup_name = "Size".into();
    lookup.lookup_description = "size".into();
    let mut lookup_object =
        DynamicBlockObject::new("BLOCKLOOKUPPARAMETER", "AcDbBlockLookupParameter");
    lookup_object.handle = lookup_handle;
    lookup_object.owner = graph_handle;
    lookup_object.data = DynamicBlockData::LookupParameter(Box::new(lookup));
    doc.objects
        .insert(lookup_handle, ObjectType::DynamicBlock(lookup_object));
    graph.nodes.push(BlockEvaluationNode {
        id: 4,
        expression: lookup_handle,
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
    (doc, block_handle)
}

#[test]
pub(crate) fn importer_projects_constraint_parameters_as_read_only_properties() {
    let (doc, _block_handle) = synthetic_constraint_dynamic_document();
    assert!(doc.is_dynamic_block(_block_handle));
    let req = request(Vec::new());
    let stats = ReadStats::default();
    let importer = ImporterBuilder::new(&req, &doc, stats, compute_identity(&[]));
    let drawing = importer.run().expect("import the synthetic document");
    let db = &drawing.database;
    let block = db.block_by_name("DYN").expect("DYN is imported");
    let parameters = db
        .block_dynamic_parameters(block.id)
        .expect("dynamic parameters are recorded");

    let radial = parameters
        .iter()
        .find(|parameter| parameter.name == "Radial")
        .expect("radial parameter");
    assert_eq!(radial.type_code, 1);
    assert_eq!(radial.units, 2);
    assert_eq!(radial.value, DynamicBlockParameterValue::Real(5.0));
    assert_eq!(
        radial.allowed_values,
        vec![
            DynamicBlockParameterValue::Real(5.0),
            DynamicBlockParameterValue::Real(10.0)
        ]
    );
    assert!(radial.read_only);
    assert!(radial.show);
    assert!(radial.visible);
    assert!(radial.parameter_handle.is_some());
    assert!(!radial.source_unresolved);

    let diameter = parameters
        .iter()
        .find(|parameter| parameter.name == "Diameter")
        .expect("diameter parameter");
    assert_eq!(diameter.value, DynamicBlockParameterValue::Real(10.0));
    assert_eq!(diameter.units, 2);
    assert!(diameter.read_only);
    assert!(!diameter.source_unresolved);

    let angle = parameters
        .iter()
        .find(|parameter| parameter.name == "Angle")
        .expect("angular parameter");
    assert_eq!(angle.units, 1);
    match &angle.value {
        DynamicBlockParameterValue::Real(value) => {
            let expected = 1.5 * std::f64::consts::PI;
            assert!((value - expected).abs() < 1e-9, "angle was {value}");
        }
        other => panic!("angular parameter is real, got {other:?}"),
    }
    assert!(angle.read_only);
    assert!(!angle.source_unresolved);

    let size = parameters
        .iter()
        .find(|parameter| parameter.name == "Size")
        .expect("the action-less lookup is still listed");
    assert_eq!(size.value, DynamicBlockParameterValue::Text(String::new()));
    assert!(size.read_only);
    assert!(size.source_unresolved);
    assert!(size.allowed_values.is_empty());

    let diagnostics: Vec<_> = drawing
        .report
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "import.dynamic_block_parameters")
        .collect();
    assert_eq!(diagnostics.len(), 1, "{:?}", drawing.report.diagnostics);
    assert!(
        diagnostics[0].message.contains("Size"),
        "the Partial diagnostic names the unresolved parameter: {}",
        diagnostics[0].message
    );
}

#[test]
pub(crate) fn an_ordinary_block_imports_without_dynamic_parameters() {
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
    let req = request(Vec::new());
    let stats = ReadStats::default();
    let importer = ImporterBuilder::new(&req, &doc, stats, compute_identity(&[]));
    let drawing = importer.run().expect("import the synthetic document");
    let db = &drawing.database;
    let block = db.block_by_name("PLAIN").expect("PLAIN is imported");
    assert!(db.block_dynamic_parameters(block.id).is_none());
    assert!(db.block_dynamic_visibility(block.id).is_none());
    assert!(drawing
        .report
        .diagnostics
        .iter()
        .all(|diagnostic| !diagnostic
            .code
            .starts_with("import.dynamic_block_parameters")));
}

#[test]
pub(crate) fn visibility_only_dynamic_block_keeps_its_old_descriptor_and_no_parameter_list() {
    let (doc, _block_handle, _handles) = synthetic_dynamic_document(false);
    let req = request(Vec::new());
    let stats = ReadStats::default();
    let importer = ImporterBuilder::new(&req, &doc, stats, compute_identity(&[]));
    let drawing = importer.run().expect("import the synthetic document");
    let db = &drawing.database;
    let block = db.block_by_name("DYN").expect("DYN is imported");
    assert!(db.block_dynamic_visibility(block.id).is_some());
    assert!(db.block_dynamic_parameters(block.id).is_none());
}

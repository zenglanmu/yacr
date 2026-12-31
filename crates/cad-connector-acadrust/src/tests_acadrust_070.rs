//! Contract tests for capabilities unlocked by acadrust 0.7.0.
//!
//! Two upstream additions are exercised end to end through the real DXF writer
//! and reader: the entity-level DSTYLE override (`dim_style_in_effect`) and
//! `Leader::hookline_start`, which together place a leader hook at the size
//! the entity's own override asks for.

use super::*;
use cad_db::DrawingDatabase;

mod decomposed_partial;
mod proxy_graphics;
mod reader_rewrites;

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

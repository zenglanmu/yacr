//! `SECTIONVIEW`: the section layer and its second paper viewport persist and
//! restore on open.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
        },
        draw_order: id as i64,
    }
}

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(Point3 { x, y, z });
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

fn database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (index, (a, c)) in [
        ([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        ([100.0, 0.0, 0.0], [100.0, 60.0, 0.0]),
        ([100.0, 60.0, 0.0], [0.0, 60.0, 0.0]),
        ([0.0, 60.0, 0.0], [0.0, 0.0, 0.0]),
    ]
    .iter()
    .enumerate()
    {
        b.insert_entity(line(index as u128 + 1, *a, *c)).unwrap();
    }
    b.insert_entity(box_body(10)).unwrap();
    b.finish().unwrap()
}

fn run(controller: &mut HostController, id: CommandId, payload: CommandPayload) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("drawing command");
}

#[test]
fn a_section_view_survives_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::SectionView,
        CommandPayload::SectionView(cad_app::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("section".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
    let section = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == section.id)
        .collect();
    assert!(rows.len() >= 8, "outline + hatch, got {}", rows.len());
    let mut max_x: f64 = 0.0;
    let mut max_y: f64 = 0.0;
    for entity in rows {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("section geometry must be lines");
        };
        max_x = max_x.max(start.x).max(end.x);
        max_y = max_y.max(start.y).max(end.y);
    }
    assert!((max_x - 100.0).abs() < 1e-9, "{max_x}");
    assert!((max_y - 40.0).abs() < 1e-9, "{max_y}");
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cut marker layer");
    let mark_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .collect();
    assert_eq!(mark_rows.len(), 7, "cut line + 4 arrow legs + 2 A labels");
    assert_eq!(sheet.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&mark.id),
        Some(&true),
        "the section viewport persists the hidden parent marker"
    );
}

#[test]
fn a_section_view_with_a_hatch_angle_survives_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::SectionView,
        CommandPayload::SectionView(cad_app::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: Some(0.0),
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("section-angle".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
    let section = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let mut rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == section.id)
        .collect();
    rows.sort_by_key(|entity| entity.draw_order);
    assert_eq!(rows.len(), 9, "4 outline lines + 5 horizontal hatch lines");
    for entity in rows.iter().skip(4) {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("section geometry must be lines");
        };
        assert!(
            (start.y - end.y).abs() < 1e-9,
            "the reopened hatch stays horizontal: {start:?} -> {end:?}"
        );
    }
}

#[test]
fn a_section_view_with_a_hatch_scale_survives_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::SectionView,
        CommandPayload::SectionView(cad_app::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: Some(2.0),
            view_scale: None,
            pattern: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("section-scale".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
    let section = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let mut rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == section.id)
        .collect();
    rows.sort_by_key(|entity| entity.draw_order);
    assert_eq!(
        rows.len(),
        9,
        "4 outline lines + 5 doubled-spacing 45 degree hatch lines"
    );
    let intercepts: Vec<f64> = rows
        .iter()
        .skip(4)
        .map(|entity| {
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                panic!("section geometry must be lines");
            };
            assert!(
                (end.y - end.x - (start.y - start.x)).abs() < 1e-9,
                "the reopened hatch stays at 45 degrees: {start:?} -> {end:?}"
            );
            start.y - start.x
        })
        .collect();
    for pair in intercepts.windows(2) {
        assert!(
            ((pair[1] - pair[0]) - 25.0).abs() < 1e-9,
            "the doubled 45 degree intercept step survives reopening: {}",
            pair[1] - pair[0]
        );
    }
}

#[test]
fn a_section_view_with_a_view_scale_survives_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::SectionView,
        CommandPayload::SectionView(cad_app::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: Some(2.0),
            pattern: None,
        }),
    );
    let before_matrix = source
        .drawing()
        .expect("drawing")
        .layouts()
        .next()
        .expect("sheet")
        .viewports[1]
        .model_to_paper
        .matrix;
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("section-view-scale".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
    assert_eq!(
        sheet.viewports[1].model_to_paper.matrix, before_matrix,
        "the VIEWSCALE section viewport transform persists through save and reopen"
    );
    let section = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == section.id)
        .collect();
    assert_eq!(
        rows.len(),
        15,
        "4 outline lines + 11 default 45 degree hatch lines"
    );
}

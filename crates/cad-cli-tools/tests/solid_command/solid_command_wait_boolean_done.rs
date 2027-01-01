#![allow(unused_imports, unused_macros)]
use super::*;

/// Poll the controller until the worker settles (the real kernel is slower than
/// the fake one, so this waits on the public poll contract, not a fixed sleep).
pub(crate) fn wait_boolean_done(controller: &mut HostController) -> cad_domain::ObjectId {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        match controller.poll_solid_boolean() {
            SolidBooleanPoll::Running => {
                assert!(
                    std::time::Instant::now() < deadline,
                    "the real boolean did not settle"
                );
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            SolidBooleanPoll::Done { object, .. } => return object,
            other => panic!("the real kernel should fold two boxes, got {other:?}"),
        }
    }
}
#[test]
pub(crate) fn union_commits_one_body_through_the_background_job() {
    let mut controller = modeler_controller();
    let (first, second) = overlapping_boxes(&mut controller);
    select_bodies(&mut controller, &[first, second]);
    start_boolean(&mut controller, ExtendedCommandId::Union);
    assert_eq!(solid_count(&controller), 2, "the command wrote nothing yet");

    let object = wait_boolean_done(&mut controller);
    assert_eq!(solid_count(&controller), 1, "one combined body");
    let document = controller.document_id;
    let entity = controller.application.workspace.documents[&document]
        .drawing
        .entities()
        .find(|entity| entity.object.id == object)
        .expect("the combined row exists");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("UNION must commit a Body3d");
    };
    assert_eq!(body.kind, cad_domain::BodyKind::Solid);
    assert!(
        body.exact_brep().is_some(),
        "the result keeps exact geometry"
    );
    assert!(!body.display.mesh.triangles.is_empty());

    // One undo restores both operands.
    controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                controller.viewport_id,
                CommandId::Undo,
                CommandPayload::None,
            ),
        )
        .expect("undo");
    assert_eq!(solid_count(&controller), 2, "one undo restores the group");
    assert!(
        !controller.application.workspace.documents[&document]
            .drawing
            .entities()
            .any(|entity| entity.object.id == object),
        "the combined body is gone after undo"
    );
}
#[test]
pub(crate) fn subtract_commits_one_body_through_the_background_job() {
    let mut controller = modeler_controller();
    let (first, second) = overlapping_boxes(&mut controller);
    select_bodies(&mut controller, &[first, second]);
    start_boolean(&mut controller, ExtendedCommandId::Subtract);

    let object = wait_boolean_done(&mut controller);
    assert_eq!(solid_count(&controller), 1, "first minus second");
    let document = controller.document_id;
    let entity = controller.application.workspace.documents[&document]
        .drawing
        .entities()
        .find(|entity| entity.object.id == object)
        .expect("the difference row exists");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("SUBTRACT must commit a Body3d");
    };
    assert_eq!(body.kind, cad_domain::BodyKind::Solid);
    assert!(body.exact_brep().is_some());
}

// ---- ADR-0036 phase C3a: MASSPROP through the real kernel -----------------
//
// MASSPROP is a read: the modeler runs on the command thread against the stored
// exact B-rep. **Evidence boundary**: Linux x86-64 contract only; no GPU,
// window, carrier, pixel or performance claim.
/// Every stored `AcDb3dSolid` row id, in insertion order.
pub(crate) fn solid_ids(controller: &HostController) -> Vec<EntityId> {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entities()
        .filter(|entity| entity.object.type_key == "AcDb3dSolid")
        .map(|entity| entity.id)
        .collect()
}
/// The first `massprop.object` row, or a panic naming what was reported.
pub(crate) fn massprop_object(controller: &mut HostController) -> cad_domain::Diagnostic {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::MassProp,
                CommandPayload::None,
            ),
        )
        .expect("MASSPROP measures an exact solid body");
    outcome
        .diagnostics
        .into_iter()
        .find(|diagnostic| diagnostic.code == "massprop.object")
        .unwrap_or_else(|| panic!("no massprop.object row"))
}
#[test]
pub(crate) fn massprop_reports_a_real_box_volume_area_and_requested_accuracy() {
    let mut controller = modeler_controller();
    run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)],
    );
    let ids = solid_ids(&controller);
    assert_eq!(ids.len(), 1, "one unit box");
    select_bodies(&mut controller, &ids);

    let row = massprop_object(&mut controller);
    assert_eq!(row.object.map(|object| object.0), Some(ids[0].0));
    let text = row.message;
    assert!(text.contains("volume=1.000000"), "{text}");
    assert!(text.contains("surface_area=6.000000"), "{text}");
    assert!(
        text.contains("centroid=(0.500000, 0.500000, 0.500000)"),
        "{text}"
    );
    assert!(
        text.contains("estimated at requested relative accuracy 1e-6, not a proved bound"),
        "{text}"
    );
    assert!(!text.contains("analytic"), "{text}");
    assert_eq!(solid_count(&controller), 1, "a read writes nothing");
}
/// Inverted from `massprop_refuses_a_real_curved_cylinder_as_not_liftable`: a
/// curved body now lifts (P2.1b part 2), so `MASSPROP` measures it against the
/// closed form instead of refusing it.
///
/// The `massprop.body_not_liftable` path is still covered — by the crate that can
/// author a *curved-but-unrepresentable* body (`cad-kernel-solidcore`'s unit
/// tests: a curved face with no `(u, v)` domain, a boundary with no exact pcurve)
/// and by `cad-app`'s fake-modeler test. No CLI command can author such a face,
/// so inventing one here would be a fabricated operand.
#[test]
pub(crate) fn massprop_measures_a_real_curved_cylinder_against_its_closed_form() {
    use std::f64::consts::PI;
    let mut controller = modeler_controller();
    let document = controller.document_id;
    // Radius 2, height 5: V = πr²h = 20π, A = 2πr² + 2πrh = 8π + 20π = 28π.
    run_body(
        &mut controller,
        ExtendedCommandId::Cylinder,
        vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(0.0, 0.0, 5.0)],
    );
    let ids = solid_ids(&controller);
    select_bodies(&mut controller, &ids);
    let revision = controller.application.workspace.documents[&document]
        .drawing
        .revision();

    let row = massprop_object(&mut controller);
    assert_eq!(row.object.map(|object| object.0), Some(ids[0].0));
    let text = row.message;
    let volume = 20.0 * PI;
    let area = 28.0 * PI;
    assert!(
        text.contains(&format!("volume={volume:.6}")),
        "volume {volume:.6}: {text}"
    );
    assert!(
        text.contains(&format!("surface_area={area:.6}")),
        "area {area:.6}: {text}"
    );
    // The axis centroid prints with a signed zero, so only the height and the
    // zero plane are pinned.
    assert!(
        text.contains("0.000000, 0.000000, 2.500000)"),
        "centroid at mid-height: {text}"
    );
    assert!(
        text.contains("estimated at requested relative accuracy 1e-6, not a proved bound"),
        "{text}"
    );
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .revision(),
        revision,
        "a read writes nothing"
    );
    assert_eq!(solid_count(&controller), 1, "the cylinder stays");
}

// ---------------------------------------------------------------------------
// ADR-0036 P3a: a real modeler BOX survives a DXF save/open as an exact body.
// ---------------------------------------------------------------------------
/// Signed volume of a closed, outward-wound triangle mesh (divergence formula).
pub(crate) fn mesh_volume(mesh: &cad_domain::Mesh) -> f64 {
    let mut volume = 0.0;
    for triangle in &mesh.triangles {
        let a = mesh.vertices[triangle[0] as usize];
        let b = mesh.vertices[triangle[1] as usize];
        let c = mesh.vertices[triangle[2] as usize];
        volume += a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x)
            + a.z * (b.x * c.y - b.y * c.x);
    }
    volume / 6.0
}
/// BOX → DXF bytes → re-import keeps a single `Body3d` whose exact B-rep is the
/// planar box, written as ACIS SAT text in a `3DSOLID`.
///
/// **Evidence boundary**: this is a Linux x86-64 contract test proving our own
/// writer/reader agreement. No third-party CAD application opens the file, and
/// nothing here is GPU, pixel or vendor-compatibility evidence.
#[test]
pub(crate) fn a_modeler_box_survives_a_dxf_round_trip_as_an_exact_solid3d() {
    use cad_connector_acadrust::export::{
        export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
    };
    use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

    let mut controller = modeler_controller();
    let document = controller.document_id;
    let body = run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)],
    );
    assert!(body.is_exact(), "the modeler BOX carries an exact B-rep");

    let database = controller.application.workspace.documents[&document]
        .drawing
        .clone();
    let (bytes, report) = export(&ExportRequest {
        database: &database,
        document_id: document,
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports as DXF text");
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("3DSOLID"),
        "the exact body is written as a 3DSOLID record"
    );
    let messages: Vec<&str> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.acis_solid")
        .map(|entry| entry.message.as_str())
        .collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("no third-party CAD reader was used to verify")),
        "the report states the evidence boundary: {messages:?}"
    );
    assert!(
        messages.iter().all(|message| !message.contains("AutoCAD")
            && !message.contains("verified by a CAD application")),
        "the report never claims third-party verification: {messages:?}"
    );

    let imported = AcadrustImporter::new()
        .import(
            &ImportRequest {
                document: DocumentId(2),
                database: cad_domain::DatabaseId(2),
                bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
                limits: ImportLimits::default(),
                generation: 0,
                xref: None,
            },
            &|| false,
        )
        .expect("the exported DXF re-imports")
        .database;

    let bodies: Vec<&Body3d> = imported
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Body3d(body) => Some(body.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(bodies.len(), 1, "one body row, not a mesh copy");
    let imported_body = bodies[0];
    assert_eq!(
        imported_body.kind,
        cad_domain::BodyKind::Solid,
        "a 3DSOLID with an exact B-rep lifts back as a Solid"
    );
    assert!(
        imported_body.is_exact(),
        "the SAT payload is the exact planar B-rep, not a display cache"
    );
    let volume = mesh_volume(&imported_body.display.mesh);
    assert!(
        (volume - 1.0).abs() < 1e-3,
        "a 1×1×1 BOX keeps volume 1 through the round trip, got {volume}"
    );
}

// ---------------------------------------------------------------------------
// ADR-0036 P2.0: CHAMFEREDGE through the **real** solidcore modeler.
// ---------------------------------------------------------------------------
/// The stored exact B-rep of one `AcDb3dSolid` row.
pub(crate) fn stored_brep(controller: &HostController, id: EntityId) -> cad_domain::BrepData {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    body.exact_brep().expect("the body is exact").clone()
}
pub(crate) fn face_count(brep: &cad_domain::BrepData) -> usize {
    brep.shells.iter().map(|shell| shell.faces.len()).sum()
}
pub(crate) fn revision_of(controller: &HostController) -> cad_domain::Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}
pub(crate) fn set_chamfer_distances(controller: &mut HostController, a: f64, b: f64) {
    controller
        .session
        .set_tool_parameter(ToolParameter::ChamferDistanceA, ToolValue::Number(a))
        .expect("A is a legal set-back");
    controller
        .session
        .set_tool_parameter(ToolParameter::ChamferDistanceB, ToolValue::Number(b))
        .expect("B is a legal set-back");
}
/// Run CHAMFEREDGE with the host-built payload (the real kernel seam; the pick
/// itself is a `cad-host`/`cad-app` contract, not a CLI one).
pub(crate) fn chamfer_edge(
    controller: &mut HostController,
    body: EntityId,
    seed: Point3,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        command(
            document,
            viewport,
            CommandId::Extended(ExtendedCommandId::ChamferEdge),
            CommandPayload::SolidEdgeSeed {
                body: SelectionRef {
                    document,
                    entity: body,
                    instance: InstancePath::default(),
                    sub_element: None,
                },
                seed,
            },
        ),
    )
}
pub(crate) fn set_fillet_radius(controller: &mut HostController, radius: f64) {
    controller
        .session
        .set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(radius))
        .expect("a positive radius is a legal fillet");
}
/// Run FILLETEDGE with the host-built payload, mirroring [`chamfer_edge`].
pub(crate) fn fillet_edge(
    controller: &mut HostController,
    body: EntityId,
    seed: Point3,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        command(
            document,
            viewport,
            CommandId::Extended(ExtendedCommandId::FilletEdge),
            CommandPayload::SolidEdgeSeed {
                body: SelectionRef {
                    document,
                    entity: body,
                    instance: InstancePath::default(),
                    sub_element: None,
                },
                seed,
            },
        ),
    )
}
/// Run CHAMFEREDGE with the host-built **multi-edge** payload (Round 61): one
/// selected body and the ordered seed list. The real kernel resolves each seed
/// on the evolving body; the command commits one transaction.
pub(crate) fn chamfer_edge_seeds(
    controller: &mut HostController,
    body: EntityId,
    seeds: Vec<Point3>,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        command(
            document,
            viewport,
            CommandId::Extended(ExtendedCommandId::ChamferEdge),
            CommandPayload::SolidEdgeSeeds {
                body: SelectionRef {
                    document,
                    entity: body,
                    instance: InstancePath::default(),
                    sub_element: None,
                },
                seeds,
            },
        ),
    )
}
/// Run FILLETEDGE with the host-built **multi-edge** payload (Round 61),
/// mirroring [`chamfer_edge_seeds`].
pub(crate) fn fillet_edge_seeds(
    controller: &mut HostController,
    body: EntityId,
    seeds: Vec<Point3>,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        command(
            document,
            viewport,
            CommandId::Extended(ExtendedCommandId::FilletEdge),
            CommandPayload::SolidEdgeSeeds {
                body: SelectionRef {
                    document,
                    entity: body,
                    instance: InstancePath::default(),
                    sub_element: None,
                },
                seeds,
            },
        ),
    )
}
/// The volume `MASSPROP` printed for the first body row (six decimals, the
/// report's own precision).
pub(crate) fn massprop_volume(controller: &mut HostController) -> f64 {
    let text = massprop_object(controller).message;
    let start = text
        .find("volume=")
        .unwrap_or_else(|| panic!("no volume in the massprop row: {text}"))
        + "volume=".len();
    let rest = &text[start..];
    let end = rest
        .find(' ')
        .unwrap_or_else(|| panic!("the volume is not terminated: {text}"));
    rest[..end]
        .parse()
        .unwrap_or_else(|error| panic!("volume {:?} is not a number: {error}", &rest[..end]))
}

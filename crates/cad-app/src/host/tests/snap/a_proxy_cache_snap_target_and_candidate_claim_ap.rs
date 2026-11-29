#![allow(unused_imports, unused_macros)]
use super::*;

/// The target and the candidate it resolves must both say "proxy cache, and
/// approximate": the source and the precision are two statements about the same
/// evidence, so a `ProxyCache` target that claimed `Analytic` would overstate it.
#[test]
pub(crate) fn a_proxy_cache_snap_target_and_candidate_claim_approximate_precision() {
    let start = p(0.0, 0.0);
    let end = p(10.0, 0.0);
    let drawing = drawing_with(vec![(7, "TCH_BODY", SemanticGeometry::Line { start, end })]);
    let source = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(7),
        instance: InstancePath::default(),
        sub_element: None,
    };
    let target = crate::host::databases::body_aware_target(
        &drawing,
        source,
        GeometrySource::ProxyCache,
        SemanticGeometry::Line { start, end },
    );
    assert_eq!(
        target.geometry_source,
        GeometrySource::ProxyCache,
        "the proxy provenance must survive the target build"
    );
    assert_eq!(
        target.precision,
        Precision::Approximate { error_bound: None },
        "a synthesized stand-in cannot claim analytic precision"
    );

    // The same claim reaches the resolved candidate, which is what the measure
    // path consumes: there is no second place where the precision is invented.
    let candidates = crate::host::databases::resolve_candidates(
        std::slice::from_ref(&target),
        p(0.0, 0.5),
        1.0,
        &SpaceId::Model,
        "test",
        &TolerancePolicy::default(),
    )
    .unwrap();
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.kind == cad_measure::SnapKind::Endpoint)
        .unwrap_or_else(|| panic!("the LINE endpoint resolves: {candidates:?}"));
    assert_eq!(candidate.point, start);
    assert_eq!(candidate.geometry_source, GeometrySource::ProxyCache);
    assert_eq!(
        candidate.precision,
        Precision::Approximate { error_bound: None }
    );

    // The analytic path is unchanged: the very same line with an analytic source
    // keeps its `Analytic` claim, so the proxy rule did not weaken plain lines.
    let analytic = crate::host::databases::body_aware_target(
        &drawing,
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(7),
            instance: InstancePath::default(),
            sub_element: None,
        },
        GeometrySource::Analytic,
        SemanticGeometry::Line { start, end },
    );
    assert_eq!(analytic.geometry_source, GeometrySource::Analytic);
    assert_eq!(analytic.precision, Precision::Analytic);
}
#[test]
pub(crate) fn a_raw_pick_beside_an_analytic_snap_reports_user_points() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let command = measure_command(&controller);
    let outcome = controller
        .application
        .evaluate_measurement(
            &SpaceId::Model,
            &command,
            cad_db::MeasurementAlgorithm::Distance3d,
            vec![p(0.0, 0.0), p(10.0, 0.0)],
            &[
                input_snap(
                    cad_measure::SnapKind::Endpoint,
                    Precision::Analytic,
                    GeometrySource::Analytic,
                ),
                // The second point is a raw pick, so the value is not derived
                // purely from object geometry.
                None,
            ],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(record.source, GeometrySource::UserPoints);
    assert_eq!(
        record.precision,
        Precision::Analytic,
        "a raw pick makes no precision claim; the snap's Analytic claim stands"
    );
}
#[test]
pub(crate) fn a_mixed_direct_and_kernel_mesh_snap_reports_the_least_authoritative_source() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let command = measure_command(&controller);
    let outcome = controller
        .application
        .evaluate_measurement(
            &SpaceId::Model,
            &command,
            cad_db::MeasurementAlgorithm::Distance3d,
            vec![p(0.0, 0.0), p(10.0, 0.0)],
            &[
                input_snap(
                    cad_measure::SnapKind::Endpoint,
                    Precision::Analytic,
                    GeometrySource::DirectMesh,
                ),
                input_snap(
                    cad_measure::SnapKind::Endpoint,
                    Precision::Analytic,
                    GeometrySource::KernelMesh,
                ),
            ],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(
        record.source,
        GeometrySource::DirectMesh,
        "the display mesh is the weakest source, so it governs the summary"
    );
}
#[test]
pub(crate) fn a_pick_list_that_is_not_parallel_to_the_points_is_refused() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let command = measure_command(&controller);
    let error = controller
        .application
        .evaluate_measurement(
            &SpaceId::Model,
            &command,
            cad_db::MeasurementAlgorithm::Distance3d,
            vec![p(0.0, 0.0), p(10.0, 0.0)],
            &[input_snap(
                cad_measure::SnapKind::Endpoint,
                Precision::Analytic,
                GeometrySource::Analytic,
            )],
        )
        .expect_err("a short snap array cannot be attributed point by point");
    let message = error.to_string();
    assert!(
        message.contains("measurement.snaps_not_parallel"),
        "the refusal must be named: {message}"
    );
}
#[test]
pub(crate) fn non_body_snap_targets_keep_their_pick_geometry_source() {
    let mesh = Mesh {
        vertices: vec![p(0.0, 0.0), p(10.0, 0.0), p(0.0, 10.0)],
        triangles: vec![[0, 1, 2]],
        ..Mesh::default()
    };
    let drawing = drawing_with(vec![
        (
            1,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(10.0, 0.0),
            },
        ),
        (2, "AcDbSubDMesh", SemanticGeometry::Mesh(mesh)),
    ]);
    let targets = crate::host::databases::snap_targets_for(&drawing, DocumentId(1));
    let source_of = |id: u128| {
        targets
            .iter()
            .find(|target| target.source.entity == EntityId(id))
            .unwrap_or_else(|| panic!("entity {id} has a snap target"))
            .geometry_source
            .clone()
    };
    assert_eq!(
        source_of(1),
        GeometrySource::Analytic,
        "an analytic LINE target keeps its analytic source"
    );
    assert_eq!(
        source_of(2),
        GeometrySource::DirectMesh,
        "a Mesh pick is a direct mesh, not the SnapTarget::new Analytic default"
    );
}

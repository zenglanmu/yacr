#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn aperture_token_widens_the_snap_pick_aperture() {
    // The live `resolve_snap` path reads the session policy
    // (`SessionState::interaction_tolerance`), not `TolerancePolicy::default()`
    // directly. The demo's bottom line is `(0,0)-(4000,0)`; at ortho scale 1 the
    // cursor `(2000, 15)` is 15 logical pixels from its midpoint/perpendicular
    // foot, and every other candidate is hundreds of pixels away.
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    // The 4133 default leaves midpoint off (AutoCAD's initial value); this
    // aperture test is about distance, so enable the midpoint bit explicitly.
    controller
        .set_osnap_mode(
            crate::SessionState::DEFAULT_OSNAP_MODE | crate::SessionState::OSMODE_MIDPOINT,
        )
        .unwrap();
    assert!(
        controller.resolve_snap(p(2000.0, 5.0)).unwrap().is_some(),
        "inside the configured 12 px aperture"
    );
    assert!(
        controller.resolve_snap(p(2000.0, 15.0)).unwrap().is_none(),
        "outside the configured 12 px aperture"
    );

    let command = crate::Command {
        schema_version: 1,
        id: crate::CommandId::Extended(crate::ExtendedCommandId::Aperture),
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: crate::CommandPayload::LayerWalk(vec!["30".into()]),
    };
    controller
        .application
        .execute(&mut controller.session, command)
        .expect("APERTURE 30 is admitted");
    let candidate = controller
        .resolve_snap(p(2000.0, 15.0))
        .unwrap()
        .expect("the 30 px session aperture reaches the midpoint");
    assert_eq!(candidate.point, p(2000.0, 0.0));
}

// -------------------------------- stored display-edge snap (SKP carriers) ---
/// One drawing holding the given `(id, type_key, geometry)` rows on layer `0`.
pub(crate) fn drawing_with(rows: Vec<(u128, &str, SemanticGeometry)>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, type_key, geometry) in rows {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id),
                    type_key: type_key.into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(id),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry,
                draw_order: id as i64,
            })
            .unwrap();
    }
    builder.finish().unwrap()
}
pub(crate) fn edge_body(edges: Vec<Vec<Point3>>, precision: Precision) -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Unknown,
        exact: BodyExact::Unavailable {
            reason: "test-display-only".into(),
        },
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges,
            tolerance: None,
            precision,
            completeness: Completeness::Complete,
        },
    }))
}
pub(crate) fn straight_edge() -> Vec<Vec<Point3>> {
    vec![vec![p(0.0, 0.0), p(10.0, 0.0)]]
}
#[cfg(feature = "formats-skp")]
#[test]
pub(crate) fn skp_body_and_wire_carriers_expose_endpoint_and_midpoint_snaps() {
    for type_key in [
        cad_connector_skp::SKP_MESH_TYPE_KEY,
        cad_connector_skp::SKP_EDGE_TYPE_KEY,
    ] {
        let drawing = drawing_with(vec![(
            1,
            type_key,
            edge_body(
                straight_edge(),
                Precision::Approximate {
                    error_bound: Some(0.25),
                },
            ),
        )]);
        let endpoint =
            snap_candidates_near(&drawing, DocumentId(1), p(0.0, 0.5), 1.0, SpaceId::Model)
                .unwrap()
                .into_iter()
                .find(|candidate| candidate.kind == cad_measure::SnapKind::Endpoint)
                .unwrap_or_else(|| panic!("{type_key} stores a real edge start"));
        assert_eq!(endpoint.point, p(0.0, 0.0));
        assert_eq!(
            endpoint.precision,
            Precision::Approximate {
                error_bound: Some(0.25)
            },
            "the candidate reports the body's display precision, not Analytic"
        );
        assert_eq!(endpoint.geometry_source, GeometrySource::DirectMesh);

        let middle =
            snap_candidates_near(&drawing, DocumentId(1), p(5.0, 0.5), 1.0, SpaceId::Model)
                .unwrap();
        assert!(
            middle.iter().any(|candidate| {
                candidate.kind == cad_measure::SnapKind::Midpoint && candidate.point == p(5.0, 0.0)
            }),
            "{type_key}: {middle:?}"
        );
    }
}
#[cfg(feature = "formats-skp")]
#[test]
pub(crate) fn a_triangle_only_skp_mesh_is_not_an_edge_snap_target() {
    let mesh = Mesh {
        vertices: vec![p(0.0, 0.0), p(10.0, 0.0), p(0.0, 10.0)],
        triangles: vec![[0, 1, 2]],
        ..Mesh::default()
    };
    let drawing = drawing_with(vec![(
        1,
        cad_connector_skp::SKP_MESH_TYPE_KEY,
        SemanticGeometry::Mesh(mesh),
    )]);
    // ADR-0109 makes real mesh vertices endpoint targets, so the apex may snap.
    // What a triangle-only mesh must never offer is a midpoint: it has no stored
    // edge (no per-triangle source key here), so there is no edge to halve.
    let candidates =
        snap_candidates_near(&drawing, DocumentId(1), p(0.0, 0.0), 1.0, SpaceId::Model).unwrap();
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate.kind != cad_measure::SnapKind::Midpoint),
        "a triangle-only mesh has no stored edge midpoint: {candidates:?}"
    );
}
#[test]
pub(crate) fn an_acis_body_is_not_an_edge_snap_target() {
    // ACIS bodies carry a display tessellation, not stored document edges, so
    // even a non-empty edge list must not become a snap source.
    let drawing = drawing_with(vec![(
        1,
        "AcDb3dSolid",
        edge_body(straight_edge(), Precision::Unknown),
    )]);
    assert!(
        snap_candidates_near(&drawing, DocumentId(1), p(0.0, 0.5), 1.0, SpaceId::Model,)
            .unwrap()
            .is_empty()
    );
    assert!(
        snap_candidates_near(&drawing, DocumentId(1), p(5.0, 0.5), 1.0, SpaceId::Model,)
            .unwrap()
            .is_empty()
    );
}

// -------------------------------------- measurement provenance summary ---
pub(crate) fn measure_command(controller: &HostController) -> crate::Command {
    crate::Command {
        schema_version: 1,
        id: crate::CommandId::Measure,
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: crate::CommandPayload::None,
    }
}
pub(crate) fn input_snap(
    kind: cad_measure::SnapKind,
    precision: Precision,
    geometry_source: GeometrySource,
) -> Option<InputSnap> {
    Some(InputSnap {
        kind,
        precision,
        geometry_source,
        logical_pixel_distance: 1.0,
    })
}
#[test]
pub(crate) fn a_measurement_from_body_snaps_records_mesh_provenance_and_weakest_precision() {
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
                    cad_measure::SnapKind::Midpoint,
                    Precision::Unknown,
                    GeometrySource::DirectMesh,
                ),
            ],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(
        record.source,
        GeometrySource::DirectMesh,
        "a body-snapped measurement is derived from mesh geometry"
    );
    assert_eq!(
        record.precision,
        Precision::Unknown,
        "the weakest snapped precision governs the record"
    );
}
#[test]
pub(crate) fn one_snapped_and_one_raw_pick_keeps_the_snap_claim_at_its_measured_strength() {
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
                    Precision::Approximate {
                        error_bound: Some(0.5),
                    },
                    GeometrySource::DirectMesh,
                ),
                // A raw pick contributes no precision claim: it must not
                // strengthen or weaken the snapped point's statement.
                None,
            ],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(record.source, GeometrySource::DirectMesh);
    assert_eq!(
        record.precision,
        Precision::Approximate {
            error_bound: Some(0.5)
        }
    );
}
#[test]
pub(crate) fn a_measurement_with_no_snapped_point_stays_a_user_point_measurement() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let command = measure_command(&controller);
    let outcome = controller
        .application
        .evaluate_measurement(
            &SpaceId::Model,
            &command,
            cad_db::MeasurementAlgorithm::Distance3d,
            vec![p(0.0, 0.0), p(10.0, 0.0)],
            &[],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(record.source, GeometrySource::UserPoints);
    assert_eq!(record.precision, Precision::Analytic);
}
#[test]
pub(crate) fn a_pure_analytic_snap_reports_analytic_provenance() {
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
                input_snap(
                    cad_measure::SnapKind::Endpoint,
                    Precision::Analytic,
                    GeometrySource::Analytic,
                ),
            ],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(
        record.source,
        GeometrySource::Analytic,
        "a LINE/POLYLINE snap stays analytic; it is not a mesh-derived value"
    );
    assert_eq!(record.precision, Precision::Analytic);
}
#[test]
pub(crate) fn a_proxy_cache_snap_reports_proxy_cache_provenance() {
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
                input_snap(
                    cad_measure::SnapKind::Endpoint,
                    Precision::Approximate { error_bound: None },
                    GeometrySource::ProxyCache,
                ),
            ],
        )
        .unwrap();
    let record = outcome.measurement.expect("the distance is a measurement");
    assert_eq!(
        record.source,
        GeometrySource::ProxyCache,
        "a vendor proxy cache is weaker evidence than analytic geometry"
    );
    assert_eq!(
        record.precision,
        Precision::Approximate { error_bound: None },
        "a proxy cache's stand-in points are sampled from a display snapshot: \
         the record may not claim analytic precision"
    );
}

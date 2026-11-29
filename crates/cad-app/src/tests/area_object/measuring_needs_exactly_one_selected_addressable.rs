#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn measuring_needs_exactly_one_selected_addressable_entity() {
    let (mut app, mut session) = app_with_objects();
    let before_revision = revision(&app);

    // Nothing selected.
    assert!(session.selection.is_empty());
    let error = area_object(&mut app, &mut session).expect_err("0 selected is a refusal");
    assert!(
        error.to_string().contains("area.object.selection_empty"),
        "{error}"
    );

    // Two selected: no partial result, no "first one wins".
    select(&mut app, &mut session, &[CIRCLE_R2, RECT_4X3]).expect("select two");
    assert_eq!(session.selection.len(), 2);
    let error = area_object(&mut app, &mut session).expect_err("2 selected is a refusal");
    assert!(
        error.to_string().contains("area.object.selection_multiple"),
        "{error}"
    );

    // A payload is refused: the selection is the only input.
    select(&mut app, &mut session, &[CIRCLE_R2]).expect("select");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::AreaObject,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("a payload is refused");
    assert!(
        error.to_string().contains("area.object.invalid_payload"),
        "{error}"
    );

    // A sub-element has no addressable entity identity, so it has no stored area.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(CIRCLE_R2),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    let error = area_object(&mut app, &mut session).expect_err("a sub-element ref is refused");
    assert!(
        error.to_string().contains("area.object.not_addressable"),
        "{error}"
    );

    // A block-instance member is not addressable either.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(CIRCLE_R2),
        instance: InstancePath(vec![EntityId(1)]),
        sub_element: None,
    }]);
    let error = area_object(&mut app, &mut session).expect_err("an instance member is refused");
    assert!(
        error.to_string().contains("area.object.not_addressable"),
        "{error}"
    );

    // A ref for another document is refused rather than resolved here.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(CIRCLE_R2),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = area_object(&mut app, &mut session).expect_err("another document's ref");
    assert!(
        error.to_string().contains("area.object.target_missing"),
        "{error}"
    );

    // A stale ref (the entity does not exist) is refused by name too.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(9999),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = area_object(&mut app, &mut session).expect_err("a missing entity");
    assert!(
        error.to_string().contains("area.object.target_missing"),
        "{error}"
    );

    // No refusal measured anything or wrote anything.
    assert!(session.last_measurement().is_none());
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn unsupported_and_degenerate_kinds_are_refused_by_name() {
    let (mut app, mut session) = app_with_objects();
    let before_revision = revision(&app);

    for (id, code) in [
        (OPEN_POLYLINE, "area.object.polyline_open"),
        (SPLINE, "area.object.unsupported_kind"),
        (LINE, "area.object.unsupported_kind"),
        (ELLIPTICAL_ARC, "area.object.ellipse_arc"),
        (NON_PLANAR_POLYLINE, "area.object.polyline_non_planar"),
        (COLLINEAR_POLYLINE, "area.object.polyline_plane"),
        (CROSSED_POLYLINE, "area.object.self_intersecting"),
        (TINY_CIRCLE, "area.object.zero_area"),
        (HUGE_CIRCLE, "area.object.degenerate"),
    ] {
        select(&mut app, &mut session, &[id]).expect("select");
        let error = area_object(&mut app, &mut session)
            .err()
            .unwrap_or_else(|| panic!("entity {id} must be refused"));
        assert!(
            error.to_string().contains(code),
            "entity {id}: expected {code}, got {error}"
        );
        // A refusal records nothing: no last measurement, no state change.
        assert!(session.last_measurement().is_none(), "entity {id}");
    }

    // Every refusal left the drawing and history untouched.
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn an_ellipse_with_a_degenerate_ratio_or_axis_is_refused() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, major_axis, ratio) in [
        // A zero-length major axis.
        (1u128, 0.0, 0.5),
        // A ratio that is not positive: the minor semi-axis is undefined.
        (2, 3.0, 0.0),
        (3, 3.0, -0.5),
    ] {
        b.insert_entity(entity(
            id,
            SemanticGeometry::Ellipse {
                center: point(0.0, 0.0),
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                major_axis: Point3 {
                    x: major_axis,
                    y: 0.0,
                    z: 0.0,
                },
                ratio,
                start: 0.0,
                sweep: std::f64::consts::TAU,
            },
        ))
        .unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([12u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);

    for id in [1u128, 2, 3] {
        select(&mut app, &mut session, &[id]).expect("select");
        let error = area_object(&mut app, &mut session).expect_err("a degenerate ellipse");
        assert!(
            error.to_string().contains("area.object.degenerate"),
            "entity {id}: {error}"
        );
    }
}
#[test]
pub(crate) fn an_ellipse_ratio_above_one_is_measured_verbatim_and_not_swapped() {
    // A source may name the longer axis "minor" (ratio > 1). The value is still
    // exactly pi * a * (a * ratio); nothing is swapped and nothing is refused.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(
        1,
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0,
            },
            ratio: 1.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([13u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);

    let value = measure_one(&mut app, &mut session, 1).expect("the ratio is used verbatim");
    let expected = std::f64::consts::PI * 3.0 * 4.5;
    assert!((value - expected).abs() < 1e-9, "{value} != {expected}");
}
#[test]
pub(crate) fn area_object_is_work_only_like_the_other_measurements() {
    assert!(CommandId::AreaObject.requires_work_mode());
    let (mut app, mut session) = app_with_objects();
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    select(&mut app, &mut session, &[CIRCLE_R2]).expect("select");
    let error = area_object(&mut app, &mut session).expect_err("Viewer refuses AREA OBJECT");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert!(session.last_measurement().is_none());
}
pub(crate) const VENDOR_ENTITY: u128 = 20;
/// Replace the fixture drawing with one opaque entity that has vendor-derived
/// geometry, and install a settled snapshot for its source handle.
pub(crate) fn vendor_app(
    primitives: Vec<crate::vendor::VendorPrimitive>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let mut opaque = entity(
        VENDOR_ENTITY,
        SemanticGeometry::Opaque {
            type_key: "TCH_COLUMN".into(),
            version: 0,
            payload: Vec::new(),
        },
    );
    opaque.object.source_handle = Some("2C".into());
    b.insert_entity(opaque).unwrap();
    let drawing = b.finish().unwrap();

    let (mut app, session) = app_with_objects();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = std::sync::Arc::new(drawing);
    app.set_vendor_representations(Some(std::sync::Arc::new(
        crate::vendor::VendorRepresentationStore::new(
            7,
            vec![crate::vendor::VendorEntityPrimitives {
                handle: 0x2C,
                primitives,
            }],
        ),
    )));
    (app, session)
}
pub(crate) fn square() -> Vec<crate::vendor::VendorPrimitive> {
    vec![crate::vendor::VendorPrimitive::Lines(vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 4.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 4.0,
            y: 3.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 3.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    ])]
}
#[test]
pub(crate) fn a_vendor_derived_closed_outline_reports_its_exact_area() {
    let (mut app, mut session) = vendor_app(square());
    let value = measure_one(&mut app, &mut session, VENDOR_ENTITY).expect("area");
    assert!((value - 12.0).abs() < 1e-9, "4×3 derived ring, got {value}");
    let record = session
        .last_measurement()
        .expect("the derived area is recorded");
    assert_eq!(record.source, GeometrySource::ProxyCache);
    assert!(matches!(record.precision, Precision::Approximate { .. }));
    assert_eq!(record.inputs.len(), 4, "one start vertex per edge");
}
#[test]
pub(crate) fn a_vendor_derived_open_outline_is_refused_by_name() {
    let (mut app, mut session) = vendor_app(vec![crate::vendor::VendorPrimitive::Lines(vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    ])]);
    let error = measure_one(&mut app, &mut session, VENDOR_ENTITY).expect_err("open outline");
    assert!(
        format!("{error:?}").contains("area.object.vendor_outline"),
        "{error:?}"
    );
}

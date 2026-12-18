#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_non_z_table_reports_world_xy_text() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    table.set_cell_text(0, 0, "x");
    table.normal = acadrust::types::Vector3::new(0.0, 0.6, 0.8);

    let (geometry, completeness) = builder.table_semantics(&table);
    let SemanticGeometry::Table(table_geometry) = &geometry else {
        panic!("expected a first-class Table, got {geometry:?}");
    };
    let text = table_geometry
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { rotation, .. } => Some(*rotation),
            _ => None,
        })
        .expect("cell text");
    assert!(text.abs() < 1e-12, "tilted-plane text is drawn in world XY");
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("not +Z") && reason.contains("world XY")),
        "{reasons:?}"
    );
}

// ---- PART 2: non-proxy Extended entities ----
pub(crate) fn extended(data: ExtendedEntityData) -> ExtendedEntity {
    ExtendedEntity {
        common: EntityCommon::default(),
        data,
    }
}
#[test]
pub(crate) fn extended_remote_text_maps_to_text_complete_when_flags_zero() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::RemoteText(RemoteTextData {
        position: acadrust::types::Vector3::new(1.0, 2.0, 3.0),
        normal: acadrust::types::Vector3::UNIT_Z,
        rotation: 0.5,
        height: 2.5,
        style_handle: acadrust::Handle::NULL,
        style_name: String::new(),
        flags: 0,
        text: "hello".into(),
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    assert_eq!(completeness, Completeness::Complete);
    let SemanticGeometry::Text {
        text,
        position,
        height,
        rotation,
        ..
    } = geometry
    else {
        panic!("expected text geometry");
    };
    assert_eq!(text, "hello");
    assert!((position.x - 1.0).abs() < 1e-9);
    assert!((position.y - 2.0).abs() < 1e-9);
    assert!((height - 2.5).abs() < 1e-9);
    assert!((rotation - 0.5).abs() < 1e-9);
}
#[test]
pub(crate) fn extended_remote_text_reports_unhandled_flags() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::RemoteText(RemoteTextData {
        position: acadrust::types::Vector3::ZERO,
        normal: acadrust::types::Vector3::UNIT_Z,
        rotation: 0.0,
        height: 2.5,
        style_handle: acadrust::Handle::NULL,
        style_name: String::new(),
        flags: 0x6,
        text: "hello".into(),
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    assert!(matches!(geometry, SemanticGeometry::Text { .. }));
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons.iter().any(|r| r.contains("backward")),
        "{reasons:?}"
    );
    assert!(
        reasons.iter().any(|r| r.contains("upside-down")),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn extended_remote_text_off_plane_normal_is_partial() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::RemoteText(RemoteTextData {
        position: acadrust::types::Vector3::ZERO,
        normal: acadrust::types::Vector3::new(1.0, 0.0, 0.0),
        rotation: 0.0,
        height: 2.5,
        style_handle: acadrust::Handle::NULL,
        style_name: String::new(),
        flags: 0,
        text: "hello".into(),
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    assert!(matches!(geometry, SemanticGeometry::Text { .. }));
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r == "remote text OCS normal is not applied; text is placed in world XY"),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn extended_arc_aligned_text_is_partial_with_exact_reason() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::ArcAlignedText(ArcAlignedTextData {
        text: "arc".into(),
        font_name: String::new(),
        big_font_name: String::new(),
        style_name: String::new(),
        center: acadrust::types::Vector3::new(5.0, 6.0, 0.0),
        radius: 10.0,
        x_scale: 1.0,
        text_size: 2.0,
        character_spacing: 0.0,
        offset_from_arc: 0.0,
        right_offset: 0.0,
        left_offset: 0.0,
        start_angle: 0.0,
        end_angle: 1.0,
        reverse: false,
        text_direction: 0,
        alignment: 0,
        text_position: 0,
        bold: false,
        italic: false,
        underlined: false,
        character_set: 0,
        pitch_and_family: 0,
        is_shx: false,
        text_color: 0,
        normal: acadrust::types::Vector3::UNIT_Z,
        wizard_flag: false,
        arc_handle: acadrust::Handle::NULL,
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    let SemanticGeometry::Text { text, position, .. } = geometry else {
        panic!("expected text geometry");
    };
    assert_eq!(text, "arc");
    assert!((position.x - 5.0).abs() < 1e-9);
    assert_eq!(
        completeness,
        Completeness::Partial(vec![
            "arc-aligned placement approximated as linear text".into()
        ])
    );
}
#[test]
pub(crate) fn extended_geo_position_marker_draws_radius_circle_partial() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::GeoPositionMarker(
        GeoPositionMarkerData {
            class_version: 0,
            position: acadrust::types::Vector3::new(7.0, 8.0, 0.0),
            radius: 5.0,
            notes: String::new(),
            landing_gap: 0.0,
            mtext_visible: false,
            text_alignment: 0,
            enable_frame_text: false,
            embedded_mtext: None,
        },
    ));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    let SemanticGeometry::Compound(children) = &geometry else {
        panic!("expected a compound, got {geometry:?}");
    };
    let circle = children.iter().find_map(|child| match child {
        SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
        _ => None,
    });
    let (center, radius) = circle.expect("a radius circle");
    assert!((center.x - 7.0).abs() < 1e-9 && (center.y - 8.0).abs() < 1e-9);
    assert!((radius - 5.0).abs() < 1e-9);
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("text_alignment") && r.contains("landing_gap")),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn extended_section_object_draws_polylines_partial() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::SectionObject(SectionObjectData {
        state: 0,
        flags: 0,
        name: "S".into(),
        vertical_direction: acadrust::types::Vector3::UNIT_Z,
        top_height: 0.0,
        bottom_height: 0.0,
        indicator_alpha: 0,
        indicator_color: acadrust::types::Color::ByBlock,
        vertices: vec![
            acadrust::types::Vector3::new(0.0, 0.0, 0.0),
            acadrust::types::Vector3::new(1.0, 0.0, 0.0),
            acadrust::types::Vector3::new(1.0, 1.0, 0.0),
        ],
        back_line_vertices: vec![
            acadrust::types::Vector3::new(0.0, 0.0, 1.0),
            acadrust::types::Vector3::new(1.0, 0.0, 1.0),
            acadrust::types::Vector3::new(1.0, 1.0, 1.0),
        ],
        settings_handle: acadrust::Handle::NULL,
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    let SemanticGeometry::Compound(children) = &geometry else {
        panic!("expected a compound, got {geometry:?}");
    };
    assert_eq!(children.len(), 2, "{children:?}");
    assert!(children
        .iter()
        .all(|child| matches!(child, SemanticGeometry::Polyline { .. })));
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("section object outline drawn")),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn extended_point_cloud_extents_box_is_partial() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::PointCloud(PointCloudData {
        class_version: 0,
        origin: acadrust::types::Vector3::ZERO,
        saved_filename: String::new(),
        source_files: Vec::new(),
        extents_min: acadrust::types::Vector3::new(-1.0, -2.0, -3.0),
        extents_max: acadrust::types::Vector3::new(1.0, 2.0, 3.0),
        point_count: 0,
        ucs_name: String::new(),
        ucs_origin: acadrust::types::Vector3::ZERO,
        ucs_x_direction: acadrust::types::Vector3::UNIT_X,
        ucs_y_direction: acadrust::types::Vector3::UNIT_Y,
        ucs_z_direction: acadrust::types::Vector3::UNIT_Z,
        definition_handle: acadrust::Handle::NULL,
        reactor_handle: acadrust::Handle::NULL,
        show_intensity: false,
        intensity_scheme: 0,
        minimum_intensity: 0.0,
        maximum_intensity: 0.0,
        low_intensity_threshold: 0.0,
        high_intensity_threshold: 0.0,
        show_clipping: false,
        clippings: Vec::new(),
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    let segments = lines(&geometry);
    assert_eq!(segments.len(), 12, "a box has twelve edges: {segments:?}");
    let reasons = partial_reasons(&completeness);
    assert_eq!(
        reasons,
        vec![
            "point data is not available from the built-in DWG reader; extents box shown"
                .to_string()
        ]
    );
}
#[test]
pub(crate) fn extended_point_cloud_degenerate_extents_reports_no_box() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = extended(ExtendedEntityData::PointCloud(PointCloudData {
        class_version: 0,
        origin: acadrust::types::Vector3::ZERO,
        saved_filename: String::new(),
        source_files: Vec::new(),
        // A zero-extent box has no drawable edges.
        extents_min: acadrust::types::Vector3::new(1.0, 1.0, 1.0),
        extents_max: acadrust::types::Vector3::new(1.0, 1.0, 1.0),
        point_count: 0,
        ucs_name: String::new(),
        ucs_origin: acadrust::types::Vector3::ZERO,
        ucs_x_direction: acadrust::types::Vector3::UNIT_X,
        ucs_y_direction: acadrust::types::Vector3::UNIT_Y,
        ucs_z_direction: acadrust::types::Vector3::UNIT_Z,
        definition_handle: acadrust::Handle::NULL,
        reactor_handle: acadrust::Handle::NULL,
        show_intensity: false,
        intensity_scheme: 0,
        minimum_intensity: 0.0,
        maximum_intensity: 0.0,
        low_intensity_threshold: 0.0,
        high_intensity_threshold: 0.0,
        show_clipping: false,
        clippings: Vec::new(),
    }));
    let (geometry, completeness) = builder.extended_semantics(&entity);
    assert!(
        matches!(geometry, SemanticGeometry::Opaque { .. }),
        "a degenerate box draws nothing: {geometry:?}"
    );
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons.iter().any(|r| r.contains("degenerate")),
        "{reasons:?}"
    );
    assert!(
        !reasons.iter().any(|r| r.contains("extents box shown")),
        "a degenerate box must not claim an extents box was shown: {reasons:?}"
    );
}
#[test]
pub(crate) fn convert_routes_non_proxy_extended_to_its_semantics() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let mut builder =
        ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let entity = EntityType::Extended(Box::new(extended(ExtendedEntityData::ArcAlignedText(
        ArcAlignedTextData {
            text: "arc".into(),
            font_name: String::new(),
            big_font_name: String::new(),
            style_name: String::new(),
            center: acadrust::types::Vector3::ZERO,
            radius: 1.0,
            x_scale: 1.0,
            text_size: 1.0,
            character_spacing: 0.0,
            offset_from_arc: 0.0,
            right_offset: 0.0,
            left_offset: 0.0,
            start_angle: 0.0,
            end_angle: 1.0,
            reverse: false,
            text_direction: 0,
            alignment: 0,
            text_position: 0,
            bold: false,
            italic: false,
            underlined: false,
            character_set: 0,
            pitch_and_family: 0,
            is_shx: false,
            text_color: 0,
            normal: acadrust::types::Vector3::UNIT_Z,
            wizard_flag: false,
            arc_handle: acadrust::Handle::NULL,
        },
    ))));
    let common = entity.common().clone();
    let (geometry, completeness) = builder.convert(&entity, &common);
    assert!(matches!(geometry, SemanticGeometry::Text { .. }));
    assert!(
        matches!(&completeness, Completeness::Partial(reasons)
            if reasons.iter().any(|r| r == "arc-aligned placement approximated as linear text")),
        "{completeness:?}"
    );
}

// ---- ACAD Architecture (AEC): acadrust 0.6.8 `ExtendedEntityData::Arch` ----

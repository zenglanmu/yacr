#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn hidden_entities_are_not_pickable_or_rendered_as_visible() {
    let (app, mut session) = filter_app();
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    session.hidden_entities.insert(model_ref(CIRCLE));

    let root = drawing.root_layer_scope();
    let empty = crate::layers::LayerOverrideSet::new();
    assert_eq!(
        crate::picking::ref_visibility(
            &drawing,
            &empty,
            &session.hidden_entities,
            root,
            &model_ref(CIRCLE)
        ),
        Some(false),
        "the shared picking predicate hides a hidden ref"
    );
    assert!(!crate::picking::ref_is_visible(
        &drawing,
        &empty,
        &session.hidden_entities,
        &model_ref(CIRCLE)
    ));
    assert!(
        crate::picking::ref_visibility(
            &drawing,
            &empty,
            &session.hidden_entities,
            root,
            &model_ref(TEXT)
        ) == Some(true)
    );

    // The renderer resolves the same set as `FLAG_HIDDEN` (fragment discard).
    let inputs = crate::render_scene::OverlayInputs {
        hidden: session.hidden_entities.clone(),
        ..crate::render_scene::OverlayInputs::default()
    };
    let flags = crate::render_scene::selection_entity_flags(&drawing, &inputs, DocumentId(1));
    assert!(
        flags
            .flags
            .iter()
            .any(|(reference, bits)| reference.entity == CIRCLE
                && bits & cad_scene::FLAG_HIDDEN != 0),
        "hidden ref published as FLAG_HIDDEN"
    );
}
/// A MULTILEADER must rebuild its display when its text changes; the FIND
/// replacement goes through `with_text`, so the derived text geometry follows.
#[test]
pub(crate) fn find_replacement_rebuilds_the_multileader_display() {
    let (mut app, mut session) = filter_app();
    let before = entity_in(&app, LEADER);
    run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        CommandPayload::TextFind {
            needle: "Leader".into(),
            replacement: Some("Note".into()),
        },
    )
    .unwrap();
    let after = entity_in(&app, LEADER);
    assert_ne!(before.geometry, after.geometry);
    if let SemanticGeometry::MultiLeader(leader) = &after.geometry {
        assert_eq!(leader.text().string, "Hello Note");
        assert!(leader.display().iter().any(
            |item| matches!(item, SemanticGeometry::Text { text, .. } if text.contains("Note"))
        ));
    } else {
        panic!("expected a multileader");
    }
}
/// A 3D body is named from its stored AutoCAD source class, never from the
/// geometry variant: `AcDb3dSolid`/`AcDbSurface`/`AcDbRegion` each answer their
/// own type name, and every body answers the neutral `BODY` alias. Nothing is
/// ever reported as `MESH`.
#[test]
pub(crate) fn body_type_names_come_from_the_stored_source_class() {
    let body_geometry = || {
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "select-filter-test".into(),
            },
            display: BodyDisplay {
                mesh: Mesh {
                    vertices: Vec::new(),
                    triangles: Vec::new(),
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Unknown,
                completeness: Completeness::Unverified,
            },
        }))
    };
    for (type_key, alias) in [
        ("AcDb3dSolid", "SOLID"),
        ("AcDbSurface", "SURFACE"),
        ("AcDbRegion", "REGION"),
        ("AcDbBody", "BODY"),
        ("AcDbVendorBody", "BODY"),
    ] {
        let entity = entity(EntityId(90), type_key, LayerId(0), body_geometry());
        assert!(
            crate::select_filter::type_matches(&entity, alias),
            "{type_key} must answer {alias}"
        );
        assert!(
            crate::select_filter::type_matches(&entity, "BODY"),
            "{type_key} must answer the neutral BODY alias"
        );
        assert!(
            !crate::select_filter::type_matches(&entity, "MESH"),
            "{type_key} is not a MESH"
        );
    }
    // The geometry alias is the neutral discriminant, not a guessed subtype.
    assert_eq!(crate::select_filter::geometry_key(&body_geometry()), "BODY");

    // SketchUp preview groups are display bodies carrying triangles: they keep
    // answering `MESH` (ADR-0049 D1) while the wire-only class answers `BODY`
    // only. Without the alias, body-ified SKP groups would vanish from
    // `TYPE=MESH` with no report.
    let preview = entity(EntityId(91), "SkpPreviewMesh", LayerId(0), body_geometry());
    assert!(crate::select_filter::type_matches(&preview, "MESH"));
    assert!(crate::select_filter::type_matches(&preview, "BODY"));
    let wire = entity(EntityId(92), "SkpPreviewEdges", LayerId(0), body_geometry());
    assert!(crate::select_filter::type_matches(&wire, "BODY"));
    assert!(
        !crate::select_filter::type_matches(&wire, "MESH"),
        "a wire-only preview body is not a mesh"
    );
}

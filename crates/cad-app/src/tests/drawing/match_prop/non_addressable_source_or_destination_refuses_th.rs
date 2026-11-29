#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn non_addressable_source_or_destination_refuses_the_whole_command() {
    let (mut app, mut session) = match_app();
    let instance_member = SelectionRef {
        instance: InstancePath(vec![EntityId(4)]),
        ..ref_of(2)
    };
    let sub_element = SelectionRef {
        sub_element: Some(cad_domain::SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(0),
        }),
        ..ref_of(2)
    };
    // (a) a non-addressable **source** (first selected), (b) a non-addressable
    // **destination**. Both are refused before anything is resolved or staged.
    let cases = [
        vec![instance_member.clone(), ref_of(2)],
        vec![ref_of(1), sub_element],
    ];
    for selection in cases {
        session.selection.replace(selection);
        let before = revision(&app);
        let error = run_match(&mut app, &mut session).unwrap_err();
        assert!(
            format!("{error:?}").contains("property.not_addressable"),
            "got {error:?}"
        );
        assert_eq!(revision(&app), before);
        assert_eq!(stored_layer(&app, 1), LayerId(1), "no partial write");
        assert_eq!(stored_layer(&app, 2), LayerId(0), "no partial write");
        assert_eq!(stored_attributes(&app, 2), destination_attributes());
        assert!(!app.can_undo(&DocumentId(1)));
    }
}
#[test]
pub(crate) fn a_source_value_no_destination_can_accept_is_refused_by_name() {
    // A stored out-of-range opacity is legal display state (the scene sanitises
    // it) but has no writable form: the row projects `opacity:1.5`, so the
    // destination could not accept it. The refusal names the source entity **and**
    // the property and keeps the parser's own `property.*` code.
    let (mut app, mut session) = match_app_with_source(EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(1.5),
        ..source_attributes()
    });
    assert_eq!(
        property_value::property_value(
            &stored_drawing(&app),
            stored_drawing(&app).entity(EntityId(1)).unwrap(),
            "transparency",
        )
        .as_deref(),
        Some("opacity:1.5"),
        "the fixture stores a value the write grammar cannot express"
    );

    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);
    let error = run_match(&mut app, &mut session).unwrap_err();
    let message = format!("{error:?}");
    assert!(message.contains("matchprop.source_value"), "{message}");
    assert!(message.contains("source entity 1"), "{message}");
    assert!(message.contains("transparency"), "{message}");
    assert!(
        message.contains("property.invalid_value"),
        "the shared parser's code survives: {message}"
    );
    assert_eq!(revision(&app), before, "nothing written");
    assert_eq!(stored_attributes(&app, 2), destination_attributes());
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
}
#[test]
pub(crate) fn the_first_selected_entity_is_the_source_regardless_of_id_order() {
    // Selection order, not id order, decides: the ARC (id 3) is selected first
    // and paints the two lines, even though its id is the highest.
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(3), ref_of(1), ref_of(2)]);
    run_match(&mut app, &mut session).unwrap();

    // Entity 3 is the untouched source; both destinations get its (plain) values.
    assert_eq!(stored_layer(&app, 3), LayerId(0));
    assert_eq!(
        stored_attributes(&app, 3),
        EntityRenderAttributes::default()
    );
    assert_eq!(
        stored_layer(&app, 1),
        LayerId(0),
        "the source painted layer 0"
    );
    assert_eq!(
        stored_attributes(&app, 1),
        EntityRenderAttributes::default()
    );
    assert_eq!(stored_layer(&app, 2), LayerId(0));
    assert_eq!(
        stored_attributes(&app, 2),
        EntityRenderAttributes::default(),
        "a symbolic source linetype replaces the destination's named value outright \
         (only a *named* target preserves the destination's scale)"
    );

    // The mirrored order on a fresh drawing makes the property-rich line the
    // source instead — same two entities, opposite outcome.
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(3), ref_of(2)]);
    run_match(&mut app, &mut session).unwrap();
    assert_eq!(stored_layer(&app, 3), LayerId(1));
    assert_eq!(stored_attributes(&app, 3), painted_attributes(1.0));
    assert_eq!(stored_layer(&app, 2), LayerId(1));
    assert_eq!(stored_attributes(&app, 2), painted_attributes(1.0));
}
#[test]
pub(crate) fn a_payload_is_refused_explicitly() {
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::MatchProp,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("matchprop.invalid_payload"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn viewer_mode_is_refused_before_any_write() {
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);

    assert!(run_match(&mut app, &mut session).is_err());

    assert_eq!(revision(&app), before);
    assert_eq!(stored_layer(&app, 2), LayerId(0));
    assert!(!app.can_undo(&DocumentId(1)));
}
pub(crate) fn run_match_with(
    app: &mut Application,
    session: &mut SessionState,
    settings: MatchPropSettings,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::MatchProp,
        CommandPayload::SelectionTool(Box::new(SelectionToolPayload::MatchProp(settings))),
    )
}
#[test]
pub(crate) fn settings_subset_writes_only_the_toggled_properties() {
    // Colour only: layer, linetype, lineweight, transparency and the linetype
    // scale stay exactly as the destination had them.
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);
    let outcome = run_match_with(
        &mut app,
        &mut session,
        MatchPropSettings {
            layer: false,
            color: true,
            linetype: false,
            lineweight: false,
            transparency: false,
            linetype_scale: false,
            ..MatchPropSettings::default()
        },
    )
    .unwrap();

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored_layer(&app, 2), LayerId(0), "layer was not toggled");
    assert_eq!(
        stored_attributes(&app, 2),
        EntityRenderAttributes {
            clip: None,
            color: EntityColor::Explicit([255, 0, 0]),
            ..destination_attributes()
        }
    );
    assert_eq!(outcome.changes.expect("one ChangeSet").changes.len(), 1);
    undo(&mut app, &mut session);
    assert_eq!(stored_attributes(&app, 2), destination_attributes());

    // Layer only: the display attributes are untouched.
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    run_match_with(
        &mut app,
        &mut session,
        MatchPropSettings {
            layer: true,
            color: false,
            linetype: false,
            lineweight: false,
            transparency: false,
            linetype_scale: false,
            ..MatchPropSettings::default()
        },
    )
    .unwrap();
    assert_eq!(stored_layer(&app, 2), LayerId(1));
    assert_eq!(stored_attributes(&app, 2), destination_attributes());
}
#[test]
pub(crate) fn linetype_scale_is_a_separate_toggle() {
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    run_match_with(
        &mut app,
        &mut session,
        MatchPropSettings {
            layer: false,
            color: false,
            linetype: false,
            lineweight: false,
            transparency: false,
            linetype_scale: true,
            ..MatchPropSettings::default()
        },
    )
    .unwrap();

    assert_eq!(stored_layer(&app, 2), LayerId(0));
    assert_eq!(
        stored_attributes(&app, 2),
        EntityRenderAttributes {
            clip: None,
            linetype: EntityLineType::Explicit {
                name: "CONTINUOUS".into(),
                pattern: LinetypePattern::continuous(),
                scale: 1.0,
            },
            linetype_scale: 1.0,
            ..EntityRenderAttributes::default()
        },
        "only the entity linetype scale changed (both authoritative copies)"
    );
}
#[test]
pub(crate) fn an_unwritable_untoggled_source_value_does_not_refuse() {
    let (mut app, mut session) = match_app_with_source(EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(1.5),
        ..source_attributes()
    });
    session.selection.replace([ref_of(1), ref_of(2)]);
    run_match_with(
        &mut app,
        &mut session,
        MatchPropSettings {
            layer: false,
            color: true,
            linetype: false,
            lineweight: false,
            transparency: false,
            linetype_scale: false,
            ..MatchPropSettings::default()
        },
    )
    .expect("the disabled transparency is never resolved");

    assert_eq!(
        stored_attributes(&app, 2).color,
        EntityColor::Explicit([255, 0, 0])
    );
}
#[test]
pub(crate) fn a_locked_destination_or_locked_target_layer_is_refused_by_name() {
    // (a) the destination itself is on a locked layer;
    // (b) the layer setting would move it onto the locked source layer.
    for locked in [LayerId(0), LayerId(1)] {
        let (mut app, mut session) =
            match_app_with_source_and_locked(source_attributes(), Some(locked));
        session.selection.replace([ref_of(1), ref_of(2)]);
        let before = revision(&app);
        let error = run_match(&mut app, &mut session).unwrap_err();
        assert!(
            format!("{error:?}").contains("layer.locked"),
            "the database's stable lock reason, got {error:?}"
        );
        assert_eq!(revision(&app), before);
        assert_eq!(stored_layer(&app, 2), LayerId(0), "nothing written");
        assert_eq!(stored_attributes(&app, 2), destination_attributes());
        assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    }
}

// ---------------------------------------------------------------------------
// Special groups: Text / Dimension / Hatch.
// ---------------------------------------------------------------------------
pub(crate) fn text_geometry(
    text: &str,
    style: StyleId,
    height: f64,
    font: Option<&str>,
) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: text.to_string(),
        position: point(0.0, 0.0),
        style,
        height,
        rotation: 0.0,
        font: font.map(str::to_string),
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    }
}
pub(crate) fn dimension_geometry(
    style_name: &str,
    text_height: f64,
    override_text: Option<&str>,
    line_y: f64,
) -> SemanticGeometry {
    let mut style = cad_db::DimStyle::standard_metric(DimStyleId(0)).resolved(
        "Standard".to_string(),
        StyleId(0),
        None,
    );
    style.text_height = text_height;
    SemanticGeometry::Dimension(Box::new(
        DimensionGeometry::synthesized(
            DimensionDefinition {
                kind: DimensionKind::Linear { rotation: 0.0 },
                points: DimensionPoints::Linear {
                    first: point(0.0, 0.0),
                    second: point(10.0, 0.0),
                    dimension_line: point(5.0, line_y),
                },
                text_middle: point(0.0, 0.0),
                text_rotation: 0.0,
                normal: p3(0.0, 0.0, 1.0),
            },
            style_name.to_string(),
            style,
            override_text.map(str::to_string),
        )
        .expect("fixture dimension"),
    ))
}
pub(crate) fn hatch_geometry(
    style: HatchStyle,
    fill: HatchFill,
    elevation: f64,
) -> SemanticGeometry {
    SemanticGeometry::Hatch(Box::new(
        HatchGeometry::new(
            vec![HatchLoop::new(
                vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
                vec![0.0; 4],
                HatchLoopFlags(HatchLoopFlags::POLYLINE),
            )],
            HatchPlane::new(p3(0.0, 0.0, 1.0), elevation),
            style,
            fill,
            Vec::new(),
            None,
            HatchPatternType::Predefined,
        )
        .expect("fixture hatch"),
    ))
}
pub(crate) fn pattern_fill() -> HatchFill {
    HatchFill::Pattern(HatchPattern {
        name: "ANSI31".into(),
        angle: 0.5,
        scale: 2.0,
        double: false,
        lines: vec![HatchPatternLine {
            angle: 0.0,
            base_x: 0.0,
            base_y: 0.0,
            offset_x: 0.0,
            offset_y: 1.0,
            dashes: Vec::new(),
        }],
    })
}

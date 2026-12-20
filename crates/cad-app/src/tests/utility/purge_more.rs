#![allow(unused_imports, unused_macros)]
use super::*;

fn dimension_row(id: u128, style_name: &str) -> DbEntity {
    let values = cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(0)).resolved(
        style_name.to_string(),
        StyleId(0),
        None,
    );
    let definition = cad_domain::DimensionDefinition {
        kind: cad_domain::DimensionKind::Linear { rotation: 0.0 },
        points: cad_domain::DimensionPoints::Linear {
            first: point(0.0, 0.0),
            second: point(10.0, 0.0),
            dimension_line: point(0.0, 5.0),
        },
        text_middle: point(0.0, 0.0),
        text_rotation: 0.0,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };
    let geometry = cad_domain::DimensionGeometry::synthesized(
        definition,
        style_name.to_string(),
        values,
        None,
    )
    .expect("the fixture dimension synthesizes");
    let mut row = entity(id, LayerId(0));
    row.object.type_key = "AcDbDimension".into();
    row.geometry = SemanticGeometry::Dimension(Box::new(geometry));
    row
}

fn mleader_row(id: u128, style_name: &str) -> DbEntity {
    let (geometry, _) =
        cad_domain::MultiLeaderGeometry::from_import(cad_domain::MultiLeaderParts {
            style: cad_domain::MLeaderStyleValues {
                path_type: cad_domain::MLeaderPathType::StraightLineSegments,
                enable_landing: true,
                enable_dogleg: true,
                landing_distance: 2.0,
                landing_gap: 0.1,
                arrowhead_size: 0.5,
                text_height: 0.2,
                text_style: StyleId(0),
                text_style_name: "Standard".into(),
                text_font: None,
                scale_factor: 1.0,
                text_angle_type: cad_domain::MLeaderTextAngle::Horizontal,
            },
            style_name: style_name.into(),
            override_mask: 0,
            content: cad_domain::MLeaderContent::None,
            text: cad_domain::MLeaderText {
                string: String::new(),
                location: point(0.0, 0.0),
                rotation: 0.0,
                height: 0.2,
                width: 0.0,
                attachment_point: 2,
                left_attachment: 2,
            },
            roots: vec![cad_domain::MLeaderRoot {
                leader_index: 0,
                landing_point: point(10.0, 5.0),
                dogleg_vector: point(1.0, 0.0),
                dogleg_length: 2.0,
            }],
            lines: vec![cad_domain::MLeaderLine {
                root_index: 0,
                index: 0,
                points: vec![point(0.0, 0.0), point(5.0, 0.0), point(8.0, 0.0)],
                path_type: cad_domain::MLeaderPathType::StraightLineSegments,
                override_flags: 0,
                arrowhead_size: 0.5,
                arrowhead_handle: None,
            }],
            reserved: cad_domain::MLeaderReserved::default(),
            plane: cad_domain::PlaneFrame::default(),
        });
    let mut row = entity(id, LayerId(0));
    row.object.type_key = "AcDbMLeader".into();
    row.geometry = SemanticGeometry::MultiLeader(Box::new(geometry));
    row
}

/// Layers `0`/`WALLS`; text styles `Standard`/`NOTES`/`LABEL`; DIMSTYLE
/// `Standard`/`ISO`/`USED_DIM`; groups `EMPTY_GRP`/`USED_GRP` (the latter holds
/// entity 1); MLEADERSTYLE `Standard`/`LDR_UNUSED`/`USED_LDR`; materials `Red`
/// (painted on entity 1)/`Blue` (unused)/`Glass` (painted on face0).
fn purge_more_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(entity(1, LayerId(3))).unwrap();
    builder
        .insert_style(cad_db::Style {
            id: StyleId(1),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    for (id, name) in [(2u128, "NOTES"), (3, "LABEL")] {
        builder
            .insert_style(cad_db::Style {
                id: StyleId(id),
                name: name.into(),
                resource_keys: Vec::new(),
            })
            .unwrap();
    }

    builder
        .insert_dim_style(cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(1)))
        .unwrap();
    let mut iso = cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(2));
    iso.name = "ISO".into();
    builder.insert_dim_style(iso).unwrap();
    let mut used_dim = cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(3));
    used_dim.name = "USED_DIM".into();
    builder.insert_dim_style(used_dim).unwrap();
    builder
        .insert_entity(dimension_row(10, "USED_DIM"))
        .unwrap();

    builder
        .insert_mleader_style(cad_db::MLeaderStyle::standard_metric(
            cad_domain::MLeaderStyleId(1),
        ))
        .unwrap();
    let mut ldr_unused = cad_db::MLeaderStyle::standard_metric(cad_domain::MLeaderStyleId(2));
    ldr_unused.name = "LDR_UNUSED".into();
    builder.insert_mleader_style(ldr_unused).unwrap();
    let mut used_ldr = cad_db::MLeaderStyle::standard_metric(cad_domain::MLeaderStyleId(3));
    used_ldr.name = "USED_LDR".into();
    builder.insert_mleader_style(used_ldr).unwrap();
    builder.insert_entity(mleader_row(11, "USED_LDR")).unwrap();

    let mut assignments = std::collections::BTreeMap::new();
    assignments.insert(EntityId(1), cad_domain::material::MaterialSeq(1));
    let mut face_assignments = std::collections::BTreeMap::new();
    face_assignments.insert(
        (EntityId(1), "face0".to_string()),
        cad_domain::material::MaterialSeq(3),
    );
    builder
        .set_materials(cad_domain::material::MaterialDocument::from_parts(
            vec![
                cad_domain::material::Material::new(
                    cad_domain::material::MaterialSeq(1),
                    "Red",
                    [255, 0, 0],
                ),
                cad_domain::material::Material::new(
                    cad_domain::material::MaterialSeq(2),
                    "Blue",
                    [0, 0, 255],
                ),
                cad_domain::material::Material::new(
                    cad_domain::material::MaterialSeq(3),
                    "Glass",
                    [200, 220, 230],
                ),
            ],
            assignments,
            face_assignments,
        ))
        .unwrap();

    builder
        .set_groups(vec![
            cad_db::GroupRow::new(cad_db::GroupSeq(1), "EMPTY_GRP", Vec::new()),
            cad_db::GroupRow::new(cad_db::GroupSeq(2), "USED_GRP", vec![EntityId(1)]),
        ])
        .unwrap();

    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    (app, session)
}

#[test]
pub(crate) fn named_purge_removes_unused_dim_and_mleader_styles_with_one_undo_step() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::DimStyle,
            vec![
                "ISO".into(),
                "ISO".into(),
                "Standard".into(),
                "USED_DIM".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE DIMSTYLE <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.dimstyle_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.dimstyle_refused"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.dimstyle_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        3,
        "Standard, USED_DIM and MISSING: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("dimstyle.standard_undeletable")));
    assert!(refused
        .iter()
        .any(|message| message.contains("dimstyle.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("dimstyle.unknown")));

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(2)).is_none(),
        "ISO is removed once"
    );
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(1)).is_some(),
        "Standard stays"
    );
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(3)).is_some(),
        "USED_DIM stays"
    );
    assert!(
        drawing
            .mleader_style(cad_domain::MLeaderStyleId(2))
            .is_some(),
        "PURGE DIMSTYLE must not touch multileader styles"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(2)).is_some(),
        "undo restores ISO"
    );

    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::MLeaderStyle,
            vec![
                "LDR_UNUSED".into(),
                "Standard".into(),
                "USED_LDR".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE MLEADERSTYLE <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.mleaderstyle_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.mleaderstyle_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        3,
        "Standard, USED_LDR and MISSING: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("mleaderstyle.standard_undeletable")));
    assert!(refused
        .iter()
        .any(|message| message.contains("mleaderstyle.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("mleaderstyle.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(1))
        .is_some());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(3))
        .is_some());
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_some());
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_some());
}

#[test]
pub(crate) fn purge_refuses_the_current_dimension_and_multileader_styles() {
    let (mut app, mut session) = purge_more_fixture();
    session.current_dim_style = "ISO".into();
    session.current_mleader_style = "LDR_UNUSED".into();
    let depth_before = undo_depth(&app);
    for (target, name, reason) in [
        (PurgeTarget::DimStyle, "ISO", "dimstyle.current_undeletable"),
        (
            PurgeTarget::MLeaderStyle,
            "LDR_UNUSED",
            "mleaderstyle.current_undeletable",
        ),
    ] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::Purge,
            CommandPayload::PurgeNamed(target, vec![name.into()]),
        )
        .expect("a protected current style is a per-object refusal");
        let refused = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code.ends_with("_refused"))
            .unwrap_or_else(|| panic!("{name} should be refused: {:?}", codes(&outcome)));
        assert!(
            refused.message.contains(reason),
            "{name}: {}",
            refused.message
        );
    }
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_some());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_some());
    assert_eq!(undo_depth(&app), depth_before, "a refusal writes nothing");
}

#[test]
pub(crate) fn dimstyle_purge_guards_are_standard_then_current_then_in_use() {
    let (mut app, mut session) = purge_more_fixture();
    // Whole-category PURGE DIMSTYLE with a current, unused row: `Standard`
    // keeps its name protection, the current row is refused before its usage
    // state, and the referenced row keeps the in-use refusal. Nothing is
    // removed, so revision and undo depth stay put.
    session.current_dim_style = "ISO".into();
    let revision_before = revision(&app);
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::Purge(PurgeTarget::DimStyle),
    )
    .expect("whole-category PURGE DIMSTYLE is implemented");
    let codes_seen = codes(&outcome);
    assert!(
        !codes_seen.contains(&"purge.dimstyle_removed"),
        "no row qualifies while ISO is current: {codes_seen:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.dimstyle_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(
        refused.iter().any(|message| {
            message.contains("'Standard'") && message.contains("dimstyle.standard_undeletable")
        }),
        "{refused:?}"
    );
    assert!(
        refused.iter().any(|message| {
            message.contains("'ISO'") && message.contains("dimstyle.current_undeletable")
        }),
        "{refused:?}"
    );
    assert!(
        refused
            .iter()
            .any(|message| message.contains("'USED_DIM'") && message.contains("dimstyle.in_use")),
        "{refused:?}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), depth_before, "a refusal writes nothing");

    // A style that is both current and referenced names current first, on the
    // named path too.
    session.current_dim_style = "USED_DIM".into();
    let revision_before = revision(&app);
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::DimStyle, vec!["USED_DIM".into()]),
    )
    .expect("a protected current style is a per-object refusal");
    let refused = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code.ends_with("_refused"))
        .unwrap_or_else(|| panic!("USED_DIM should be refused: {:?}", codes(&outcome)));
    assert!(
        refused.message.contains("dimstyle.current_undeletable")
            && !refused.message.contains("dimstyle.in_use"),
        "current wins over in-use: {}",
        refused.message
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), depth_before);

    // The whole-category path keeps current-before-in-use as well: ISO (unused,
    // not current) is the only row removed; USED_DIM is refused as current.
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::Purge(PurgeTarget::DimStyle),
    )
    .expect("whole-category PURGE DIMSTYLE is implemented");
    assert!(
        codes(&outcome).contains(&"purge.dimstyle_removed"),
        "{:?}",
        codes(&outcome)
    );
    let refused = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| {
            diagnostic.code == "purge.dimstyle_refused" && diagnostic.message.contains("'USED_DIM'")
        })
        .unwrap_or_else(|| panic!("USED_DIM should be refused: {:?}", codes(&outcome)));
    assert!(
        refused.message.contains("dimstyle.current_undeletable"),
        "{}",
        refused.message
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing.dim_style(cad_domain::DimStyleId(3)).is_some());
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_some());
}

#[test]
pub(crate) fn named_purge_removes_only_the_named_unused_material_with_undo() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Material,
            vec![
                "Blue".into(),
                "Blue".into(),
                "Red".into(),
                "Glass".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE MATERIAL <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.material_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.material_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(refused.len(), 3, "Red, Glass and MISSING: {refused:?}");
    assert!(refused
        .iter()
        .any(|message| message.contains("material.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("material.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let names: Vec<&str> = drawing
        .materials()
        .materials()
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["Red", "Glass"],
        "Blue is removed once; painted rows stay"
    );
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(2)).is_some(),
        "PURGE MATERIAL must not touch styles"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let names: Vec<&str> = drawing
        .materials()
        .materials()
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(names, vec!["Red", "Blue", "Glass"], "undo restores Blue");
}

#[test]
pub(crate) fn bare_purge_cleans_all_new_categories_and_material_has_its_own_undo_step() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::None,
    )
    .expect("bare PURGE purges every real category");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.dimstyle_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.mleaderstyle_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.material_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.group_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.summary"),
        "{outcome_codes:?}"
    );
    assert_eq!(
        undo_depth(&app),
        depth_before + 3,
        "one batch for the record tables, one material step and one group step"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert_eq!(
        drawing.materials().len(),
        2,
        "Blue is removed; Red and Glass stay"
    );
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_none(),
        "the empty group is removed"
    );
    assert!(
        drawing.group_by_name("USED_GRP").is_some(),
        "the member-holding group stays"
    );

    // The group step was recorded last, so the first undo restores EMPTY_GRP;
    // the material step comes back second and the record-table rows third.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert_eq!(
        drawing.materials().len(),
        2,
        "the material step is still applied"
    );
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_some(),
        "first undo restores the empty group"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert_eq!(drawing.materials().len(), 3, "second undo restores Blue");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_some());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_some());
    assert_eq!(
        drawing.materials().len(),
        3,
        "third undo restores the table rows"
    );
}

#[test]
pub(crate) fn named_purge_removes_only_the_named_empty_group_with_undo() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Group,
            vec![
                "EMPTY_GRP".into(),
                "EMPTY_GRP".into(),
                "USED_GRP".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE GROUP <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.group_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.group_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(refused.len(), 2, "USED_GRP and MISSING: {refused:?}");
    assert!(refused
        .iter()
        .any(|message| message.contains("group.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("group.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_none(),
        "the empty group is removed once"
    );
    let used = drawing
        .group_by_name("USED_GRP")
        .expect("the member-holding group stays");
    assert_eq!(used.members, vec![EntityId(1)]);
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(2)).is_some(),
        "PURGE GROUP must not touch styles"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_some(),
        "undo restores the empty group"
    );
    assert!(drawing.group_by_name("USED_GRP").is_some());
}

#[test]
pub(crate) fn purge_style_refuses_the_current_text_style_name() {
    let (mut app, mut session) = purge_more_fixture();
    session
        .drafting_extras
        .set_current_text_style("NOTES".into());
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Style, vec!["NOTES".into(), "LABEL".into()]),
    )
    .expect("PURGE STYLE <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.style_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.style_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        1,
        "only the current style is refused here: {refused:?}"
    );
    assert!(
        refused[0].contains("style.current_undeletable"),
        "{}",
        refused[0]
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.style(StyleId(2)).is_some(),
        "the current NOTES style stays"
    );
    assert!(
        drawing.style(StyleId(3)).is_none(),
        "the unused LABEL style is removed"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);

    // Whole-category PURGE STYLE refuses both the protected Standard default
    // and the session's current non-default style, and records no second
    // history step once no other candidate can be removed.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::Purge(PurgeTarget::Style),
    )
    .expect("PURGE STYLE is implemented");
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.style_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(
        refused.iter().any(|message| {
            message.contains("'Standard'") && message.contains("style.standard_undeletable")
        }),
        "Standard keeps its default protection: {refused:?}"
    );
    let current = refused
        .iter()
        .find(|message| message.contains("'NOTES'"))
        .unwrap_or_else(|| panic!("NOTES should be refused by name: {refused:?}"));
    assert!(
        current.contains("style.current_undeletable"),
        "the current non-default style is refused for being current: {current}"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_some());

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(3)).is_some(), "undo restores LABEL");
    assert!(drawing.style(StyleId(2)).is_some());
}

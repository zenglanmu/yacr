//! The purge-candidate host read and the named `PURGE` command at the host
//! boundary.
//!
//! The read answers the eight real categories (blocks, dimension styles,
//! groups, layers, linetypes, materials, multileader styles, text styles) with
//! the same eligibility rules `PURGE` itself uses and a stable order; no
//! document answers an empty list with revision 0.

use super::*;
use cad_app::PurgeTarget;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DimStyle, DrawingDatabase, DrawingDatabaseBuilder,
    GroupRow, GroupSeq, Layer, LayerAttributes, LineType, LinetypePattern, MLeaderStyle, Style,
};
use cad_domain::material::{Material, MaterialDocument, MaterialSeq};
use cad_domain::{
    BlockId, DatabaseId, DimStyleId, DimensionDefinition, DimensionGeometry, DimensionKind,
    DimensionPoints, EntityId, LayerId, LinetypeId, MLeaderContent, MLeaderLine, MLeaderPathType,
    MLeaderReserved, MLeaderRoot, MLeaderStyleId, MLeaderStyleValues, MLeaderText,
    MLeaderTextAngle, MultiLeaderGeometry, MultiLeaderParts, ObjectId, PlaneFrame, Point3,
    Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV, TextLineSpacing,
    TransactionId, Transform3,
};

fn entity(id: u128, layer: LayerId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0),
            end: p(4.0, 0.0),
        },
        draw_order: id as i64,
    }
}

/// A stored linear dimension whose resolved snapshot names `style_name`.
fn dimension_entity(id: u128, style_name: &str) -> DbEntity {
    let values =
        DimStyle::standard_metric(DimStyleId(0)).resolved(style_name.to_string(), StyleId(0), None);
    let definition = DimensionDefinition {
        kind: DimensionKind::Linear { rotation: 0.0 },
        points: DimensionPoints::Linear {
            first: p(0.0, 0.0),
            second: p(10.0, 0.0),
            dimension_line: p(0.0, 5.0),
        },
        text_middle: p(0.0, 0.0),
        text_rotation: 0.0,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };
    let geometry = DimensionGeometry::synthesized(definition, style_name.to_string(), values, None)
        .expect("the fixture dimension synthesizes");
    let mut row = entity(id, LayerId(0));
    row.object.type_key = "AcDbDimension".into();
    row.geometry = SemanticGeometry::Dimension(Box::new(geometry));
    row
}

/// A stored multileader whose resolved snapshot names `style_name`.
fn mleader_entity(id: u128, style_name: &str) -> DbEntity {
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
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
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: style_name.into(),
        override_mask: 0,
        content: MLeaderContent::None,
        text: MLeaderText {
            string: String::new(),
            location: p(0.0, 0.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: p(10.0, 5.0),
            dogleg_vector: p(1.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![p(0.0, 0.0), p(5.0, 0.0), p(8.0, 0.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    let mut row = entity(id, LayerId(0));
    row.object.type_key = "AcDbMLeader".into();
    row.geometry = SemanticGeometry::MultiLeader(Box::new(geometry));
    row
}

/// Layers `0`/`WALLS` (in use)/`UNUSED`; blocks `USED_BLOCK`/`UNUSED_BLOCK`;
/// styles `Standard`/`NOTES`/`TITLE`; linetypes `Continuous`/`DASHED`/`PHANTOM`;
/// dimension styles `Standard`/`ISO`/`USED_DIM`; groups `EMPTY_GRP`/`USED_GRP`;
/// multileader styles `Standard`/`LDR_UNUSED`/`USED_LDR`; materials
/// `Red`/`Blue`/`Glass`.
fn purge_fixture() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [
        (LayerId(0), "0"),
        (LayerId(3), "WALLS"),
        (LayerId(5), "UNUSED"),
    ] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(entity(1, LayerId(3))).unwrap();

    for (id, name, member, used) in [
        (7u128, "UNUSED_BLOCK", 5u128, false),
        (8, "USED_BLOCK", 6, true),
    ] {
        builder
            .insert_block(BlockDefinition {
                id: BlockId(id),
                entities: vec![EntityId(member)],
                dynamic_visibility: None,
            })
            .unwrap();
        builder
            .set_block_metadata(BlockId(id), name, p(0.0, 0.0))
            .unwrap();
        let mut row = entity(member, LayerId(0));
        row.space = SpaceId::Block(BlockId(id));
        builder.insert_entity(row).unwrap();
        if used {
            let mut reference = entity(7, LayerId(0));
            reference.geometry = SemanticGeometry::Insert {
                block: BlockId(id),
                transform: Transform3::translation(p(0.0, 0.0)),
                attributes: Vec::new(),
            };
            builder.insert_entity(reference).unwrap();
        }
    }

    for (id, name) in [(1u128, "Standard"), (2, "NOTES"), (3, "TITLE")] {
        builder
            .insert_style(Style {
                id: StyleId(id),
                name: name.into(),
                resource_keys: Vec::new(),
            })
            .unwrap();
    }
    let mut title = entity(9, LayerId(0));
    title.geometry = SemanticGeometry::Text {
        position: p(0.0, 0.0),
        height: 1.0,
        text: "title".into(),
        style: StyleId(3),
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        line_spacing: TextLineSpacing::default(),
        width_factor: 1.0,
        mirrored: false,
    };
    builder.insert_entity(title).unwrap();

    for (id, name) in [(1u128, "Continuous"), (2, "DASHED"), (3, "PHANTOM")] {
        builder
            .insert_linetype(LineType {
                id: LinetypeId(id),
                name: name.into(),
                pattern: LinetypePattern::default(),
                complex: false,
            })
            .unwrap();
    }

    builder
        .insert_dim_style(DimStyle::standard_metric(DimStyleId(1)))
        .unwrap();
    let mut iso = DimStyle::standard_metric(DimStyleId(2));
    iso.name = "ISO".into();
    builder.insert_dim_style(iso).unwrap();
    let mut used_dim = DimStyle::standard_metric(DimStyleId(3));
    used_dim.name = "USED_DIM".into();
    builder.insert_dim_style(used_dim).unwrap();
    builder
        .insert_entity(dimension_entity(10, "USED_DIM"))
        .unwrap();

    builder
        .insert_mleader_style(MLeaderStyle::standard_metric(MLeaderStyleId(1)))
        .unwrap();
    let mut ldr_unused = MLeaderStyle::standard_metric(MLeaderStyleId(2));
    ldr_unused.name = "LDR_UNUSED".into();
    builder.insert_mleader_style(ldr_unused).unwrap();
    let mut used_ldr = MLeaderStyle::standard_metric(MLeaderStyleId(3));
    used_ldr.name = "USED_LDR".into();
    builder.insert_mleader_style(used_ldr).unwrap();
    builder
        .insert_entity(mleader_entity(11, "USED_LDR"))
        .unwrap();

    let mut assignments = std::collections::BTreeMap::new();
    assignments.insert(EntityId(1), MaterialSeq(1));
    let mut face_assignments = std::collections::BTreeMap::new();
    face_assignments.insert((EntityId(1), "face0".to_string()), MaterialSeq(3));
    builder
        .set_materials(MaterialDocument::from_parts(
            vec![
                Material::new(MaterialSeq(1), "Red", [255, 0, 0]),
                Material::new(MaterialSeq(2), "Blue", [0, 0, 255]),
                Material::new(MaterialSeq(3), "Glass", [200, 220, 230]),
            ],
            assignments,
            face_assignments,
        ))
        .unwrap();

    builder
        .set_groups(vec![
            GroupRow::new(GroupSeq(1), "EMPTY_GRP", Vec::new()),
            GroupRow::new(GroupSeq(2), "USED_GRP", vec![EntityId(1)]),
        ])
        .unwrap();

    let mut drawing = builder.finish().unwrap();
    drawing
        .set_layer_attributes(
            LayerId(0),
            LayerAttributes {
                linetype: "PHANTOM".into(),
                ..LayerAttributes::default()
            },
            TransactionId(1),
            "fixture layer attributes",
        )
        .unwrap();
    drawing
}

fn core_with_purge_fixture() -> HostCore {
    let core = core();
    let document = core.controller.borrow().document_id;
    let drawing = purge_fixture();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the demo document is open");
        document.drawing = Arc::new(drawing);
    }
    core
}

#[test]
fn purge_candidates_list_eight_real_categories_in_stable_order_with_reasons() {
    let core = core_with_purge_fixture();
    let list = core.purge_candidates();
    assert!(list.revision > 0);
    let rows: Vec<(&str, &str, bool, Option<&str>)> = list
        .candidates
        .iter()
        .map(|row| {
            (
                row.kind,
                row.name.as_str(),
                row.purgeable,
                row.reason.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            ("block", "UNUSED_BLOCK", true, None),
            ("block", "USED_BLOCK", false, Some("block.in_use")),
            ("dimstyle", "ISO", true, None),
            (
                "dimstyle",
                "Standard",
                false,
                Some("dimstyle.standard_undeletable")
            ),
            ("dimstyle", "USED_DIM", false, Some("dimstyle.in_use")),
            ("group", "EMPTY_GRP", true, None),
            ("group", "USED_GRP", false, Some("group.in_use")),
            ("layer", "0", false, Some("layer.default_undeletable")),
            ("layer", "UNUSED", true, None),
            ("layer", "WALLS", false, Some("layer.in_use")),
            (
                "linetype",
                "Continuous",
                false,
                Some("linetype.continuous_undeletable")
            ),
            ("linetype", "DASHED", true, None),
            ("linetype", "PHANTOM", false, Some("linetype.in_use")),
            ("material", "Blue", true, None),
            ("material", "Glass", false, Some("material.in_use")),
            ("material", "Red", false, Some("material.in_use")),
            ("mleaderstyle", "LDR_UNUSED", true, None),
            (
                "mleaderstyle",
                "Standard",
                false,
                Some("mleaderstyle.standard_undeletable")
            ),
            (
                "mleaderstyle",
                "USED_LDR",
                false,
                Some("mleaderstyle.in_use")
            ),
            ("style", "NOTES", true, None),
            (
                "style",
                "Standard",
                false,
                Some("style.standard_undeletable")
            ),
            ("style", "TITLE", false, Some("style.in_use")),
        ]
    );
}

#[test]
fn purge_candidates_refuse_the_current_dimension_and_multileader_styles() {
    let core = core_with_purge_fixture();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.current_dim_style = "ISO".into();
        controller.session.current_mleader_style = "LDR_UNUSED".into();
    }
    let list = core.purge_candidates();
    let dim = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "ISO")
        .expect("ISO is listed");
    assert!(!dim.purgeable);
    assert_eq!(dim.reason.as_deref(), Some("dimstyle.current_undeletable"));
    let mleader = list
        .candidates
        .iter()
        .find(|row| row.kind == "mleaderstyle" && row.name == "LDR_UNUSED")
        .expect("LDR_UNUSED is listed");
    assert!(!mleader.purgeable);
    assert_eq!(
        mleader.reason.as_deref(),
        Some("mleaderstyle.current_undeletable")
    );
}

#[test]
fn purge_candidates_refuse_the_current_text_style() {
    let core = core_with_purge_fixture();
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .session
            .drafting_extras
            .set_current_text_style("NOTES".into());
    }
    let list = core.purge_candidates();
    let style = list
        .candidates
        .iter()
        .find(|row| row.kind == "style" && row.name == "NOTES")
        .expect("NOTES is listed");
    assert!(!style.purgeable);
    assert_eq!(style.reason.as_deref(), Some("style.current_undeletable"));
}

#[test]
fn named_group_purge_removes_only_empty_groups_and_undo_restores_them() {
    let core = core_with_purge_fixture();
    core.command(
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
    .expect("PURGE GROUP is a per-object result");
    let after = core.purge_candidates();
    assert!(
        after
            .candidates
            .iter()
            .all(|row| !(row.kind == "group" && row.name == "EMPTY_GRP")),
        "the empty group was removed once: {:?}",
        after.candidates
    );
    let used = after
        .candidates
        .iter()
        .find(|row| row.kind == "group" && row.name == "USED_GRP")
        .expect("the member-holding group stays");
    assert!(!used.purgeable);
    assert_eq!(used.reason.as_deref(), Some("group.in_use"));
    let members: Vec<_> = core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document is open")
        .group_by_name("USED_GRP")
        .expect("USED_GRP stays")
        .members
        .clone();
    assert_eq!(
        members,
        vec![EntityId(1)],
        "a refused group keeps its members"
    );

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("undo the group purge");
    let restored = core.purge_candidates();
    assert!(
        restored
            .candidates
            .iter()
            .any(|row| row.kind == "group" && row.name == "EMPTY_GRP" && row.purgeable),
        "undo restores the empty group"
    );
}

#[test]
fn purge_candidates_with_no_document_are_empty_with_revision_zero() {
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    let core = HostCore::new(
        options,
        HostPlatform {
            files: Rc::new(FakeFiles::default()),
            config_store: Rc::new(FakeConfig),
            surface: Rc::new(FakeSurface),
            resources: Rc::new(UnsupportedResources),
            capabilities: capabilities(false),
        },
        RenderSessionHandle::default(),
    )
    .expect("empty host core");
    let list = core.purge_candidates();
    assert_eq!(list.revision, 0);
    assert!(list.candidates.is_empty());
}

#[test]
fn named_purge_through_the_host_updates_candidates_and_undo_restores_the_row() {
    let core = core_with_purge_fixture();
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Style, vec!["NOTES".into()]),
    )
    .expect("PURGE STYLE NOTES");
    let after = core.purge_candidates();
    assert!(
        after
            .candidates
            .iter()
            .all(|row| !(row.kind == "style" && row.name == "NOTES")),
        "the removed style is no longer a candidate: {:?}",
        after.candidates
    );
    assert_eq!(
        after
            .candidates
            .iter()
            .find(|row| row.kind == "style" && row.name == "TITLE")
            .and_then(|row| row.reason.as_deref()),
        Some("style.in_use")
    );

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("undo the named purge");
    let restored = core.purge_candidates();
    assert!(
        restored
            .candidates
            .iter()
            .any(|row| row.kind == "style" && row.name == "NOTES" && row.purgeable),
        "undo restores the purged style"
    );
}

#[test]
fn named_purge_removes_dim_mleader_and_material_rows_and_keeps_refusals() {
    let core = core_with_purge_fixture();
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::DimStyle, vec!["ISO".into()]),
    )
    .expect("PURGE DIMSTYLE ISO");
    assert!(
        core.purge_candidates()
            .candidates
            .iter()
            .all(|row| !(row.kind == "dimstyle" && row.name == "ISO")),
        "the purged dimension style is gone"
    );
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::MLeaderStyle, vec!["LDR_UNUSED".into()]),
    )
    .expect("PURGE MLEADERSTYLE LDR_UNUSED");
    assert!(
        core.purge_candidates()
            .candidates
            .iter()
            .all(|row| !(row.kind == "mleaderstyle" && row.name == "LDR_UNUSED")),
        "the purged multileader style is gone"
    );
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Material, vec!["Blue".into()]),
    )
    .expect("PURGE MATERIAL Blue");
    let after = core.purge_candidates();
    assert!(
        after
            .candidates
            .iter()
            .all(|row| !(row.kind == "material" && row.name == "Blue")),
        "the purged material is gone"
    );
    assert!(
        after
            .candidates
            .iter()
            .any(|row| row.kind == "material" && row.name == "Red" && !row.purgeable),
        "a painted material stays a refused candidate"
    );
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Material, vec!["Red".into()]),
    )
    .expect("a refused material is a diagnostic, not a hard error");
    assert!(core
        .purge_candidates()
        .candidates
        .iter()
        .any(|row| { row.kind == "material" && row.name == "Red" && !row.purgeable }));
}

#[test]
fn purge_candidates_report_current_before_in_use_for_a_referenced_dimstyle() {
    let core = core_with_purge_fixture();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.current_dim_style = "USED_DIM".into();
    }
    let list = core.purge_candidates();
    let row = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "USED_DIM")
        .expect("USED_DIM is a candidate");
    assert!(!row.purgeable);
    assert_eq!(
        row.reason.as_deref(),
        Some("dimstyle.current_undeletable"),
        "the current guard precedes the in-use guard for a referenced style"
    );
    let standard = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "Standard")
        .expect("Standard is a candidate");
    assert_eq!(
        standard.reason.as_deref(),
        Some("dimstyle.standard_undeletable"),
        "Standard keeps its permanent protection when it is not current"
    );
    let iso = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "ISO")
        .expect("ISO is a candidate");
    assert!(iso.purgeable, "the unused non-current row stays purgeable");
    assert_eq!(iso.reason.as_deref(), None);
}

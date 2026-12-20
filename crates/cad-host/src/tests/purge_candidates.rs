//! The purge-candidate host read and the named `PURGE` command at the host
//! boundary.
//!
//! The read answers the four real categories (layers, blocks, text styles,
//! linetypes) with the same eligibility rules `PURGE` itself uses and a stable
//! order; no document answers an empty list with revision 0.

use super::*;
use cad_app::PurgeTarget;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer,
    LayerAttributes, LineType, LinetypePattern, Style,
};
use cad_domain::{
    BlockId, DatabaseId, EntityId, LayerId, LinetypeId, ObjectId, Revision, SemanticGeometry,
    SpaceId, StyleId, TextAlignH, TextAlignV, TextLineSpacing, TransactionId, Transform3,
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

/// Layers `0`/`WALLS` (in use)/`UNUSED`; blocks `USED_BLOCK`/`UNUSED_BLOCK`;
/// styles `Standard`/`NOTES`/`TITLE`; linetypes `Continuous`/`DASHED`/`PHANTOM`.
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
fn purge_candidates_list_four_real_categories_in_stable_order_with_reasons() {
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

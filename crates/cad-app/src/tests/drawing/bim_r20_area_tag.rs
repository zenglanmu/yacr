//! Round-20 BIM area tag / space tag annotations: `AREATAG <x> <y> <name...>`
//! and `SPACETAG <x> <y> <name...>`.
//!
//! Every accepted command creates one static, selectable model-space `TEXT`
//! entity (`AcDbText`) whose content is the trimmed name, anchored left/bottom
//! at `(x, y, 0)` with height `2.5`, on the session active layer and with
//! `draw_order = max model draw_order + 1`. No leader LINE and no bubble/circle
//! are written; the TEXT row is the marker.
//!
//! The contracts cover, for both `AREATAG` and `SPACETAG`:
//! * one TEXT entity carrying an `area_tag` / `space_tag` BIM element named by
//!   `auto_name(drawing, "area_tag", "Area Tag")` /
//!   `auto_name(drawing, "space_tag", "Space Tag")`, with the single
//!   `Identity Data` pset (`Category`, `Name`, `Area`/`Space`, `X`, `Y`), the
//!   exact `areatag.applied` / `spacetag.applied` diagnostic, revision +1, one
//!   undo step whose undo removes the TEXT and its BIM block, and redo
//!   restoring both;
//! * auto names increment per category (`Area Tag 1`, `Area Tag 2`;
//!   `Space Tag 1`, `Space Tag 2`), each call creates a new annotation with the
//!   next draw order (no update in place), and each call is its own undo step;
//! * the 64-character name boundary (including padded input), names containing
//!   spaces, punctuation and numeric names, and trimming of surrounding
//!   whitespace;
//! * every refusal (`areatag.payload`, `areatag.x`, `areatag.y`,
//!   `areatag.name` and the `spacetag.*` counterparts) — non-finite or
//!   out-of-range coordinates, empty/blank name, 65 characters, control
//!   characters, missing/foreign/cross-command payload — leaves revision,
//!   entities, BIM rows and undo history untouched;
//! * coordinates at the inclusive `±1_000_000` magnitude bound;
//! * a snapshot save/reopen round trip through `HostController` (without
//!   asserting the hydrated `draw_order`).
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod area_tag;` in `app_arch.rs`, adds
//! `CommandId::AreaTag` / `CommandId::SpaceTag`,
//! `ArchCommand::AreaTag(AreaTagInput { x, y, name })` /
//! `ArchCommand::SpaceTag(SpaceTagInput { x, y, name })`, the crate-root
//! re-export of `AreaTagInput` / `SpaceTagInput`, the command table/dispatch
//! entries calling `Application::area_tag` / `Application::space_tag`, and the
//! `AREATAG <x> <y> <name...>` / `SPACETAG <x> <y> <name...>` text argument
//! parsers. Missing name tokens (`AREATAG 1 2`) are refused by that parser
//! before a payload exists; at this command layer an empty name is covered
//! below as `areatag.name` / `spacetag.name` and a missing payload as
//! `CommandPayload::None` (`areatag.payload` / `spacetag.payload`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::{AreaTagInput, SpaceTagInput};
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use std::sync::Arc;

/// A pre-existing fixture LINE so the tag `draw_order` has a non-zero base.
const FIXTURE_LINE: u128 = 7001;

/// The two annotation commands, parameterised by their differing markers,
/// categories, auto-name prefixes and stored name property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TagKind {
    Area,
    Space,
}

impl TagKind {
    const ALL: [TagKind; 2] = [TagKind::Area, TagKind::Space];

    fn command_id(self) -> CommandId {
        match self {
            TagKind::Area => CommandId::AreaTag,
            TagKind::Space => CommandId::SpaceTag,
        }
    }

    fn marker(self) -> &'static str {
        match self {
            TagKind::Area => "areatag",
            TagKind::Space => "spacetag",
        }
    }

    fn command_name(self) -> &'static str {
        match self {
            TagKind::Area => "AREATAG",
            TagKind::Space => "SPACETAG",
        }
    }

    fn category(self) -> &'static str {
        match self {
            TagKind::Area => "area_tag",
            TagKind::Space => "space_tag",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            TagKind::Area => "Area Tag",
            TagKind::Space => "Space Tag",
        }
    }

    fn value_property(self) -> &'static str {
        match self {
            TagKind::Area => "Area",
            TagKind::Space => "Space",
        }
    }

    fn other(self) -> TagKind {
        match self {
            TagKind::Area => TagKind::Space,
            TagKind::Space => TagKind::Area,
        }
    }

    fn payload(self, x: f64, y: f64, name: &str) -> CommandPayload {
        match self {
            TagKind::Area => CommandPayload::Architecture(ArchCommand::AreaTag(AreaTagInput {
                x,
                y,
                name: name.to_string(),
            })),
            TagKind::Space => CommandPayload::Architecture(ArchCommand::SpaceTag(SpaceTagInput {
                x,
                y,
                name: name.to_string(),
            })),
        }
    }
}

fn db_line(id: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        draw_order: order,
    }
}

/// Layers `0` and `3` (`ROOMS`), one fixture LINE at draw order `5`; the
/// session active layer is `LayerId(3)`.
fn app_with_seed() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(3),
            name: "ROOMS".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(db_line(FIXTURE_LINE, 5)).unwrap();
    let (app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    session.active_layer = LayerId(3);
    (app, session)
}

/// A document with only layer `0` and no entities (default active layer `0`).
fn app_plain() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    kind: TagKind,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, kind.command_id(), request)
}

fn step(app: &mut Application, session: &mut SessionState, id: CommandId) {
    execute(app, session, id, CommandPayload::None).expect("history step");
}

/// Revision, entity ids in order, BIM element count and undo depth.
fn snapshot(app: &Application) -> (Revision, Vec<EntityId>, usize, usize) {
    let drawing = drawing(app);
    (
        drawing.revision(),
        drawing.entities().map(|entity| entity.id).collect(),
        drawing.bim_elements().len(),
        undo_depth(app),
    )
}

/// `(undo_depth, redo_depth)`.
fn depths(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    kind: TagKind,
    request: CommandPayload,
    marker: &str,
) {
    let before = snapshot(app);
    let error = run(app, session, kind, request).expect_err("tag command must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        snapshot(app),
        before,
        "refusal writes no revision/entity/BIM/undo"
    );
}

fn entity_ids(outcome: &CommandOutcome) -> Vec<EntityId> {
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
}

/// Pin the full TEXT row contract: type key, trimmed content, `(x, y, 0)`
/// anchor, height 2.5, zero rotation, left/bottom alignment, no font/wrap.
fn assert_text_entity(entity: &DbEntity, name: &str, x: f64, y: f64) {
    assert_eq!(entity.object.type_key, "AcDbText");
    match &entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            style,
            ..
        } => {
            assert_eq!(text, name, "TEXT content is the trimmed tag name");
            assert_eq!(*position, p(x, y, 0.0), "TEXT anchor is (x, y, 0)");
            assert!((height - 2.5).abs() < 1e-12, "TEXT height is 2.5");
            assert_eq!(*rotation, 0.0, "no rotation");
            assert!(font.is_none(), "no font override");
            assert_eq!(*h_align, cad_domain::TextAlignH::Left);
            assert_eq!(*v_align, cad_domain::TextAlignV::Bottom);
            assert!(wrap_width.is_none(), "no wrap width");
            assert_eq!(*style, cad_domain::StyleId(0));
        }
        other => panic!("expected TEXT geometry, got {other:?}"),
    }
}

/// Pin the tag BIM element: category/name/source/evidence and the exact
/// single `Identity Data` property list (`Area` for `AREATAG`, `Space` for
/// `SPACETAG`).
fn assert_tag_element(
    kind: TagKind,
    element: &BimElement,
    name: &str,
    value: &str,
    x: f64,
    y: f64,
) {
    assert_native_element(element, kind.category(), name);
    assert_eq!(element.psets.len(), 1, "one Identity Data pset");
    let set = &element.psets[0];
    assert_eq!(set.name, "Identity Data");
    let names: Vec<&str> = set
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(names, ["Category", "Name", kind.value_property(), "X", "Y"]);
    assert_text(element, "Identity Data", "Category", kind.category());
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", kind.value_property(), value);
    assert_real(element, "Identity Data", "X", x);
    assert_real(element, "Identity Data", "Y", y);
}

/// Pin the single applied diagnostic: stable code, entity object and a message
/// naming the element, the supplied name, the anchor, the entity id and the
/// created count.
fn assert_applied_diagnostic(
    kind: TagKind,
    outcome: &CommandOutcome,
    element_name: &str,
    value: &str,
    x: f64,
    y: f64,
    id: EntityId,
) {
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, format!("{}.applied", kind.marker()));
    assert_eq!(diagnostic.object, Some(ObjectId(id.0)));
    let position = format!("({x}, {y})");
    let id_token = format!("entity {}", id.0);
    for expected in [
        kind.command_name(),
        element_name,
        value,
        position.as_str(),
        id_token.as_str(),
        "1 entity",
    ] {
        assert!(
            diagnostic.message.contains(expected),
            "missing {expected:?} in {:?}",
            diagnostic.message
        );
    }
}

fn host_command(
    document: DocumentId,
    viewport: ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

#[test]
fn area_tag_and_space_tag_create_text_annotations_with_bim_and_one_undo_step() {
    for kind in TagKind::ALL {
        let (mut app, mut session) = app_with_seed();
        let before = snapshot(&app);
        assert_eq!(
            before.1,
            vec![EntityId(FIXTURE_LINE)],
            "only the fixture LINE"
        );
        assert_eq!(depths(&app), (0, 0));

        let outcome = run(
            &mut app,
            &mut session,
            kind,
            kind.payload(1.25, -2.5, "Kitchen & Dining"),
        )
        .expect("tag command");
        let ids = entity_ids(&outcome);
        assert_eq!(ids.len(), 1, "one TEXT entity per tag");
        let id = ids[0];
        assert!(outcome.changes.is_some(), "one committed change set");
        assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
        assert_eq!(depths(&app), (before.3 + 1, 0));
        assert_eq!(entity_count(&app), before.1.len() + 1);
        assert_eq!(drawing(&app).bim_elements().len(), 1);

        let entity = drawing(&app).entity(id).expect("tag TEXT");
        assert_eq!(entity.layer, LayerId(3), "session active layer");
        assert_eq!(entity.space, SpaceId::Model, "model space");
        assert_eq!(entity.draw_order, 6, "max model draw_order (5) + 1");
        assert_text_entity(entity, "Kitchen & Dining", 1.25, -2.5);

        let element = drawing(&app).bim_element(id).expect("tag BIM element");
        let element_name = format!("{} 1", kind.prefix());
        assert_tag_element(kind, element, &element_name, "Kitchen & Dining", 1.25, -2.5);
        assert_applied_diagnostic(
            kind,
            &outcome,
            &element_name,
            "Kitchen & Dining",
            1.25,
            -2.5,
            id,
        );

        // One undo removes the TEXT and the BIM block; the fixture LINE survives.
        step(&mut app, &mut session, CommandId::Undo);
        assert!(drawing(&app).entity(id).is_none(), "undo removes the TEXT");
        assert!(
            drawing(&app).bim_element(id).is_none(),
            "undo removes the BIM block"
        );
        assert_eq!(entity_count(&app), before.1.len());
        assert_eq!(drawing(&app).bim_elements().len(), 0);
        assert_eq!(depths(&app), (before.3, 1));
        assert_eq!(
            drawing(&app)
                .entities()
                .map(|entity| entity.id)
                .collect::<Vec<_>>(),
            vec![EntityId(FIXTURE_LINE)],
            "the fixture LINE is untouched by undo"
        );

        // Redo restores the same entity id, geometry, draw order and identity.
        step(&mut app, &mut session, CommandId::Redo);
        let restored = drawing(&app).entity(id).expect("redone tag TEXT");
        assert_eq!(restored.layer, LayerId(3));
        assert_eq!(restored.space, SpaceId::Model);
        assert_eq!(restored.draw_order, 6);
        assert_text_entity(restored, "Kitchen & Dining", 1.25, -2.5);
        let restored_element = drawing(&app)
            .bim_element(id)
            .expect("redone tag BIM element");
        assert_tag_element(
            kind,
            restored_element,
            &element_name,
            "Kitchen & Dining",
            1.25,
            -2.5,
        );
        assert_eq!(
            (
                drawing(&app).entities().count(),
                drawing(&app).bim_elements().len()
            ),
            (before.1.len() + 1, 1)
        );
        assert_eq!(depths(&app), (before.3 + 1, 0));
    }
}

#[test]
fn area_tag_and_space_tag_auto_names_increment_per_category_and_undo_independently() {
    let (mut app, mut session) = app_with_seed();

    let area1 = run(
        &mut app,
        &mut session,
        TagKind::Area,
        TagKind::Area.payload(0.0, 0.0, "Lobby"),
    )
    .expect("first AREATAG");
    let area2 = run(
        &mut app,
        &mut session,
        TagKind::Area,
        TagKind::Area.payload(10.0, 20.0, "Open Office"),
    )
    .expect("second AREATAG");
    let space1 = run(
        &mut app,
        &mut session,
        TagKind::Space,
        TagKind::Space.payload(-1.0, 2.0, "Room 101"),
    )
    .expect("first SPACETAG");
    let space2 = run(
        &mut app,
        &mut session,
        TagKind::Space,
        TagKind::Space.payload(3.0, -4.0, "Conference Room A"),
    )
    .expect("second SPACETAG");
    let ids = [
        entity_ids(&area1)[0],
        entity_ids(&area2)[0],
        entity_ids(&space1)[0],
        entity_ids(&space2)[0],
    ];
    assert!(
        ids.iter()
            .enumerate()
            .all(|(index, id)| ids[..index].iter().all(|other| other != id)),
        "each call creates a new annotation"
    );
    assert_eq!(entity_count(&app), 5, "fixture LINE + four TEXT rows");
    assert_eq!(drawing(&app).bim_elements().len(), 4);
    for (index, id) in ids.iter().enumerate() {
        let entity = drawing(&app).entity(*id).expect("tag TEXT");
        assert_eq!(entity.draw_order, 6 + index as i64);
        assert_eq!(entity.layer, LayerId(3));
        assert_eq!(entity.space, SpaceId::Model);
    }

    // The area and space categories number independently: the first SPACETAG
    // is `Space Tag 1` even after two AREATAGs.
    assert_tag_element(
        TagKind::Area,
        drawing(&app)
            .bim_element(ids[0])
            .expect("first area identity"),
        "Area Tag 1",
        "Lobby",
        0.0,
        0.0,
    );
    assert_tag_element(
        TagKind::Area,
        drawing(&app)
            .bim_element(ids[1])
            .expect("second area identity"),
        "Area Tag 2",
        "Open Office",
        10.0,
        20.0,
    );
    assert_tag_element(
        TagKind::Space,
        drawing(&app)
            .bim_element(ids[2])
            .expect("first space identity"),
        "Space Tag 1",
        "Room 101",
        -1.0,
        2.0,
    );
    assert_tag_element(
        TagKind::Space,
        drawing(&app)
            .bim_element(ids[3])
            .expect("second space identity"),
        "Space Tag 2",
        "Conference Room A",
        3.0,
        -4.0,
    );
    assert_text_entity(
        drawing(&app).entity(ids[1]).expect("second area TEXT"),
        "Open Office",
        10.0,
        20.0,
    );
    assert_text_entity(
        drawing(&app).entity(ids[3]).expect("second space TEXT"),
        "Conference Room A",
        3.0,
        -4.0,
    );
    assert!(area1.diagnostics[0].message.contains("Area Tag 1"));
    assert!(area2.diagnostics[0].message.contains("Area Tag 2"));
    assert!(space1.diagnostics[0].message.contains("Space Tag 1"));
    assert!(space2.diagnostics[0].message.contains("Space Tag 2"));

    // Each call is its own undo step: undo removes only the second space tag.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(ids[3]).is_none());
    assert!(drawing(&app).bim_element(ids[3]).is_none());
    for id in &ids[..3] {
        assert!(drawing(&app).entity(*id).is_some());
        assert!(drawing(&app).bim_element(*id).is_some());
    }
    assert_eq!(entity_count(&app), 4);
    assert_eq!(drawing(&app).bim_elements().len(), 3);
    assert_eq!(depths(&app), (3, 1));

    // A second undo removes the first space tag while both area tags survive.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(ids[2]).is_none());
    assert!(drawing(&app).bim_element(ids[2]).is_none());
    assert!(drawing(&app).entity(ids[0]).is_some());
    assert!(drawing(&app).bim_element(ids[0]).is_some());
    assert!(drawing(&app).entity(ids[1]).is_some());
    assert!(drawing(&app).bim_element(ids[1]).is_some());
    assert_eq!(entity_count(&app), 3);
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_eq!(depths(&app), (2, 2));

    // Redo restores both space tags in order.
    step(&mut app, &mut session, CommandId::Redo);
    assert!(drawing(&app).entity(ids[2]).is_some());
    assert!(drawing(&app).bim_element(ids[2]).is_some());
    step(&mut app, &mut session, CommandId::Redo);
    assert!(drawing(&app).entity(ids[3]).is_some());
    assert!(drawing(&app).bim_element(ids[3]).is_some());
    assert_eq!(entity_count(&app), 5);
    assert_eq!(drawing(&app).bim_elements().len(), 4);
    assert_eq!(depths(&app), (4, 0));
}

#[test]
fn area_tag_and_space_tag_accept_64_character_spaced_trimmed_and_punctuated_names() {
    for kind in TagKind::ALL {
        let (mut app, mut session) = app_plain();

        // 64 characters is accepted and kept verbatim, including spaces.
        let name64 = format!("{} {}", "A".repeat(31), "B".repeat(32));
        assert_eq!(name64.chars().count(), 64);
        let first = run(
            &mut app,
            &mut session,
            kind,
            kind.payload(1.0, 2.0, &name64),
        )
        .expect("64-char name");
        let first_id = entity_ids(&first)[0];
        assert_text_entity(
            drawing(&app).entity(first_id).expect("64-char TEXT"),
            &name64,
            1.0,
            2.0,
        );
        let first_element = drawing(&app)
            .bim_element(first_id)
            .expect("64-char identity");
        assert_tag_element(
            kind,
            first_element,
            &format!("{} 1", kind.prefix()),
            &name64,
            1.0,
            2.0,
        );
        assert_eq!(
            first_element.pset_text("Identity Data", kind.value_property()),
            Some(name64.as_str()),
            "the full 64-character name is stored"
        );

        // Surrounding whitespace is trimmed; internal spaces are preserved.
        let second = run(
            &mut app,
            &mut session,
            kind,
            kind.payload(-3.5, 4.25, "  Open Office  "),
        )
        .expect("trimmed spaced name");
        let second_id = entity_ids(&second)[0];
        assert_text_entity(
            drawing(&app).entity(second_id).expect("trimmed TEXT"),
            "Open Office",
            -3.5,
            4.25,
        );
        assert_tag_element(
            kind,
            drawing(&app)
                .bim_element(second_id)
                .expect("trimmed identity"),
            &format!("{} 2", kind.prefix()),
            "Open Office",
            -3.5,
            4.25,
        );

        // Padding around a 64-character name trims down to exactly 64 characters.
        let padded64 = format!("  {name64}  ");
        let third = run(
            &mut app,
            &mut session,
            kind,
            kind.payload(0.5, -0.5, &padded64),
        )
        .expect("padded 64-char name");
        let third_id = entity_ids(&third)[0];
        assert_text_entity(
            drawing(&app).entity(third_id).expect("padded 64-char TEXT"),
            &name64,
            0.5,
            -0.5,
        );
        assert_tag_element(
            kind,
            drawing(&app)
                .bim_element(third_id)
                .expect("padded 64-char identity"),
            &format!("{} 3", kind.prefix()),
            &name64,
            0.5,
            -0.5,
        );

        // Punctuation, digits and a numeric suffix are ordinary names.
        let fourth = run(
            &mut app,
            &mut session,
            kind,
            kind.payload(2.0, 3.0, "AREA-1.2/A_9:#"),
        )
        .expect("punctuated name");
        let fourth_id = entity_ids(&fourth)[0];
        assert_text_entity(
            drawing(&app).entity(fourth_id).expect("punctuated TEXT"),
            "AREA-1.2/A_9:#",
            2.0,
            3.0,
        );
        assert_tag_element(
            kind,
            drawing(&app)
                .bim_element(fourth_id)
                .expect("punctuated identity"),
            &format!("{} 4", kind.prefix()),
            "AREA-1.2/A_9:#",
            2.0,
            3.0,
        );
        assert_eq!(entity_count(&app), 4);
        assert_eq!(drawing(&app).bim_elements().len(), 4);
    }
}

#[test]
fn area_tag_and_space_tag_refuse_invalid_input_without_writing() {
    for kind in TagKind::ALL {
        let (mut app, mut session) = app_with_seed();
        let before = snapshot(&app);
        let long_name = "A".repeat(65);
        let padded_long_name = format!(" {long_name} ");
        let marker = |suffix: &str| format!("{}.{suffix}", kind.marker());
        let cases: Vec<(CommandPayload, String)> = vec![
            // Non-finite coordinates (axis-named markers).
            (kind.payload(f64::NAN, 0.0, "Area 101"), marker("x")),
            (kind.payload(0.0, f64::NAN, "Area 101"), marker("y")),
            (kind.payload(f64::INFINITY, 0.0, "Area 101"), marker("x")),
            (
                kind.payload(0.0, f64::NEG_INFINITY, "Area 101"),
                marker("y"),
            ),
            // Coordinates beyond the ±1_000_000 extent.
            (kind.payload(1_000_000.5, 0.0, "Area 101"), marker("x")),
            (kind.payload(0.0, -1_000_000.5, "Area 101"), marker("y")),
            (kind.payload(f64::MAX, 0.0, "Area 101"), marker("x")),
            (kind.payload(0.0, -f64::MAX, "Area 101"), marker("y")),
            // Empty/blank name (missing name at the command layer).
            (kind.payload(0.0, 0.0, ""), marker("name")),
            (kind.payload(0.0, 0.0, "   "), marker("name")),
            (kind.payload(0.0, 0.0, "\t\n "), marker("name")),
            // 65 characters, with and without surrounding whitespace.
            (kind.payload(0.0, 0.0, &long_name), marker("name")),
            (kind.payload(0.0, 0.0, &padded_long_name), marker("name")),
            // Control characters: NUL, tab, newline, DEL and C1 controls.
            (kind.payload(0.0, 0.0, "Area\u{0}101"), marker("name")),
            (kind.payload(0.0, 0.0, "Area\t101"), marker("name")),
            (kind.payload(0.0, 0.0, "Area\n101"), marker("name")),
            (kind.payload(0.0, 0.0, "Area\u{1f}101"), marker("name")),
            (kind.payload(0.0, 0.0, "Area\u{7f}101"), marker("name")),
            (kind.payload(0.0, 0.0, "Area\u{85}101"), marker("name")),
            (kind.payload(0.0, 0.0, "Area\u{9f}101"), marker("name")),
            // Missing, foreign and cross-command payloads.
            (CommandPayload::None, marker("payload")),
            (
                CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                    elevation: 0.0,
                    name: None,
                })),
                marker("payload"),
            ),
            (kind.other().payload(0.0, 0.0, "Cross"), marker("payload")),
        ];
        for (request, expected) in cases {
            refuse(&mut app, &mut session, kind, request, &expected);
        }
        assert_eq!(snapshot(&app), before);
        assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
    }
}

#[test]
fn area_tag_and_space_tag_accept_coordinates_at_the_magnitude_bound() {
    for kind in TagKind::ALL {
        let (mut app, mut session) = app_plain();
        let outcome = run(
            &mut app,
            &mut session,
            kind,
            kind.payload(-1_000_000.0, 1_000_000.0, "Corner Area"),
        )
        .expect("boundary coordinates are accepted");
        let id = entity_ids(&outcome)[0];
        assert_text_entity(
            drawing(&app).entity(id).expect("boundary TEXT"),
            "Corner Area",
            -1_000_000.0,
            1_000_000.0,
        );
        let element = drawing(&app).bim_element(id).expect("boundary identity");
        assert_tag_element(
            kind,
            element,
            &format!("{} 1", kind.prefix()),
            "Corner Area",
            -1_000_000.0,
            1_000_000.0,
        );
        assert_eq!(depths(&app), (1, 0));
    }
}

#[test]
fn area_tag_and_space_tag_round_trip_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::AreaTag,
                TagKind::Area.payload(12.5, -3.25, "Kitchen"),
            ),
        )
        .expect("AREATAG 1");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::SpaceTag,
                TagKind::Space.payload(-4.0, 9.5, "Room 101"),
            ),
        )
        .expect("SPACETAG 1");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("areatag.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    // `draw_order` is runtime state: the snapshot decoder hydrates 0 for it and
    // display order is rebuilt from id order, so the reopened rows are compared
    // on identity, layer, space, geometry and psets, never on the live draw
    // order.
    let max_existing_order = {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        let expected = [
            (TagKind::Area, "Area Tag 1", "Kitchen", 12.5, -3.25),
            (TagKind::Space, "Space Tag 1", "Room 101", -4.0, 9.5),
        ];
        for (kind, name, value, x, y) in expected {
            let rows: Vec<(EntityId, &BimElement)> = db
                .bim_elements()
                .iter()
                .filter(|(_, element)| element.category.as_deref() == Some(kind.category()))
                .map(|(id, element)| (*id, element))
                .collect();
            assert_eq!(
                rows.len(),
                1,
                "one persisted `{}` identity",
                kind.category()
            );
            let (id, element) = rows[0];
            assert_tag_element(kind, element, name, value, x, y);
            let entity = db.entity(id).expect("persisted tag TEXT");
            assert_eq!(entity.space, SpaceId::Model);
            assert_eq!(entity.layer, LayerId(0));
            assert_text_entity(entity, value, x, y);
        }
        db.entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .unwrap_or(0)
    };

    // The reopened document is still replayable: another AREATAG continues the
    // area auto-name and follows the reopened model maximum draw_order + 1.
    let third = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::AreaTag,
                TagKind::Area.payload(1.0, 2.0, "Open Office"),
            ),
        )
        .expect("AREATAG after reopen");
    assert_eq!(third.objects.len(), 1, "one new TEXT after reopen");
    let third_id = EntityId(third.objects[0].0);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let third_entity = db.entity(third_id).expect("new area-tag TEXT after reopen");
    assert_eq!(third_entity.layer, LayerId(0));
    assert_eq!(third_entity.space, SpaceId::Model);
    assert_eq!(
        third_entity.draw_order,
        max_existing_order + 1,
        "the new area tag follows the current model maximum draw_order"
    );
    assert_text_entity(third_entity, "Open Office", 1.0, 2.0);
    let third_element = db
        .bim_element(third_id)
        .expect("new area-tag identity after reopen");
    assert_tag_element(
        TagKind::Area,
        third_element,
        "Area Tag 2",
        "Open Office",
        1.0,
        2.0,
    );
    assert_eq!(
        db.bim_elements().len(),
        3,
        "two persisted + one new identity"
    );
}

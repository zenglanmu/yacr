//! Round-28 BIM assembly rename: `ASSEMBLYRENAME <old> <new>`.
//!
//! Contracts covered:
//! * a created marker renaming updates the TEXT content (preserving position,
//!   height, alignment, layer and `draw_order`), the BIM `name`,
//!   `Identity Data/Name`, `Identity Data/Title` and `Assembly Data/Name`,
//!   keeps `MemberCount`/`Members`/origin and the member rows, commits one
//!   revision and one undo step, and one undo/redo restores/replays both sides;
//! * lookup by BIM `name` or `Identity Data/Name` (case-sensitive, including a
//!   pre-seeded non-TEXT row where missing Title/Assembly Data slots are
//!   inserted), lowest `EntityId` when several match with the candidates named
//!   in the diagnostic, and `old == new` exactly when trimmed (successful no-op
//!   with `nothing written`);
//! * new-name duplicate refusal for another assembly (BIM `name` or
//!   `Identity Data/Name`), target-self exclusion, missing/blank/over-long/
//!   control old and new names, wrong payloads, and quoted-field parser
//!   escapes/refusals — every refusal writes nothing;
//! * after a rename `ASSEMBLYDELETE` finds the new name and refuses the old
//!   name; a snapshot save/reopen round trip keeps the renamed TEXT and BIM
//!   block and still deletes by the new name (no `draw_order` assertion:
//!   reopened snaps hydrate `0` and rebuild display order).
//!
//! Wiring note: the shared registration adds `CommandId::AssemblyRename`,
//! `ArchCommand::AssemblyRename(AssemblyRenameInput { old_name, new_name })`,
//! the `AssemblyRenameInput` re-export, the command table/dispatch entry
//! calling `Application::assembly_rename`, the `ASSEMBLYRENAME` text parser
//! (mapping argument refusals to `assemblyrename.payload`), and declares this
//! module from `tests/drawing/mod.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{AssemblyDeleteInput, AssemblyInput, AssemblyRenameInput, LevelInput};
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use crate::{parse_assembly_rename_argument, AssemblyRenameArgumentError};
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use std::sync::Arc;

/// Active layer the markers are expected on (not layer `0`).
const LAYER_ASSEMBLY: LayerId = LayerId(5);
const WALL: u128 = 10;
const DOOR: u128 = 11;
const WINDOW: u128 = 12;
const PLAIN: u128 = 20;
const SEEDED: u128 = 60;
const MAX_FIXTURE_ORDER: i64 = 50;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn row(id: u128, type_key: &str, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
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
        draw_order: order,
    }
}

fn line_row(id: u128, start: Point3, end: Point3, order: i64) -> DbEntity {
    row(id, "AcDbLine", SemanticGeometry::Line { start, end }, order)
}

fn bim_element(category: &str, name: &str) -> BimElement {
    BimElement {
        category: Some(category.into()),
        name: Some(name.into()),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

/// A pre-seeded `assembly` element whose BIM name and `Identity Data/Name`
/// differ, with only that one property (no Title or Assembly Data pset).
fn seeded_assembly(identity_name: &str) -> BimElement {
    let mut element = bim_element("assembly", "Seeded BIM Name");
    element.psets.push(BimPropertySet {
        name: "Identity Data".into(),
        properties: vec![BimProperty {
            name: "Name".into(),
            value: BimValue::Text(identity_name.into()),
        }],
    });
    element
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn assembly_payload(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Assembly(AssemblyInput {
        name: name.to_string(),
    }))
}

fn delete_payload(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::AssemblyDelete(AssemblyDeleteInput {
        name: name.to_string(),
    }))
}

fn rename_payload(old_name: &str, new_name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::AssemblyRename(AssemblyRenameInput {
        old_name: old_name.to_string(),
        new_name: new_name.to_string(),
    }))
}

fn step(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("history step");
}

fn depths_of(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

fn document_state(app: &Application, document: DocumentId) -> (Revision, usize, usize) {
    let drawing = &app.workspace.documents[&document].drawing;
    (
        drawing.revision(),
        drawing.entities().count(),
        drawing.bim_elements().len(),
    )
}

/// Fixture rows and their BIM identities (same layout as round 27):
/// `WALL` 10, `DOOR` 11, `WINDOW` 12, plain `PLAIN` 20 and a seeded `assembly`
/// row `SEEDED` 60 whose entity is a LINE.
fn fixture() -> (Vec<DbEntity>, Vec<(u128, BimElement)>) {
    let rows = vec![
        line_row(WALL, p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 10),
        line_row(DOOR, p(4.0, 2.0, 1.0), p(8.0, 2.0, 1.0), 20),
        row(
            WINDOW,
            "AcDbCircle",
            SemanticGeometry::Circle {
                center: p(2.0, 4.0, 2.0),
                normal: p(0.0, 0.0, 1.0),
                radius: 1.0,
            },
            30,
        ),
        line_row(PLAIN, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 40),
        line_row(
            SEEDED,
            p(0.0, 0.0, 0.0),
            p(1.0, 1.0, 0.0),
            MAX_FIXTURE_ORDER,
        ),
    ];
    let bims = vec![
        (WALL, bim_element("wall", "Wall A")),
        (DOOR, bim_element("door", "Door A")),
        (WINDOW, bim_element("window", "Window A")),
        (SEEDED, seeded_assembly("Seeded Identity Name")),
    ];
    (rows, bims)
}

fn add_layers(builder: &mut DrawingDatabaseBuilder) {
    for (id, name) in [(LayerId(0), "0"), (LAYER_ASSEMBLY, "ASSEMBLY")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
}

fn add_fixture(builder: &mut DrawingDatabaseBuilder, seeded: bool) {
    add_layers(builder);
    let (rows, bims) = fixture();
    for row in rows {
        if !seeded && row.id == EntityId(SEEDED) {
            continue;
        }
        builder.insert_entity(row).unwrap();
    }
    for (id, element) in bims {
        if !seeded && id == SEEDED {
            continue;
        }
        builder.set_entity_bim(EntityId(id), element).unwrap();
    }
}

struct Harness {
    app: Application,
    session: SessionState,
}

impl Harness {
    fn new() -> Self {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        add_fixture(&mut builder, true);
        let (app, session, _) = app_from_builder(builder);
        let mut harness = Self { app, session };
        harness.session.active_layer = LAYER_ASSEMBLY;
        harness
    }

    fn select(&mut self, ids: &[u128]) {
        self.session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
    }

    fn drawing(&self) -> &DrawingDatabase {
        &self.app.workspace.documents[&DocumentId(1)].drawing
    }

    fn depths(&self) -> (usize, usize) {
        depths_of(&self.app)
    }

    fn state(&self) -> (Revision, Vec<EntityId>, usize, (usize, usize)) {
        let drawing = self.drawing();
        (
            drawing.revision(),
            drawing.entities().map(|entity| entity.id).collect(),
            drawing.bim_elements().len(),
            depths_of(&self.app),
        )
    }

    fn run_assembly(&mut self, name: &str) -> CadResult<CommandOutcome> {
        self.app.execute(
            &mut self.session,
            Command {
                schema_version: 1,
                id: CommandId::Assembly,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: assembly_payload(name),
            },
        )
    }

    fn create(&mut self, name: &str) -> EntityId {
        self.select(&[WALL, DOOR, WINDOW]);
        let outcome = self.run_assembly(name).expect("ASSEMBLY");
        EntityId(outcome.objects[0].0)
    }

    fn run_rename(&mut self, payload: CommandPayload) -> CadResult<CommandOutcome> {
        self.app.execute(
            &mut self.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyRename,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload,
            },
        )
    }

    fn rename(&mut self, old_name: &str, new_name: &str) -> CadResult<CommandOutcome> {
        self.run_rename(rename_payload(old_name, new_name))
    }

    fn refuse_rename(&mut self, payload: CommandPayload, marker: &str) {
        let before = self.state();
        let error = self
            .run_rename(payload)
            .expect_err("ASSEMBLYRENAME must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(self.state(), before, "rename refusal writes nothing");
    }

    fn run_delete(&mut self, payload: CommandPayload) -> CadResult<CommandOutcome> {
        self.app.execute(
            &mut self.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyDelete,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload,
            },
        )
    }

    fn delete(&mut self, name: &str) -> CadResult<CommandOutcome> {
        self.run_delete(delete_payload(name))
    }

    fn refuse_delete(&mut self, payload: CommandPayload, marker: &str) {
        let before = self.state();
        let error = self
            .run_delete(payload)
            .expect_err("ASSEMBLYDELETE must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(self.state(), before, "delete refusal writes nothing");
    }

    fn undo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Undo);
    }

    fn redo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Redo);
    }
}

fn marker_text(entity: &DbEntity) -> &str {
    match &entity.geometry {
        SemanticGeometry::Text { text, .. } => text,
        other => panic!("expected a TEXT marker, got {other:?}"),
    }
}

fn text_prop<'a>(element: &'a BimElement, set: &str, name: &str) -> Option<&'a str> {
    match element.pset_value(set, name) {
        Some(BimValue::Text(value)) => Some(value.as_str()),
        _ => None,
    }
}

fn assert_named(element: &BimElement, name: &str) {
    assert_eq!(element.category.as_deref(), Some("assembly"));
    assert_eq!(element.name.as_deref(), Some(name));
    for (set, prop) in [
        ("Identity Data", "Name"),
        ("Identity Data", "Title"),
        ("Assembly Data", "Name"),
    ] {
        assert_eq!(text_prop(element, set, prop), Some(name), "{set}.{prop}");
    }
}

#[test]
fn assembly_rename_updates_text_and_bim_in_one_revision_with_undo_and_redo() {
    let mut harness = Harness::new();
    let id = harness.create("Tower A");
    let marker_before = harness.drawing().entity(id).cloned().expect("marker TEXT");
    let element_before = harness
        .drawing()
        .bim_element(id)
        .cloned()
        .expect("marker BIM");
    let members_before: Vec<(EntityId, Option<DbEntity>)> = [WALL, DOOR, WINDOW]
        .iter()
        .map(|entity| {
            (
                EntityId(*entity),
                harness.drawing().entity(EntityId(*entity)).cloned(),
            )
        })
        .collect();
    let before = harness.state();

    let outcome = harness
        .rename("Tower A", "Tower B")
        .expect("ASSEMBLYRENAME");
    let out = &outcome.diagnostics[0];
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(out.code, "assembly.renamed");
    assert_eq!(out.object, Some(ObjectId(id.0)));
    let entity_text = format!("entity {}", id.0);
    for expected in ["Tower A", "Tower B", entity_text.as_str()] {
        assert!(
            out.message.contains(expected),
            "missing {expected:?} in {:?}",
            out.message
        );
    }
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert!(outcome.changes.is_some(), "one committed change set");

    // The TEXT content changed and every other marker field is preserved.
    let mut expected_marker = marker_before.clone();
    if let SemanticGeometry::Text { text, .. } = &mut expected_marker.geometry {
        *text = "Tower B".into();
    }
    assert_eq!(
        harness.drawing().entity(id),
        Some(&expected_marker),
        "marker TEXT content updated; position/height/alignment/layer/draw_order kept"
    );

    // BIM names updated, members/origin/count and other psets kept.
    let element_after = harness
        .drawing()
        .bim_element(id)
        .cloned()
        .expect("renamed BIM block");
    assert_named(&element_after, "Tower B");
    assert_eq!(element_after.psets.len(), element_before.psets.len());
    assert_eq!(
        element_after.pset_value("Assembly Data", "MemberCount"),
        Some(&BimValue::Integer(3))
    );
    assert_eq!(
        text_prop(&element_after, "Assembly Data", "Members"),
        Some("10, 11, 12")
    );
    for (prop, expected) in [("OriginX", 4.0), ("OriginY", 2.5), ("OriginZ", 1.0)] {
        assert_eq!(
            element_after.pset_real("Assembly Data", prop),
            Some(expected),
            "Assembly Data.{prop}"
        );
    }
    for (entity_id, entity_before) in &members_before {
        assert_eq!(
            harness.drawing().entity(*entity_id),
            entity_before.as_ref(),
            "member {entity_id:?} is untouched"
        );
    }

    // One revision and one undo step; entity and BIM counts stay the same.
    assert_eq!(
        harness.drawing().revision(),
        Revision(before.0 .0 + 1),
        "one revision"
    );
    assert_eq!(
        harness.depths(),
        (before.3 .0 + 1, 0),
        "one rename undo step on top of the create step"
    );
    assert_eq!(harness.drawing().entities().count(), before.1.len());
    assert_eq!(harness.drawing().bim_elements().len(), before.2);

    // Undo restores old TEXT and old psets; redo replays the rename.
    harness.undo();
    assert_eq!(
        harness.drawing().entity(id),
        Some(&marker_before),
        "undo restores the marker TEXT exactly"
    );
    assert_eq!(
        harness.drawing().bim_element(id),
        Some(&element_before),
        "undo restores the old BIM psets exactly"
    );
    assert_eq!(harness.depths(), (before.3 .0, 1));
    harness.redo();
    assert_eq!(harness.drawing().entity(id), Some(&expected_marker));
    assert_eq!(harness.drawing().bim_element(id), Some(&element_after));
    assert_eq!(harness.depths(), (before.3 .0 + 1, 0));
}

#[test]
fn assembly_rename_matches_bim_name_and_identity_name_and_updates_seeded_rows() {
    // Lookup through the BIM name on a seeded non-TEXT marker.
    let mut harness = Harness::new();
    let seeded_before = harness
        .drawing()
        .entity(EntityId(SEEDED))
        .cloned()
        .expect("seeded entity");
    let outcome = harness
        .rename("Seeded BIM Name", "Seeded Renamed")
        .expect("rename by BIM name");
    assert_eq!(outcome.objects, vec![ObjectId(SEEDED)]);
    assert_eq!(
        harness.drawing().entity(EntityId(SEEDED)),
        Some(&seeded_before),
        "a non-TEXT seeded marker keeps its geometry and layer"
    );
    let element = harness
        .drawing()
        .bim_element(EntityId(SEEDED))
        .cloned()
        .expect("seeded BIM");
    assert_named(&element, "Seeded Renamed");
    assert_eq!(
        element.pset_value("Assembly Data", "MemberCount"),
        None,
        "no member count is invented"
    );
    harness.refuse_rename(
        rename_payload("Seeded BIM Name", "Other"),
        "assemblyrename.not_found",
    );
    harness.refuse_rename(
        rename_payload("seeded bim name", "Other"),
        "assemblyrename.not_found",
    );

    // Lookup through `Identity Data/Name`.
    let mut by_identity = Harness::new();
    by_identity
        .rename("Seeded Identity Name", "Identity Renamed")
        .expect("rename by Identity Data/Name");
    let element = by_identity
        .drawing()
        .bim_element(EntityId(SEEDED))
        .cloned()
        .expect("seeded BIM");
    assert_named(&element, "Identity Renamed");

    // The target's own other stored name does not count as a duplicate.
    let mut self_named = Harness::new();
    self_named
        .rename("Seeded BIM Name", "Seeded Identity Name")
        .expect("target self exclusion");
    let element = self_named
        .drawing()
        .bim_element(EntityId(SEEDED))
        .cloned()
        .expect("seeded BIM");
    assert_named(&element, "Seeded Identity Name");
}

/// Two assembly rows sharing one name: id 70 matches through the BIM name and
/// id 80 through `Identity Data/Name`.
fn duplicate_candidates_harness() -> Harness {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_layers(&mut builder);
    builder
        .insert_entity(line_row(70, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 1))
        .unwrap();
    let mut by_bim = bim_element("assembly", "Duplicate Name");
    by_bim.psets.push(BimPropertySet {
        name: "Identity Data".into(),
        properties: vec![BimProperty {
            name: "Name".into(),
            value: BimValue::Text("Other Identity".into()),
        }],
    });
    builder.set_entity_bim(EntityId(70), by_bim).unwrap();
    builder
        .insert_entity(line_row(80, p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 2))
        .unwrap();
    let mut by_identity = bim_element("assembly", "Other BIM Name");
    by_identity.psets.push(BimPropertySet {
        name: "Identity Data".into(),
        properties: vec![BimProperty {
            name: "Name".into(),
            value: BimValue::Text("Duplicate Name".into()),
        }],
    });
    builder.set_entity_bim(EntityId(80), by_identity).unwrap();
    let (app, mut session, _) = app_from_builder(builder);
    session.active_layer = LAYER_ASSEMBLY;
    Harness { app, session }
}

#[test]
fn assembly_rename_picks_the_lowest_entity_id_when_several_match() {
    let mut harness = duplicate_candidates_harness();
    let entity_70_before = harness
        .drawing()
        .entity(EntityId(70))
        .cloned()
        .expect("entity 70");
    let outcome = harness
        .rename("Duplicate Name", "Renamed")
        .expect("rename duplicate assembly");
    assert_eq!(outcome.objects, vec![ObjectId(70)]);
    let message = &outcome.diagnostics[0].message;
    for expected in [
        "Duplicate Name",
        "Renamed",
        "2 assembly elements matched",
        "lowest entity id",
        "70",
        "80",
    ] {
        assert!(
            message.contains(expected),
            "missing {expected:?} in {message:?}"
        );
    }
    assert_eq!(
        harness.drawing().entity(EntityId(70)),
        Some(&entity_70_before),
        "non-TEXT candidate geometry untouched"
    );
    let chosen = harness
        .drawing()
        .bim_element(EntityId(70))
        .cloned()
        .expect("chosen BIM");
    assert_named(&chosen, "Renamed");
    let other = harness
        .drawing()
        .bim_element(EntityId(80))
        .cloned()
        .expect("other BIM");
    assert_eq!(other.name.as_deref(), Some("Other BIM Name"));
    assert_eq!(
        text_prop(&other, "Identity Data", "Name"),
        Some("Duplicate Name"),
        "the other candidate stays untouched"
    );

    let second = harness
        .rename("Duplicate Name", "Second")
        .expect("rename remaining candidate");
    assert_eq!(second.objects, vec![ObjectId(80)]);
    let message = &second.diagnostics[0].message;
    assert!(message.contains("80"), "message: {message:?}");
    assert!(
        !message.contains("candidates:"),
        "single match carries no candidate note: {message:?}"
    );
    let other = harness
        .drawing()
        .bim_element(EntityId(80))
        .cloned()
        .expect("remaining BIM");
    assert_named(&other, "Second");
}

#[test]
fn assembly_rename_to_the_same_name_is_a_trimmed_noop_without_writing() {
    let mut harness = Harness::new();
    let id = harness.create("Tower A");
    let before = harness.state();
    let outcome = harness.rename("Tower A", "Tower A").expect("no-op rename");
    assert!(outcome.changes.is_none(), "no-op commits no change set");
    assert!(
        outcome.objects.is_empty(),
        "no-op reports no changed object"
    );
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "assembly.renamed");
    assert_eq!(outcome.diagnostics[0].object, Some(ObjectId(id.0)));
    let entity_text = format!("entity {}", id.0);
    for expected in ["Tower A", "nothing written", entity_text.as_str()] {
        assert!(
            outcome.diagnostics[0].message.contains(expected),
            "missing {expected:?} in {:?}",
            outcome.diagnostics[0].message
        );
    }
    assert_eq!(harness.state(), before, "no-op writes nothing");
    // Trimming applies before equality: padded old and new are equal.
    harness
        .rename("  Tower A  ", "Tower A")
        .expect("padded no-op");
    assert_eq!(harness.state(), before, "padded no-op writes nothing");
    // A padded rename still writes the trimmed names.
    harness
        .rename("  Tower A  ", "  Tower B  ")
        .expect("trimmed rename");
    let entity = harness.drawing().entity(id).cloned().expect("marker TEXT");
    assert_eq!(marker_text(&entity), "Tower B");
    let element = harness
        .drawing()
        .bim_element(id)
        .cloned()
        .expect("renamed BIM");
    assert_named(&element, "Tower B");
}

#[test]
fn assembly_rename_refuses_another_assemblys_name_with_zero_writes() {
    let mut harness = Harness::new();
    let tower = harness.create("Tower A");
    harness.select(&[WALL, DOOR]);
    let pair = EntityId(harness.run_assembly("Pair").expect("Pair").objects[0].0);
    let before = harness.state();
    for new_name in ["Pair", "Seeded BIM Name", "Seeded Identity Name"] {
        harness.refuse_rename(
            rename_payload("Tower A", new_name),
            "assemblyrename.duplicate",
        );
    }
    assert_eq!(harness.state(), before, "duplicate refusals write nothing");

    let outcome = harness
        .rename("Tower A", "pair")
        .expect("case-sensitive rename");
    assert_eq!(outcome.objects, vec![ObjectId(tower.0)]);
    let renamed = harness
        .drawing()
        .bim_element(tower)
        .cloned()
        .expect("renamed BIM");
    assert_named(&renamed, "pair");
    let untouched = harness
        .drawing()
        .bim_element(pair)
        .cloned()
        .expect("Pair BIM");
    assert_eq!(untouched.name.as_deref(), Some("Pair"));
}

#[test]
fn assembly_rename_refuses_missing_names_bad_names_and_bad_payloads_without_writing() {
    let mut harness = Harness::new();
    let _ = harness.create("Tower A");
    let before = harness.state();
    harness.refuse_rename(rename_payload("Missing", "New"), "assemblyrename.not_found");
    harness.refuse_rename(rename_payload("tower a", "New"), "assemblyrename.not_found");
    let long = "A".repeat(65);
    for bad in ["", "   ", "\t\n ", long.as_str()] {
        harness.refuse_rename(rename_payload(bad, "New"), "assemblyrename.name");
        harness.refuse_rename(rename_payload("Tower A", bad), "assemblyrename.name");
    }
    let old_error = harness
        .run_rename(rename_payload("", "New"))
        .expect_err("empty old name");
    assert!(
        format!("{old_error:?}").contains("old name"),
        "old name refusal: {old_error:?}"
    );
    let new_error = harness
        .run_rename(rename_payload("Tower A", ""))
        .expect_err("empty new name");
    assert!(
        format!("{new_error:?}").contains("new name"),
        "new name refusal: {new_error:?}"
    );

    for bad in [
        "Tower\tA",
        "Tower\nA",
        "Tower\u{0}A",
        "Tower\u{1f}A",
        "Tower\u{7f}A",
        "Tower\u{85}A",
        "Tower\u{9f}A",
    ] {
        harness.refuse_rename(rename_payload(bad, "New"), "assemblyrename.name");
        harness.refuse_rename(rename_payload("Tower A", bad), "assemblyrename.name");
    }
    for payload in [
        CommandPayload::None,
        assembly_payload("Tower A"),
        delete_payload("Tower A"),
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
    ] {
        harness.refuse_rename(payload, "assemblyrename.payload");
    }
    assert_eq!(harness.state(), before, "every refusal writes nothing");
}

#[test]
fn assembly_rename_argument_parser_handles_quotes_escapes_and_refusals() {
    let input = parse_assembly_rename_argument("Old New").expect("unquoted fields");
    assert_eq!(
        (input.old_name.as_str(), input.new_name.as_str()),
        ("Old", "New")
    );

    let input = parse_assembly_rename_argument(r#""Old Name" "New Name""#).expect("quoted");
    assert_eq!(
        (input.old_name.as_str(), input.new_name.as_str()),
        ("Old Name", "New Name")
    );

    let input = parse_assembly_rename_argument(r#""Old \"A\"" "New \\B""#).expect("escaped quotes");
    assert_eq!(input.old_name, "Old \"A\"");
    assert_eq!(input.new_name, "New \\B");

    let input = parse_assembly_rename_argument(r#"Old"Name New"#).expect("unquoted quote");
    assert_eq!(
        (input.old_name.as_str(), input.new_name.as_str()),
        ("Old\"Name", "New")
    );

    let input = parse_assembly_rename_argument(r#""  padded  " "x y""#).expect("padded quote");
    assert_eq!(input.old_name, "  padded  ");
    assert_eq!(input.new_name, "x y");

    let input = parse_assembly_rename_argument("\"\" \"\"").expect("empty quoted fields");
    assert_eq!(input.old_name, "");
    assert_eq!(input.new_name, "");

    assert_eq!(
        parse_assembly_rename_argument("").unwrap_err(),
        AssemblyRenameArgumentError::Empty
    );
    assert_eq!(
        parse_assembly_rename_argument("OnlyOne").unwrap_err(),
        AssemblyRenameArgumentError::FieldCount(1)
    );
    assert_eq!(
        parse_assembly_rename_argument("A B C").unwrap_err(),
        AssemblyRenameArgumentError::FieldCount(3)
    );
    assert_eq!(
        parse_assembly_rename_argument("\"Old Name").unwrap_err(),
        AssemblyRenameArgumentError::UnclosedQuote
    );
    assert_eq!(
        parse_assembly_rename_argument("\"Old\"x New").unwrap_err(),
        AssemblyRenameArgumentError::TrailingCharacters
    );
    assert_eq!(
        parse_assembly_rename_argument("Old\tNew").unwrap_err(),
        AssemblyRenameArgumentError::ControlCharacter
    );
    let mut harness = Harness::new();
    harness.select(&[WALL, DOOR, WINDOW]);
    let id = EntityId(
        harness
            .run_assembly("Old \"A\"")
            .expect("quoted assembly name")
            .objects[0]
            .0,
    );
    let parsed = parse_assembly_rename_argument("\"Old \\\"A\\\"\" \"New \\\"B\\\"\"")
        .expect("quoted fields");
    harness
        .run_rename(CommandPayload::Architecture(ArchCommand::AssemblyRename(
            parsed,
        )))
        .expect("rename via parsed fields");
    let entity = harness.drawing().entity(id).cloned().expect("marker TEXT");
    assert_eq!(marker_text(&entity), "New \"B\"");
    let element = harness
        .drawing()
        .bim_element(id)
        .cloned()
        .expect("renamed BIM");
    assert_named(&element, "New \"B\"");
}

#[test]
fn assembly_rename_then_delete_by_new_name_and_snapshot_reopen_round_trip() {
    // ASSEMBLYDELETE finds the new name and refuses the old one.
    let mut harness = Harness::new();
    let id = harness.create("Core & Shell");
    harness
        .rename("Core & Shell", "Core Renamed")
        .expect("rename before delete");
    harness.refuse_delete(delete_payload("Core & Shell"), "assemblydelete.not_found");
    let deleted = harness.delete("Core Renamed").expect("delete renamed");
    assert_eq!(deleted.diagnostics[0].code, "assembly.deleted");
    assert_eq!(deleted.objects, vec![ObjectId(id.0)]);
    assert!(harness.drawing().entity(id).is_none());
    assert!(harness.drawing().bim_element(id).is_none());
    let recreated = harness.create("Core & Shell");
    assert_ne!(recreated, id, "the old name is free again");
    let element = harness
        .drawing()
        .bim_element(recreated)
        .cloned()
        .expect("recreated BIM");
    assert_named(&element, "Core & Shell");

    // Snapshot save/reopen keeps the renamed marker and deletes by new name.
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_fixture(&mut builder, false);
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.session.active_layer = LAYER_ASSEMBLY;
    host.session.selection = SelectionSet::from_refs([WALL, DOOR, WINDOW].into_iter().map(ref_of));
    let created = host
        .application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::Assembly,
                document,
                viewport: host.viewport_id,
                payload: assembly_payload("Core & Shell"),
            },
        )
        .expect("ASSEMBLY before save");
    let id = EntityId(created.objects[0].0);
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyRename,
                document,
                viewport: host.viewport_id,
                payload: rename_payload("Core & Shell", "Core Renamed"),
            },
        )
        .expect("ASSEMBLYRENAME before save");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("assembly-rename.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let viewport = reopened.viewport_id;
    {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        let entity = db.entity(id).expect("persisted marker TEXT");
        assert_eq!(marker_text(entity), "Core Renamed");
        let element = db.bim_element(id).expect("persisted assembly BIM");
        assert_named(element, "Core Renamed");
        assert_eq!(
            element.pset_value("Assembly Data", "MemberCount"),
            Some(&BimValue::Integer(3))
        );
        assert_eq!(
            text_prop(element, "Assembly Data", "Members"),
            Some("10, 11, 12")
        );
        assert_eq!(element.pset_real("Assembly Data", "OriginX"), Some(4.0));
    }
    let before = document_state(&reopened.application, reopened_document);
    let error = reopened
        .application
        .execute(
            &mut reopened.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyDelete,
                document: reopened_document,
                viewport,
                payload: delete_payload("Core & Shell"),
            },
        )
        .expect_err("old name is gone after reopen");
    assert!(
        format!("{error:?}").contains("assemblydelete.not_found"),
        "old-name delete refusal: {error:?}"
    );
    assert_eq!(
        document_state(&reopened.application, reopened_document),
        before,
        "old-name refusal writes nothing"
    );
    let deleted = reopened
        .application
        .execute(
            &mut reopened.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyDelete,
                document: reopened_document,
                viewport,
                payload: delete_payload("Core Renamed"),
            },
        )
        .expect("ASSEMBLYDELETE by new name after reopen");
    assert_eq!(deleted.diagnostics[0].code, "assembly.deleted");
    assert_eq!(deleted.objects, vec![ObjectId(id.0)]);
    let after = document_state(&reopened.application, reopened_document);
    assert_eq!(
        after.0,
        Revision(before.0 .0 + 1),
        "one revision after reopen"
    );
    assert_eq!(after.1, before.1 - 1);
    assert_eq!(after.2, before.2 - 1);
}

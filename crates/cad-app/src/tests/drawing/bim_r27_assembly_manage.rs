//! Round-27 BIM assembly management: `ASSEMBLYDELETE <name...>` and
//! `ASSEMBLYLIST`, plus the assembly status projection input.
//!
//! The contracts cover:
//! * `ASSEMBLYDELETE` removes the marker TEXT entity and its BIM block together
//!   in one revision and one undo step, leaves every member and every other
//!   entity untouched, answers `assembly.deleted` with the name and entity id,
//!   and one undo restores the exact TEXT row and BIM block (redo removes both
//!   again);
//! * lookup by BIM `name` or `Identity Data/Name` exact (case-sensitive), the
//!   lowest `EntityId` chosen when several assemblies match (named in the
//!   diagnostic), and `assemblydelete.not_found` / `assemblydelete.name` /
//!   `assemblydelete.payload` refusals with zero writes;
//! * `ASSEMBLYLIST` reports rows in ascending `EntityId` order with name,
//!   member count and origin, reports an empty document, accepts the unit and
//!   bare payload forms, refuses other payloads, and never writes or raises a
//!   revision; malformed rows without a name are skipped and counted, missing
//!   counts/origins fall back safely and are counted;
//! * after a delete the same name can be created again (the duplicate check
//!   reads the live BIM table);
//! * a snapshot save/reopen round trip still deletes and lists (no `draw_order`
//!   assertion: reopened snaps hydrate `0` and rebuild display order).
//!
//! Wiring note: the shared registration adds `CommandId::AssemblyDelete` and
//! `CommandId::AssemblyList`, `ArchCommand::AssemblyDelete(AssemblyDeleteInput
//! { name })` and the unit `ArchCommand::AssemblyList`, the crate-root
//! re-export of `AssemblyDeleteInput`, the command table/dispatch entries
//! calling `Application::assembly_delete`/`Application::assembly_list`, the
//! typed `ASSEMBLYDELETE <name...>` and `ASSEMBLYLIST` text parsers, and this
//! test module from `tests/drawing/mod.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{AssemblyDeleteInput, AssemblyInput, LevelInput};
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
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

fn prop_text(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Text(value.into()),
    }
}

fn prop_integer(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Integer(value),
    }
}

fn prop_real(name: &str, value: f64) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Real {
            value,
            ifc_type: None,
            unit: None,
        },
    }
}

fn pset_of(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.into(),
        properties,
    }
}

/// A pre-seeded `assembly` element whose BIM name and `Identity Data/Name`
/// differ, so both lookup checks are exercised independently.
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

fn list_payload() -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::AssemblyList)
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

fn drawing_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn depths_of(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

/// `(revision, entity count, BIM element count)` of one document.
fn document_state(app: &Application, document: DocumentId) -> (Revision, usize, usize) {
    let drawing = &app.workspace.documents[&document].drawing;
    (
        drawing.revision(),
        drawing.entities().count(),
        drawing.bim_elements().len(),
    )
}

/// Fixture rows and their BIM identities:
/// * `WALL` (10): LINE (0,0,0)-(4,0,0), BIM `wall` / `Wall A`, order 10;
/// * `DOOR` (11): LINE (4,2,1)-(8,2,1), BIM `door` / `Door A`, order 20;
/// * `WINDOW` (12): CIRCLE centre (2,4,2) radius 1, BIM `window` / `Window A`;
/// * `PLAIN` (20): LINE without BIM, order 40;
/// * `SEEDED` (60): LINE with a seeded `assembly` (`Seeded BIM Name` /
///   `Identity Data/Name = Seeded Identity Name`), order 50.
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

/// Insert layers `0` / `5` and the fixture rows + BIM identities. `seeded`
/// adds the pre-seeded `assembly` row; `false` leaves the assembly table empty.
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

    /// The same fixture without the seeded `assembly` row, for list flows that
    /// must start from an empty assembly table.
    fn new_empty() -> Self {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        add_fixture(&mut builder, false);
        let (app, session, _) = app_from_builder(builder);
        let mut harness = Self { app, session };
        harness.session.active_layer = LAYER_ASSEMBLY;
        harness
    }

    fn select(&mut self, ids: &[u128]) {
        self.session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
    }

    fn drawing(&self) -> &DrawingDatabase {
        drawing_of(&self.app)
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
            self.depths(),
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

    fn run_list(&mut self, payload: CommandPayload) -> CadResult<CommandOutcome> {
        self.app.execute(
            &mut self.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyList,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload,
            },
        )
    }

    fn list(&mut self) -> CommandOutcome {
        self.run_list(list_payload()).expect("ASSEMBLYLIST")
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

    fn refuse_list(&mut self, payload: CommandPayload, marker: &str) {
        let before = self.state();
        let error = self
            .run_list(payload)
            .expect_err("ASSEMBLYLIST must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(self.state(), before, "list refusal writes nothing");
    }

    fn undo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Undo);
    }

    fn redo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Redo);
    }
}

fn assert_deleted_diagnostic(outcome: &CommandOutcome, name: &str, id: EntityId) {
    assert_eq!(outcome.diagnostics.len(), 1, "one applied diagnostic");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "assembly.deleted");
    assert_eq!(diagnostic.object, Some(ObjectId(id.0)));
    let entity_text = format!("entity {}", id.0);
    for expected in [name, entity_text.as_str()] {
        assert!(
            diagnostic.message.contains(expected),
            "missing {expected:?} in {:?}",
            diagnostic.message
        );
    }
    assert_eq!(
        outcome.objects,
        vec![ObjectId(id.0)],
        "objects reports the deleted marker entity"
    );
}

#[test]
fn assembly_delete_removes_the_marker_text_and_bim_block_with_one_revision_and_one_undo_step() {
    let mut harness = Harness::new();
    let id = harness.create("Tower A");
    let marker_before = harness.drawing().entity(id).cloned().expect("marker TEXT");
    let element_before = harness
        .drawing()
        .bim_element(id)
        .cloned()
        .expect("marker BIM block");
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
    assert_eq!(before.0, Revision(1));
    assert_eq!(before.1.len(), 6);
    assert_eq!(before.2, 5);
    assert_eq!(before.3, (1, 0));

    let outcome = harness.delete("Tower A").expect("ASSEMBLYDELETE");
    assert_deleted_diagnostic(&outcome, "Tower A", id);
    assert!(outcome.changes.is_some(), "one committed change set");

    // Marker TEXT + BIM block removed; every member and every other entity stay.
    assert!(harness.drawing().entity(id).is_none(), "marker TEXT removed");
    assert!(
        harness.drawing().bim_element(id).is_none(),
        "BIM block removed"
    );
    for (entity_id, entity_before) in &members_before {
        assert_eq!(
            harness.drawing().entity(*entity_id),
            entity_before.as_ref(),
            "member {entity_id:?} is untouched"
        );
    }
    assert_eq!(harness.drawing().entities().count(), 5);
    assert_eq!(harness.drawing().bim_elements().len(), 4);
    assert_eq!(
        harness.drawing().revision(),
        Revision(before.0 .0 + 1),
        "one revision"
    );
    assert_eq!(
        harness.depths(),
        (before.3 .0 + 1, 0),
        "one delete undo step on top of the create step"
    );

    // One undo restores the exact TEXT row and its BIM block.
    harness.undo();
    assert_eq!(
        harness.drawing().entity(id),
        Some(&marker_before),
        "undo restores the TEXT row exactly"
    );
    assert_eq!(
        harness.drawing().bim_element(id),
        Some(&element_before),
        "undo restores the BIM block"
    );
    assert_eq!(harness.drawing().entities().count(), 6);
    assert_eq!(harness.drawing().bim_elements().len(), 5);
    assert_eq!(harness.depths(), (before.3 .0, 1));

    // Redo removes both again.
    harness.redo();
    assert!(harness.drawing().entity(id).is_none());
    assert!(harness.drawing().bim_element(id).is_none());
    assert_eq!(harness.drawing().entities().count(), 5);
    assert_eq!(harness.drawing().bim_elements().len(), 4);
    assert_eq!(harness.depths(), (before.3 .0 + 1, 0));
}

#[test]
fn assembly_delete_matches_the_bim_name_and_the_identity_name_case_sensitively() {
    for name in ["Seeded BIM Name", "Seeded Identity Name"] {
        let mut harness = Harness::new();
        let before = harness.state();
        let outcome = harness.delete(name).expect("delete seeded assembly");
        assert_deleted_diagnostic(&outcome, name, EntityId(SEEDED));
        assert!(harness.drawing().entity(EntityId(SEEDED)).is_none());
        assert!(harness.drawing().bim_element(EntityId(SEEDED)).is_none());
        assert_eq!(harness.drawing().entities().count(), before.1.len() - 1);
        assert_eq!(harness.drawing().bim_elements().len(), before.2 - 1);
        assert_eq!(harness.drawing().revision(), Revision(before.0 .0 + 1));
    }
    // Case-sensitive: a different spelling never matches.
    let mut harness = Harness::new();
    let before = harness.state();
    harness.refuse_delete(delete_payload("seeded bim name"), "assemblydelete.not_found");
    assert_eq!(harness.state(), before);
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
    by_bim.psets.push(pset_of(
        "Identity Data",
        vec![prop_text("Name", "Other Identity")],
    ));
    builder.set_entity_bim(EntityId(70), by_bim).unwrap();
    builder
        .insert_entity(line_row(80, p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 2))
        .unwrap();
    let mut by_identity = bim_element("assembly", "Other BIM Name");
    by_identity.psets.push(pset_of(
        "Identity Data",
        vec![prop_text("Name", "Duplicate Name")],
    ));
    builder.set_entity_bim(EntityId(80), by_identity).unwrap();
    let (app, mut session, _) = app_from_builder(builder);
    session.active_layer = LAYER_ASSEMBLY;
    Harness { app, session }
}

#[test]
fn assembly_delete_picks_the_lowest_entity_id_when_several_assemblies_match() {
    let mut harness = duplicate_candidates_harness();
    let before = harness.state();
    let outcome = harness
        .delete("Duplicate Name")
        .expect("delete duplicate assembly");
    assert_deleted_diagnostic(&outcome, "Duplicate Name", EntityId(70));
    let message = &outcome.diagnostics[0].message;
    for expected in ["2 assembly elements matched", "lowest entity id", "70", "80"] {
        assert!(
            message.contains(expected),
            "missing {expected:?} in {message:?}"
        );
    }
    assert!(harness.drawing().entity(EntityId(70)).is_none());
    assert!(harness.drawing().bim_element(EntityId(70)).is_none());
    // The other candidate is untouched.
    assert!(harness.drawing().entity(EntityId(80)).is_some());
    assert!(harness.drawing().bim_element(EntityId(80)).is_some());
    assert_eq!(harness.drawing().entities().count(), before.1.len() - 1);
    assert_eq!(harness.drawing().bim_elements().len(), before.2 - 1);

    // A second delete removes the remaining candidate, now as a single match.
    let second = harness
        .delete("Duplicate Name")
        .expect("delete remaining duplicate");
    assert_deleted_diagnostic(&second, "Duplicate Name", EntityId(80));
    assert!(
        !second.diagnostics[0].message.contains("candidates:"),
        "a single match carries no candidate note: {:?}",
        second.diagnostics[0].message
    );
    assert!(!harness
        .drawing()
        .bim_elements()
        .iter()
        .any(|(_, element)| element.category.as_deref() == Some("assembly")));
}

#[test]
fn assembly_delete_refuses_missing_names_bad_names_and_bad_payloads_without_writing() {
    let mut harness = Harness::new();
    let _ = harness.create("Tower A");
    let before = harness.state();

    // Missing name and a case-different spelling: not found.
    harness.refuse_delete(delete_payload("Missing Assembly"), "assemblydelete.not_found");
    harness.refuse_delete(delete_payload("tower a"), "assemblydelete.not_found");
    // Empty, whitespace-only and over-long names: name refusal.
    for name in [String::new(), "   ".to_string(), "\t\n ".to_string(), "A".repeat(65)] {
        harness.refuse_delete(delete_payload(&name), "assemblydelete.name");
    }
    // Control characters in the declared ranges.
    for name in [
        "Tower\u{0}A",
        "Tower\tA",
        "Tower\nA",
        "Tower\u{1f}A",
        "Tower\u{7f}A",
        "Tower\u{85}A",
        "Tower\u{9f}A",
    ] {
        harness.refuse_delete(delete_payload(name), "assemblydelete.name");
    }
    // Wrong payloads: None, the create payload and an unrelated typed payload.
    harness.refuse_delete(CommandPayload::None, "assemblydelete.payload");
    harness.refuse_delete(assembly_payload("Tower A"), "assemblydelete.payload");
    harness.refuse_delete(
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
        "assemblydelete.payload",
    );
    assert_eq!(harness.state(), before, "every refusal writes nothing");
}

#[test]
fn a_deleted_assembly_name_can_be_created_again() {
    let mut harness = Harness::new();
    let first = harness.create("Tower A");
    // While the marker exists the name is still refused as a duplicate.
    harness.select(&[WALL, DOOR, WINDOW]);
    let error = harness
        .run_assembly("Tower A")
        .expect_err("duplicate before delete");
    assert!(format!("{error:?}").contains("assembly.duplicate"));

    harness.delete("Tower A").expect("delete");
    assert!(harness.drawing().bim_element(first).is_none());
    let second = harness.create("Tower A");
    assert_ne!(second, first, "a new marker entity id");
    assert!(matches!(
        &harness.drawing().entity(second).expect("recreated marker").geometry,
        SemanticGeometry::Text { text, .. } if text == "Tower A"
    ));
    let element = harness
        .drawing()
        .bim_element(second)
        .expect("recreated BIM block");
    assert_eq!(element.category.as_deref(), Some("assembly"));
    assert_eq!(element.name.as_deref(), Some("Tower A"));
    assert_eq!(
        element.pset_text("Assembly Data", "MemberCount"),
        None,
        "MemberCount is an Integer property, not a text one"
    );
    assert_eq!(
        element.pset_value("Assembly Data", "MemberCount"),
        Some(&BimValue::Integer(3))
    );
    assert_eq!(
        element.pset_text("Assembly Data", "Members"),
        Some("10, 11, 12")
    );
}

#[test]
fn assembly_list_reports_rows_read_only_and_accepts_the_empty_forms() {
    let mut harness = Harness::new_empty();
    let before = harness.state();
    let empty = harness.list();
    assert_eq!(empty.diagnostics.len(), 1);
    assert_eq!(empty.diagnostics[0].code, "assembly.listed");
    assert_eq!(empty.diagnostics[0].object, None);
    assert!(
        empty.diagnostics[0].message.contains("no assemblies"),
        "empty report: {:?}",
        empty.diagnostics[0].message
    );
    assert!(empty.changes.is_none());
    assert!(empty.objects.is_empty());
    assert_eq!(harness.state(), before, "ASSEMBLYLIST writes nothing");

    // Two assemblies with different selections and origins.
    let first = harness.create("Tower A");
    harness.select(&[WALL, DOOR]);
    let second = EntityId(harness.run_assembly("Pair").expect("Pair").objects[0].0);
    assert!(first.0 < second.0, "markers take ascending entity ids");
    let before = harness.state();
    assert_eq!(harness.depths(), (2, 0));

    let outcome = harness.list();
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "assembly.listed");
    assert_eq!(diagnostic.object, None);
    let message = &diagnostic.message;
    for expected in [
        "2 assembly(ies)",
        "Tower A (members=3, origin=(4, 2.5, 1))",
        "Pair (members=2, origin=(4, 1, 0.5))",
    ] {
        assert!(
            message.contains(expected),
            "missing {expected:?} in {message:?}"
        );
    }
    assert!(
        message.find("Tower A").unwrap() < message.find("Pair").unwrap(),
        "rows follow ascending EntityId order: {message:?}"
    );
    assert!(outcome.changes.is_none(), "read-only: no change set");
    assert!(outcome.objects.is_empty(), "reports through diagnostics only");
    assert_eq!(
        harness.state(),
        before,
        "list raises no revision and records no undo step"
    );

    // The bare `None` payload form answers the same report and writes nothing.
    let bare = harness
        .run_list(CommandPayload::None)
        .expect("bare ASSEMBLYLIST");
    assert_eq!(bare.diagnostics[0].code, "assembly.listed");
    assert_eq!(harness.state(), before);

    // Any other payload refuses with zero writes.
    harness.refuse_list(assembly_payload("Tower A"), "assemblylist.payload");
    harness.refuse_list(delete_payload("Tower A"), "assemblylist.payload");
    harness.refuse_list(
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
        "assemblylist.payload",
    );
    assert_eq!(harness.state(), before);
}

#[test]
fn assembly_list_skips_nameless_rows_and_uses_safe_defaults_for_missing_counts() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_layers(&mut builder);
    let rows: Vec<(u128, BimElement)> = vec![
        // id 100: complete assembly row.
        (
            100,
            {
                let mut element = bim_element("assembly", "Complete");
                element.psets = vec![
                    pset_of("Identity Data", vec![prop_text("Name", "Complete")]),
                    pset_of(
                        "Assembly Data",
                        vec![
                            prop_integer("MemberCount", 2),
                            prop_text("Members", "10, 11"),
                            prop_real("OriginX", 1.0),
                            prop_real("OriginY", 2.0),
                            prop_real("OriginZ", 3.0),
                        ],
                    ),
                ];
                element
            },
        ),
        // id 110: no MemberCount, Members has 3 decimal ids plus one junk
        // token; no origin -> members=3, origin unknown, safe default counted.
        (
            110,
            {
                let mut element = bim_element("assembly", "");
                element.name = None;
                element.psets = vec![
                    pset_of("Identity Data", vec![prop_text("Name", "Fallback Count")]),
                    pset_of(
                        "Assembly Data",
                        vec![prop_text("Members", "1, 2, 3, x")],
                    ),
                ];
                element
            },
        ),
        // id 120: valid BIM row with no stored name at all (`bim.name` is
        // absent and there is no `Identity Data/Name`) -> skipped and counted.
        (
            120,
            {
                let mut element = bim_element("assembly", "placeholder");
                element.name = None;
                element
            },
        ),
        // id 130: negative MemberCount is not trusted; Members provides 2.
        (
            130,
            {
                let mut element = bim_element("assembly", "Negative Count");
                element.psets = vec![pset_of(
                    "Assembly Data",
                    vec![
                        prop_integer("MemberCount", -5),
                        prop_text("Members", "9, 8"),
                        prop_real("OriginX", 1.0),
                        prop_real("OriginY", 1.0),
                        prop_real("OriginZ", 1.0),
                    ],
                )];
                element
            },
        ),
    ];
    for (id, element) in rows {
        builder
            .insert_entity(line_row(id, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), id as i64))
            .unwrap();
        builder.set_entity_bim(EntityId(id), element).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_layer = LAYER_ASSEMBLY;
    let mut harness = Harness { app, session };
    let before = harness.state();

    let outcome = harness.list();
    let message = &outcome.diagnostics[0].message;
    for expected in [
        "3 assembly(ies)",
        "Complete (members=2, origin=(1, 2, 3))",
        "Fallback Count (members=3, origin=unknown)",
        "Negative Count (members=2, origin=(1, 1, 1))",
        "1 malformed `assembly` BIM row(s) were skipped",
        "2 row(s) used a safe default",
    ] {
        assert!(
            message.contains(expected),
            "missing {expected:?} in {message:?}"
        );
    }
    assert!(outcome.changes.is_none());
    assert!(outcome.objects.is_empty());
    assert_eq!(harness.state(), before, "literal ASSEMBLYLIST writes nothing");
}

#[test]
fn assembly_delete_and_list_work_after_snapshot_and_reopen() {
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
    let outcome = host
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
    let id = EntityId(outcome.objects[0].0);

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("assembly-manage.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let viewport = reopened.viewport_id;
    let command = |id: CommandId, payload: CommandPayload| Command {
        schema_version: 1,
        id,
        document: reopened_document,
        viewport,
        payload,
    };
    {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        assert!(db.entity(id).is_some(), "persisted marker TEXT");
        assert!(db.bim_element(id).is_some(), "persisted assembly BIM block");
    }
    let before_delete = document_state(&reopened.application, reopened_document);

    // ASSEMBLYLIST reads the reopened assembly without writing.
    let listed = reopened
        .application
        .execute(
            &mut reopened.session,
            command(CommandId::AssemblyList, list_payload()),
        )
        .expect("ASSEMBLYLIST after reopen");
    assert_eq!(listed.diagnostics.len(), 1);
    assert_eq!(listed.diagnostics[0].code, "assembly.listed");
    assert!(
        listed.diagnostics[0]
            .message
            .contains("Core & Shell (members=3, origin=(4, 2.5, 1))"),
        "reopened list row: {:?}",
        listed.diagnostics[0].message
    );
    assert!(listed.changes.is_none());
    assert_eq!(
        document_state(&reopened.application, reopened_document),
        before_delete,
        "list after reopen writes nothing"
    );

    // ASSEMBLYDELETE still finds the marker by name after reopen.
    let deleted = reopened
        .application
        .execute(
            &mut reopened.session,
            command(
                CommandId::AssemblyDelete,
                delete_payload("Core & Shell"),
            ),
        )
        .expect("ASSEMBLYDELETE after reopen");
    assert_deleted_diagnostic(&deleted, "Core & Shell", id);
    {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        assert!(db.entity(id).is_none(), "marker TEXT removed after reopen");
        assert!(db.bim_element(id).is_none(), "BIM block removed after reopen");
        for member in [WALL, DOOR, WINDOW] {
            assert!(
                db.entity(EntityId(member)).is_some(),
                "member {member} survives the reopened delete"
            );
        }
    }
    let after_delete = document_state(&reopened.application, reopened_document);
    assert_eq!(
        after_delete.0,
        Revision(before_delete.0 .0 + 1),
        "one revision after reopen"
    );
    assert_eq!(after_delete.1, before_delete.1 - 1);
    assert_eq!(after_delete.2, before_delete.2 - 1);

    // The reopened document now lists no assembly.
    let empty = reopened
        .application
        .execute(
            &mut reopened.session,
            command(CommandId::AssemblyList, list_payload()),
        )
        .expect("ASSEMBLYLIST after delete");
    assert!(
        empty.diagnostics[0].message.contains("no assemblies"),
        "post-delete list: {:?}",
        empty.diagnostics[0].message
    );
}

//! Round-26 BIM assembly grouping: `ASSEMBLY <name...>`.
//!
//! The contracts cover:
//! * one model-space `TEXT` marker (content = assembly name, left/bottom
//!   aligned at the centre of the selected elements' combined 3D bounds,
//!   height `2.5`, zero rotation) on the session active layer with
//!   `draw_order = max model draw_order + 1`;
//! * the native `assembly` BIM element: category/name/source/evidence and the
//!   exact two psets (`Identity Data` and `Assembly Data`, including the
//!   `Integer` member count, the comma-separated `Members` order and the
//!   `Real` origin);
//! * one revision, one undo step that removes the TEXT and its BIM block, and
//!   redo restoring both;
//! * the `assembly.created` diagnostic naming the assembly, member count,
//!   member ids, origin and new entity id;
//! * selection semantics: selection order is the `Members` order, 64 members
//!   are accepted, 65 are refused as `assembly.count`; empty, non-BIM,
//!   mixed, missing, sub-element, block-member and foreign selections are
//!   refused as `assembly.selection` with zero writes;
//! * name rules: 64-character, padded and internal-space names are accepted;
//!   blank, 65-character and control-character names are `assembly.name`;
//!   wrong payloads are `assembly.payload`; duplicate names are refused
//!   case-sensitively as `assembly.duplicate` (checked through both the BIM
//!   `name` and `Identity Data/Name`), while non-assembly elements with the
//!   same name do not block;
//! * geometry with no finite bounds is refused as `assembly.bounds`;
//! * multiple assembly names create distinct markers with successive draw
//!   orders;
//! * a snapshot save/reopen round trip through `HostController` (no
//!   `draw_order` assertion: reopened snaps hydrate `0` and rebuild display order).
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod assembly;` in `app_arch.rs`, adds
//! `CommandId::Assembly`, `ArchCommand::Assembly(AssemblyInput { name })`,
//! the crate-root re-export of `AssemblyInput`, the command table/dispatch
//! entry calling `Application::assembly`, and the `ASSEMBLY <name...>` text
//! parser.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{AssemblyInput, LevelInput};
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use std::sync::Arc;

/// Active layer the marker is expected on (not layer `0`).
const LAYER_ASSEMBLY: LayerId = LayerId(5);
const WALL: u128 = 10;
const DOOR: u128 = 11;
const WINDOW: u128 = 12;
const PLAIN: u128 = 20;
const OPAQUE: u128 = 40;
const SEEDED: u128 = 60;
/// Centre of the combined bounds of `[WALL, DOOR, WINDOW]`:
/// x 0..8, y 0..5, z 0..2.
const ORIGIN: Point3 = Point3 {
    x: 4.0,
    y: 2.5,
    z: 1.0,
};
/// `draw_order` of the last fixture row (`SEEDED`, order 50).
const MAX_FIXTURE_ORDER: i64 = 50;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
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
/// differ, so both duplicate checks are exercised independently.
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

fn run_assembly(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Assembly,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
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

/// Fixture rows and their BIM identities.
///
/// * `WALL` (10): LINE (0,0,0)-(4,0,0), BIM `wall` / `Wall A`, order 10;
/// * `DOOR` (11): LINE (4,2,1)-(8,2,1), BIM `door` / `Door A`, order 20;
/// * `WINDOW` (12): CIRCLE centre (2,4,2) radius 1, BIM `window` / `Window A`,
///   order 30;
/// * `PLAIN` (20): LINE without BIM, order 40;
/// * `OPAQUE` (40): Opaque proxy row with BIM `wall` / `Opaque Wall`, order 45;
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
        row(
            OPAQUE,
            "AcDbProxyEntity",
            SemanticGeometry::Opaque {
                type_key: "AcDbProxyEntity".into(),
                version: 1,
                payload: vec![1, 2, 3],
            },
            45,
        ),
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
        (OPAQUE, bim_element("wall", "Opaque Wall")),
        (SEEDED, seeded_assembly("Seeded Identity Name")),
    ];
    (rows, bims)
}

/// Insert layers `0` / `5` and the fixture rows + BIM identities.
fn add_fixture(builder: &mut DrawingDatabaseBuilder) {
    for (id, name) in [(LayerId(0), "0"), (LAYER_ASSEMBLY, "ASSEMBLY")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    let (rows, bims) = fixture();
    for row in rows {
        builder.insert_entity(row).unwrap();
    }
    for (id, element) in bims {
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
        add_fixture(&mut builder);
        let (app, session, _) = app_from_builder(builder);
        let mut harness = Self { app, session };
        harness.session.active_layer = LAYER_ASSEMBLY;
        harness
    }

    fn select(&mut self, ids: &[u128]) {
        self.session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
    }

    fn select_refs(&mut self, refs: Vec<SelectionRef>) {
        self.session.selection = SelectionSet::from_refs(refs);
    }

    fn run(&mut self, name: &str) -> CadResult<CommandOutcome> {
        run_assembly(&mut self.app, &mut self.session, assembly_payload(name))
    }

    fn refuse(&mut self, payload: CommandPayload, marker: &str) {
        let before = self.state();
        let error = run_assembly(&mut self.app, &mut self.session, payload)
            .expect_err("ASSEMBLY must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(self.state(), before, "refusal writes nothing");
    }

    fn drawing(&self) -> &DrawingDatabase {
        drawing_of(&self.app)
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

    fn depths(&self) -> (usize, usize) {
        depths_of(&self.app)
    }

    fn undo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Undo);
    }

    fn redo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Redo);
    }
}

fn property<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    let set = element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)
        .unwrap_or_else(|| panic!("missing pset `{set}`"));
    &set.properties
        .iter()
        .find(|candidate| candidate.name == name)
        .unwrap_or_else(|| panic!("missing property `{}.{name}`", set.name))
        .value
}

fn assert_text_property(element: &BimElement, set: &str, name: &str, expected: &str) {
    match property(element, set, name) {
        BimValue::Text(value) => assert_eq!(value, expected, "{set}.{name}"),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn assert_integer_property(element: &BimElement, set: &str, name: &str, expected: i64) {
    match property(element, set, name) {
        BimValue::Integer(value) => assert_eq!(*value, expected, "{set}.{name}"),
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn assert_real_property(element: &BimElement, set: &str, name: &str, expected: f64) {
    match property(element, set, name) {
        BimValue::Real { value, .. } => assert_close(*value, expected, &format!("{set}.{name}")),
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

fn assert_text_entity(entity: &DbEntity, expected_text: &str, origin: Point3) {
    assert_eq!(entity.object.type_key, "AcDbText");
    assert_eq!(entity.space, SpaceId::Model);
    match &entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            ..
        } => {
            assert_eq!(text, expected_text, "TEXT content is the assembly name");
            assert_close(position.x, origin.x, "TEXT x");
            assert_close(position.y, origin.y, "TEXT y");
            assert_close(position.z, origin.z, "TEXT z");
            assert_close(*height, 2.5, "TEXT height");
            assert_eq!(*rotation, 0.0, "no rotation");
            assert_eq!(*style, cad_domain::StyleId(0));
            assert!(font.is_none(), "no font override");
            assert_eq!(*h_align, cad_domain::TextAlignH::Left);
            assert_eq!(*v_align, cad_domain::TextAlignV::Bottom);
            assert!(wrap_width.is_none(), "no wrap width");
            assert_eq!(*width_factor, cad_domain::DEFAULT_TEXT_WIDTH_FACTOR);
        }
        other => panic!("expected TEXT geometry, got {other:?}"),
    }
}

fn assert_assembly_element(element: &BimElement, name: &str, members: &[u128], origin: Point3) {
    assert_eq!(element.category.as_deref(), Some("assembly"));
    assert_eq!(
        element.name.as_deref(),
        Some(name),
        "BIM name is the user name"
    );
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);

    let sets: Vec<&str> = element.psets.iter().map(|set| set.name.as_str()).collect();
    assert_eq!(sets, ["Identity Data", "Assembly Data"]);
    let identity: Vec<&str> = element.psets[0]
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(identity, ["Category", "Name", "Title"]);
    let data: Vec<&str> = element.psets[1]
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(
        data,
        [
            "Name",
            "MemberCount",
            "Members",
            "OriginX",
            "OriginY",
            "OriginZ"
        ]
    );

    assert_text_property(element, "Identity Data", "Category", "assembly");
    assert_text_property(element, "Identity Data", "Name", name);
    assert_text_property(element, "Identity Data", "Title", name);

    let member_list = members
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    assert_text_property(element, "Assembly Data", "Name", name);
    assert_integer_property(
        element,
        "Assembly Data",
        "MemberCount",
        members.len() as i64,
    );
    assert_text_property(element, "Assembly Data", "Members", &member_list);
    assert_real_property(element, "Assembly Data", "OriginX", origin.x);
    assert_real_property(element, "Assembly Data", "OriginY", origin.y);
    assert_real_property(element, "Assembly Data", "OriginZ", origin.z);
}

fn assert_created_diagnostic(
    outcome: &CommandOutcome,
    name: &str,
    members: &[u128],
    origin: Point3,
    id: EntityId,
) {
    assert_eq!(outcome.diagnostics.len(), 1, "one applied diagnostic");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "assembly.created");
    assert_eq!(diagnostic.object, Some(ObjectId(id.0)));
    let member_list = members
        .iter()
        .map(|member| member.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let count = format!("{} member(s)", members.len());
    let origin_text = format!("({}, {}, {})", origin.x, origin.y, origin.z);
    let entity_text = format!("entity {}", id.0);
    for expected in [
        name,
        count.as_str(),
        member_list.as_str(),
        origin_text.as_str(),
        entity_text.as_str(),
    ] {
        assert!(
            diagnostic.message.contains(expected),
            "missing {expected:?} in {:?}",
            diagnostic.message
        );
    }
}

#[test]
fn assembly_creates_text_and_bim_psets_with_one_revision_and_one_undo_step() {
    let mut harness = Harness::new();
    harness.select(&[WALL, DOOR, WINDOW]);
    let before = harness.state();
    assert_eq!(before.0, Revision(0));
    assert_eq!(before.1.len(), 6);
    assert_eq!(before.2, 5);
    assert_eq!(before.3, (0, 0));

    let outcome = harness.run("Tower A").expect("ASSEMBLY");
    assert_eq!(outcome.objects.len(), 1, "one marker entity");
    let id = EntityId(outcome.objects[0].0);
    assert!(outcome.changes.is_some(), "one committed change set");
    assert_eq!(harness.drawing().revision(), Revision(1));
    assert_eq!(harness.drawing().entities().count(), 7);
    assert_eq!(harness.drawing().bim_elements().len(), 6);
    assert_eq!(harness.depths(), (1, 0));

    let entity = harness.drawing().entity(id).expect("marker TEXT");
    assert_text_entity(entity, "Tower A", ORIGIN);
    assert_eq!(entity.layer, LAYER_ASSEMBLY, "session active layer");
    assert_eq!(
        entity.draw_order,
        MAX_FIXTURE_ORDER + 1,
        "max model draw_order + 1"
    );

    let element = harness
        .drawing()
        .bim_element(id)
        .expect("marker BIM element");
    assert_assembly_element(element, "Tower A", &[WALL, DOOR, WINDOW], ORIGIN);
    assert_created_diagnostic(&outcome, "Tower A", &[WALL, DOOR, WINDOW], ORIGIN, id);

    // One undo removes the TEXT and its BIM block; the fixture rows survive.
    harness.undo();
    assert!(harness.drawing().entity(id).is_none(), "undo removes TEXT");
    assert!(
        harness.drawing().bim_element(id).is_none(),
        "undo removes the BIM block"
    );
    assert_eq!(harness.drawing().entities().count(), 6);
    assert_eq!(harness.drawing().bim_elements().len(), 5);
    assert_eq!(harness.depths(), (0, 1));
    assert_eq!(
        harness
            .drawing()
            .entities()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        before.1
    );

    // Redo restores the same entity id, geometry, draw order and identity.
    harness.redo();
    let restored = harness.drawing().entity(id).expect("redone marker");
    assert_text_entity(restored, "Tower A", ORIGIN);
    assert_eq!(restored.layer, LAYER_ASSEMBLY);
    assert_eq!(restored.draw_order, MAX_FIXTURE_ORDER + 1);
    let restored_element = harness
        .drawing()
        .bim_element(id)
        .expect("redone BIM element");
    assert_assembly_element(restored_element, "Tower A", &[WALL, DOOR, WINDOW], ORIGIN);
    assert_eq!(harness.drawing().entities().count(), 7);
    assert_eq!(harness.drawing().bim_elements().len(), 6);
    assert_eq!(harness.depths(), (1, 0));
}

#[test]
fn assembly_members_follow_selection_order_and_origin_follows_the_selection() {
    let mut harness = Harness::new();
    harness.select(&[WINDOW, WALL, DOOR]);
    let outcome = harness.run("Selection Order").expect("ASSEMBLY");
    let id = EntityId(outcome.objects[0].0);
    let element = harness.drawing().bim_element(id).expect("marker BIM");
    assert_assembly_element(element, "Selection Order", &[WINDOW, WALL, DOOR], ORIGIN);
    assert_eq!(
        element.pset_text("Assembly Data", "Members"),
        Some("12, 10, 11"),
        "Members follows selection order"
    );

    // A different selection set produces its own bounds centre.
    harness.select(&[DOOR, WINDOW]);
    // door x 4..8 / y 2 / z 1; circle x 1..3 / y 3..5 / z 2;
    // union x 1..8, y 2..5, z 1..2 => centre (4.5, 3.5, 1.5).
    let origin = p(4.5, 3.5, 1.5);
    let second = harness.run("Pair").expect("ASSEMBLY pair");
    let second_id = EntityId(second.objects[0].0);
    assert_ne!(second_id, id);
    assert_text_entity(harness.drawing().entity(second_id).unwrap(), "Pair", origin);
    assert_assembly_element(
        harness.drawing().bim_element(second_id).unwrap(),
        "Pair",
        &[DOOR, WINDOW],
        origin,
    );
}

#[test]
fn assembly_refuses_duplicate_names_case_sensitively_but_allows_other_categories() {
    let mut harness = Harness::new();
    harness.select(&[WALL, DOOR, WINDOW]);
    let first = harness.run("Tower A").expect("first ASSEMBLY");
    let first_id = EntityId(first.objects[0].0);
    let before = harness.state();

    // Same name: refused with zero writes.
    harness.refuse(assembly_payload("Tower A"), "assembly.duplicate");
    assert_eq!(harness.state(), before);

    // Case differs: names are case-sensitive, so this creates a new marker.
    let second = harness.run("tower a").expect("case-different name");
    let second_id = EntityId(second.objects[0].0);
    assert_ne!(second_id, first_id);
    assert_assembly_element(
        harness.drawing().bim_element(second_id).unwrap(),
        "tower a",
        &[WALL, DOOR, WINDOW],
        ORIGIN,
    );
    assert_eq!(
        harness.drawing().entity(second_id).unwrap().draw_order,
        MAX_FIXTURE_ORDER + 2,
        "successive markers take successive draw orders"
    );

    // Same name as a non-assembly element is allowed.
    let third = harness.run("Wall A").expect("non-assembly same name");
    let third_id = EntityId(third.objects[0].0);
    assert_assembly_element(
        harness.drawing().bim_element(third_id).unwrap(),
        "Wall A",
        &[WALL, DOOR, WINDOW],
        ORIGIN,
    );
    assert_eq!(
        harness.drawing().entity(third_id).unwrap().draw_order,
        MAX_FIXTURE_ORDER + 3
    );
}

#[test]
fn assembly_duplicate_check_covers_both_bim_name_and_identity_name() {
    let mut harness = Harness::new();
    harness.select(&[WALL]);
    let before = harness.state();

    harness.refuse(assembly_payload("Seeded BIM Name"), "assembly.duplicate");
    harness.refuse(
        assembly_payload("Seeded Identity Name"),
        "assembly.duplicate",
    );
    assert_eq!(harness.state(), before, "no duplicate refusal writes");

    // An unrelated name is accepted even though a seeded assembly exists.
    let outcome = harness.run("Fresh Assembly").expect("unique name");
    let id = EntityId(outcome.objects[0].0);
    assert_assembly_element(
        harness.drawing().bim_element(id).unwrap(),
        "Fresh Assembly",
        &[WALL],
        // WALL bounds: x 0..4, y 0, z 0 => centre (2, 0, 0).
        p(2.0, 0.0, 0.0),
    );
}

#[test]
fn assembly_refuses_invalid_selections_without_writing() {
    let mut harness = Harness::new();
    let before = harness.state();

    // Empty selection.
    harness.session.selection.clear();
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    // Non-BIM entity.
    harness.select(&[PLAIN]);
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    // Mixed BIM + non-BIM.
    harness.select(&[WALL, PLAIN]);
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    // Missing entity.
    harness.select(&[9999]);
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    // Sub-element reference.
    harness.select_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(WALL),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(1),
        }),
    }]);
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    // Block-member reference.
    harness.select_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(WALL),
        instance: InstancePath(vec![EntityId(99)]),
        sub_element: None,
    }]);
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    // Foreign document reference.
    harness.select_refs(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(WALL),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    harness.refuse(assembly_payload("Tower A"), "assembly.selection");

    assert_eq!(harness.state(), before, "selection refusals write nothing");
}

fn app_with_many_bim(count: usize) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LAYER_ASSEMBLY, "ASSEMBLY")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for index in 0..count {
        let id = 1000 + index as u128;
        let x = index as f64;
        builder
            .insert_entity(line_row(
                id,
                p(x, 0.0, 0.0),
                p(x + 0.5, 1.0, 0.0),
                index as i64 + 1,
            ))
            .unwrap();
        builder
            .set_entity_bim(EntityId(id), bim_element("wall", &format!("Wall {index}")))
            .unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_layer = LAYER_ASSEMBLY;
    (app, session)
}

fn many_refs(count: usize) -> Vec<SelectionRef> {
    (0..count)
        .map(|index| ref_of(1000 + index as u128))
        .collect()
}

#[test]
fn assembly_accepts_64_members_and_refuses_65_without_writing() {
    let (mut app, mut session) = app_with_many_bim(65);
    let before = (
        drawing_of(&app).revision(),
        drawing_of(&app).entities().count(),
        drawing_of(&app).bim_elements().len(),
        depths_of(&app),
    );

    // 65 selected rows: refused as assembly.count, zero writes.
    session.selection = SelectionSet::from_refs(many_refs(65));
    let error = run_assembly(&mut app, &mut session, assembly_payload("Over Cap"))
        .expect_err("65 members must refuse");
    let text = format!("{error:?}");
    assert!(
        text.contains("assembly.count"),
        "expected assembly.count in {text}"
    );
    assert_eq!(
        (
            drawing_of(&app).revision(),
            drawing_of(&app).entities().count(),
            drawing_of(&app).bim_elements().len(),
            depths_of(&app),
        ),
        before,
        "count refusal writes nothing"
    );

    // 64 selected rows: accepted at the inclusive bound.
    session.selection = SelectionSet::from_refs(many_refs(64));
    let outcome =
        run_assembly(&mut app, &mut session, assembly_payload("Max Group")).expect("64 members");
    let id = EntityId(outcome.objects[0].0);
    let members: Vec<u128> = (0..64).map(|index| 1000 + index as u128).collect();
    // Lines i..i+0.5 in x over 0..63 => x 0..63.5, y 0..1, z 0.
    let origin = p(31.75, 0.5, 0.0);
    let element = drawing_of(&app)
        .bim_element(id)
        .expect("64-member BIM element");
    assert_assembly_element(element, "Max Group", &members, origin);
    let members_text = element
        .pset_text("Assembly Data", "Members")
        .expect("Members text");
    assert!(
        members_text.len() < 4096,
        "Members fits the BIM string budget"
    );
    assert_eq!(
        members_text.split(", ").count(),
        64,
        "64 decimal ids, no chunking"
    );
    assert_eq!(drawing_of(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(drawing_of(&app).entities().count(), before.1 + 1);
    assert_eq!(drawing_of(&app).bim_elements().len(), before.2 + 1);
}

#[test]
fn assembly_accepts_spaced_padded_and_punctuated_names_and_refuses_invalid_ones() {
    let mut harness = Harness::new();
    harness.select(&[WALL, DOOR]);

    // 64 characters is accepted; surrounding whitespace is trimmed.
    let name64 = format!("{} {}", "A".repeat(31), "B".repeat(32));
    assert_eq!(name64.chars().count(), 64);
    let padded = format!("  {name64}  ");
    let outcome = harness.run(&padded).expect("64-char padded name");
    let id = EntityId(outcome.objects[0].0);
    assert_text_entity(
        harness.drawing().entity(id).unwrap(),
        &name64,
        p(4.0, 1.0, 0.5),
    );
    assert_assembly_element(
        harness.drawing().bim_element(id).unwrap(),
        &name64,
        &[WALL, DOOR],
        p(4.0, 1.0, 0.5),
    );

    // Internal spaces and punctuation are kept verbatim.
    let spaced = harness.run("Curtain Wall Assembly").expect("spaced name");
    let spaced_id = EntityId(spaced.objects[0].0);
    assert_text_entity(
        harness.drawing().entity(spaced_id).unwrap(),
        "Curtain Wall Assembly",
        p(4.0, 1.0, 0.5),
    );
    let punctuated = harness.run("ASM-1.2/A_9:#").expect("punctuated name");
    let punctuated_id = EntityId(punctuated.objects[0].0);
    assert_text_entity(
        harness.drawing().entity(punctuated_id).unwrap(),
        "ASM-1.2/A_9:#",
        p(4.0, 1.0, 0.5),
    );

    // Refusals: blank, 65 characters, control characters and wrong payloads.
    let long = "A".repeat(65);
    let padded_long = format!(" {long} ");
    let before = harness.state();
    let invalid_names = [
        String::new(),
        "   ".to_string(),
        "\t\n ".to_string(),
        long,
        padded_long,
        "Tower\u{0}A".to_string(),
        "Tower\tA".to_string(),
        "Tower\nA".to_string(),
        "Tower\u{1f}A".to_string(),
        "Tower\u{7f}A".to_string(),
        "Tower\u{85}A".to_string(),
        "Tower\u{9f}A".to_string(),
    ];
    for name in invalid_names {
        harness.refuse(assembly_payload(&name), "assembly.name");
    }
    harness.refuse(CommandPayload::None, "assembly.payload");
    harness.refuse(
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
        "assembly.payload",
    );
    assert_eq!(harness.state(), before, "invalid inputs write nothing");
}

#[test]
fn assembly_refuses_selections_without_finite_bounds() {
    let mut harness = Harness::new();
    harness.select(&[OPAQUE]);
    let before = harness.state();
    harness.refuse(assembly_payload("Opaque Group"), "assembly.bounds");
    assert_eq!(harness.state(), before);

    // A valid row mixed with the unbounded row is still refused, zero writes.
    harness.select(&[WALL, OPAQUE]);
    harness.refuse(assembly_payload("Mixed Bounds"), "assembly.bounds");
    assert_eq!(harness.state(), before);
}

#[test]
fn assembly_round_trips_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_fixture(&mut builder);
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
            Some("assembly.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        let element = db.bim_element(id).expect("persisted assembly identity");
        assert_assembly_element(element, "Core & Shell", &[WALL, DOOR, WINDOW], ORIGIN);
        let entity = db.entity(id).expect("persisted assembly marker");
        assert_text_entity(entity, "Core & Shell", ORIGIN);
        assert_eq!(entity.layer, LAYER_ASSEMBLY);
    }

    // The reopened document still enforces duplicate names and can create a
    // new distinct assembly.
    reopened.session.active_layer = LAYER_ASSEMBLY;
    reopened.session.selection =
        SelectionSet::from_refs([WALL, DOOR, WINDOW].into_iter().map(ref_of));
    let before = document_state(&reopened.application, reopened_document);
    let viewport = reopened.viewport_id;
    let command = |payload: CommandPayload| Command {
        schema_version: 1,
        id: CommandId::Assembly,
        document: reopened_document,
        viewport,
        payload,
    };
    let error = reopened
        .application
        .execute(
            &mut reopened.session,
            command(assembly_payload("Core & Shell")),
        )
        .expect_err("duplicate after reopen");
    assert!(
        format!("{error:?}").contains("assembly.duplicate"),
        "duplicate after reopen: {error:?}"
    );
    assert_eq!(
        document_state(&reopened.application, reopened_document),
        before,
        "duplicate refusal after reopen writes nothing"
    );

    let second = reopened
        .application
        .execute(
            &mut reopened.session,
            command(assembly_payload("Core & Shell 2")),
        )
        .expect("new assembly after reopen");
    let second_id = EntityId(second.objects[0].0);
    assert_ne!(second_id, id);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    assert_assembly_element(
        db.bim_element(second_id).expect("second assembly identity"),
        "Core & Shell 2",
        &[WALL, DOOR, WINDOW],
        ORIGIN,
    );
    assert_text_entity(
        db.entity(second_id).expect("second assembly marker"),
        "Core & Shell 2",
        ORIGIN,
    );
}

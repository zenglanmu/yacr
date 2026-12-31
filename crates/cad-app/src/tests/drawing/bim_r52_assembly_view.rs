//! Round-52 BIM assembly views: `ASSEMBLYVIEW <assembly-name...>`.
//!
//! The contracts cover:
//! * one named-view row in `tables/views.json` (one revision, one undo step that
//!   removes the view and redo that restores it) named after the assembly;
//! * the hidden snapshot is every top-level model-space entity that is not a
//!   member (the assembly marker, other BIM rows, lines, text, other assembly
//!   markers), sorted by id; members stay visible, paper-space rows and block
//!   members are never hidden;
//! * the view captures the current viewport's camera, 2D/3D mode, work plane,
//!   plan view range and the session active space exactly like `VIEW SAVE`;
//! * `session.hidden_entities`, selection, active space and the viewport are
//!   untouched by the command, its undo and its redo;
//! * the view table compares names case-insensitively, so an existing view with
//!   the same name is refused as `assemblyview.duplicate` with zero writes and
//!   never overwritten;
//! * one `assemblyview.created` diagnostic names the assembly/view, marker
//!   entity, member count, member ids and hidden count; `objects` is empty and
//!   `changes` is `None` like `VIEW SAVE`;
//! * lookup refusals: `assemblyview.not_found`, `assemblyview.ambiguous`
//!   (several matching markers, never a silent pick);
//! * member refusals (`assemblyview.members`, zero writes): absent/empty
//!   `Assembly Data/Members`, a non-decimal or empty token, a missing entity, a
//!   paper-space entity, a block member (even with `space == Model`);
//! * name rules: empty, blank, 65 characters and C0/C1 control characters are
//!   `assemblyview.name`; 64 characters are accepted; a wrong payload is
//!   `assemblyview.payload`; Viewer is `PermissionDenied`;
//! * per-assembly member sets produce different hidden snapshots; an assembly
//!   whose member list covers every top-level model-space entity (marker
//!   included) stores `hidden: Some([])`;
//! * a snapshot save/reopen round trip through `HostController` keeps the view
//!   name and hidden snapshot.
//!
//! Wiring note: the registry change declares `mod assembly_view;` in
//! `app_arch.rs`, adds `CommandId::AssemblyView`,
//! `ArchCommand::AssemblyView(AssemblyViewInput { name })` and the
//! `AssemblyViewInput` re-export (defined in
//! `command_payload/payload_extra/assembly_view.rs`), routes the command to
//! `Application::assembly_view`, adds the typed `ASSEMBLYVIEW <name...>` parser
//! in `cad-ui-core`, and declares this module from `tests/drawing/mod.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::AssemblyViewInput;
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, BlockDefinition,
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout,
};
use cad_domain::{BlockId, EntityId, LayoutId, NamedView, SpaceId, ViewRange};
use std::sync::Arc;

const LAYER_ASSEMBLY: LayerId = LayerId(5);
const WALL: u128 = 10;
const DOOR: u128 = 11;
const WINDOW: u128 = 12;
const PLAIN: u128 = 20;
const PAPER: u128 = 30;
const BLOCK_MEMBER: u128 = 31;
/// Listed by the block definition but carrying `space == Model`, so the
/// top-level rule must exclude it through block membership alone.
const BLOCK_MODEL_MEMBER: u128 = 32;
const TOWER_MARKER: u128 = 40;
const PAIR_MARKER: u128 = 41;
const PAPER_LAYOUT: LayoutId = LayoutId(1);
const BLOCK: BlockId = BlockId(3);

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn row(
    id: u128,
    type_key: &str,
    geometry: SemanticGeometry,
    order: i64,
    space: SpaceId,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: order,
    }
}

fn line_row(id: u128, start: Point3, end: Point3, order: i64) -> DbEntity {
    row(
        id,
        "AcDbLine",
        SemanticGeometry::Line { start, end },
        order,
        SpaceId::Model,
    )
}

fn text_geometry(text: &str) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: text.to_string(),
        position: p(0.0, 0.0, 0.0),
        style: cad_domain::StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Left,
        v_align: cad_domain::TextAlignV::Bottom,
        wrap_width: None,
        width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    }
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

fn text_property(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Text(value.into()),
    }
}

fn pset(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.into(),
        properties,
    }
}

/// A stored `assembly` marker element with `Identity Data` and an
/// `Assembly Data` pset; `members = None` omits the `Members` property.
fn assembly_marker_element(name: &str, members: Option<&str>) -> BimElement {
    let mut data = vec![text_property("Name", name)];
    if let Some(members) = members {
        data.push(BimProperty {
            name: "MemberCount".into(),
            value: BimValue::Integer(1),
        });
        data.push(text_property("Members", members));
    }
    let mut element = bim_element("assembly", name);
    element.psets.push(pset(
        "Identity Data",
        vec![
            text_property("Category", "assembly"),
            text_property("Name", name),
            text_property("Title", name),
        ],
    ));
    element.psets.push(pset("Assembly Data", data));
    element
}

/// Layers `0`/`5`, paper layout 1, block 3 (members 31 and 32) and the fixture
/// rows:
///
/// * `WALL` (10): model LINE, BIM `wall` / `Wall A`;
/// * `DOOR` (11): model LINE, BIM `door` / `Door A`;
/// * `WINDOW` (12): model CIRCLE, BIM `window` / `Window A`;
/// * `PLAIN` (20): model LINE without BIM;
/// * `PAPER` (30): paper-space LINE (layout 1);
/// * `BLOCK_MEMBER` (31): `Block(3)` LINE listed by block 3;
/// * `BLOCK_MODEL_MEMBER` (32): `Model` LINE listed by block 3.
fn add_common(builder: &mut DrawingDatabaseBuilder) {
    for (id, name) in [(LayerId(0), "0"), (LAYER_ASSEMBLY, "ASSEMBLY")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_layout(Layout {
            id: PAPER_LAYOUT,
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BLOCK,
            entities: vec![EntityId(BLOCK_MEMBER), EntityId(BLOCK_MODEL_MEMBER)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(line_row(WALL, p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 10))
        .unwrap();
    builder
        .insert_entity(line_row(DOOR, p(4.0, 2.0, 1.0), p(8.0, 2.0, 1.0), 20))
        .unwrap();
    builder
        .insert_entity(row(
            WINDOW,
            "AcDbCircle",
            SemanticGeometry::Circle {
                center: p(2.0, 4.0, 2.0),
                normal: p(0.0, 0.0, 1.0),
                radius: 1.0,
            },
            30,
            SpaceId::Model,
        ))
        .unwrap();
    builder
        .insert_entity(line_row(PLAIN, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 40))
        .unwrap();
    builder
        .insert_entity(row(
            PAPER,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            50,
            SpaceId::Paper(PAPER_LAYOUT),
        ))
        .unwrap();
    builder
        .insert_entity(row(
            BLOCK_MEMBER,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            60,
            SpaceId::Block(BLOCK),
        ))
        .unwrap();
    builder
        .insert_entity(line_row(
            BLOCK_MODEL_MEMBER,
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            65,
        ))
        .unwrap();
    for (id, category, name) in [
        (WALL, "wall", "Wall A"),
        (DOOR, "door", "Door A"),
        (WINDOW, "window", "Window A"),
    ] {
        builder
            .set_entity_bim(EntityId(id), bim_element(category, name))
            .unwrap();
    }
}

fn add_marker(
    builder: &mut DrawingDatabaseBuilder,
    id: u128,
    name: &str,
    members: Option<&str>,
    order: i64,
) {
    builder
        .insert_entity(row(
            id,
            "AcDbText",
            text_geometry(name),
            order,
            SpaceId::Model,
        ))
        .unwrap();
    builder
        .set_entity_bim(EntityId(id), assembly_marker_element(name, members))
        .unwrap();
}

/// `Tower A` (members 10, 11) and `Pair` (members 11, 12).
fn add_fixture(builder: &mut DrawingDatabaseBuilder) {
    add_common(builder);
    add_marker(builder, TOWER_MARKER, "Tower A", Some("10, 11"), 70);
    add_marker(builder, PAIR_MARKER, "Pair", Some("11, 12"), 80);
}

fn fixture_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_fixture(&mut builder);
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

/// The common fixture plus one marker `name` whose `Members` text is
/// `members`; used for malformed-member and name tests.
fn single_marker_app(name: &str, members: Option<&str>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_common(&mut builder);
    add_marker(&mut builder, TOWER_MARKER, name, members, 70);
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn all_members_app() -> (Application, SessionState) {
    single_marker_app("All", Some("10, 11, 12, 20, 40"))
}

fn ambiguous_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    add_common(&mut builder);
    add_marker(&mut builder, TOWER_MARKER, "Dup", Some("10"), 70);
    add_marker(&mut builder, PAIR_MARKER, "Dup", Some("10"), 80);
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn payload(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::AssemblyView(AssemblyViewInput {
        name: name.to_string(),
    }))
}

fn run_command(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::AssemblyView,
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

fn named_view<'a>(app: &'a Application, name: &str) -> Option<&'a NamedView> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve(name)
}

#[derive(Debug, PartialEq)]
struct State {
    revision: Revision,
    entities: usize,
    bims: usize,
    views: usize,
    undo: usize,
    redo: usize,
    selection: Vec<SelectionRef>,
    hidden: Vec<SelectionRef>,
    active_space: SpaceId,
    viewport: ViewSnapshot,
}

struct Harness {
    app: Application,
    session: SessionState,
}

impl Harness {
    fn new() -> Self {
        let (app, session) = fixture_app();
        Self { app, session }
    }

    fn viewport(&self) -> &Viewport {
        &self.app.workspace.viewports[&ViewportId(1)]
    }

    fn state(&self) -> State {
        let drawing = &self.app.workspace.documents[&DocumentId(1)].drawing;
        let (undo, redo) = self
            .app
            .history
            .get(&DocumentId(1))
            .map(|history| (history.undo_depth(), history.redo_depth()))
            .unwrap_or((0, 0));
        State {
            revision: drawing.revision(),
            entities: drawing.entities().count(),
            bims: drawing.bim_elements().len(),
            views: drawing.named_views().len(),
            undo,
            redo,
            selection: self.session.selection.refs().to_vec(),
            hidden: self.session.hidden_entities.refs().to_vec(),
            active_space: self.session.active_space.clone(),
            viewport: ViewSnapshot::capture(self.viewport()),
        }
    }

    fn run_name(&mut self, name: &str) -> CadResult<CommandOutcome> {
        run_command(&mut self.app, &mut self.session, payload(name))
    }

    fn undo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Undo);
    }

    fn redo(&mut self) {
        step(&mut self.app, &mut self.session, CommandId::Redo);
    }

    fn view_save(&mut self, name: &str) {
        self.app
            .execute(
                &mut self.session,
                Command {
                    schema_version: 1,
                    id: CommandId::View,
                    document: DocumentId(1),
                    viewport: ViewportId(1),
                    payload: CommandPayload::View(ViewCommand::Save(name.into())),
                },
            )
            .expect("VIEW SAVE");
    }
}

fn assert_view_refused(h: &mut Harness, name: &str, marker: &str) {
    let before = h.state();
    let error = h.run_name(name).expect_err("ASSEMBLYVIEW must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(h.state(), before, "a refusal writes nothing");
}

fn assert_payload_refused(h: &mut Harness, bad: CommandPayload, marker: &str) {
    let before = h.state();
    let error = run_command(&mut h.app, &mut h.session, bad).expect_err("ASSEMBLYVIEW must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(h.state(), before, "a refusal writes nothing");
}

#[test]
fn assembly_view_creates_member_only_view_with_one_revision_and_session_untouched() {
    let mut h = Harness::new();
    let range = ViewRange {
        top: 20.0,
        cut: 10.0,
        bottom: 0.0,
        depth: -5.0,
        crop: None,
    };
    {
        let viewport = h
            .app
            .workspace
            .viewports
            .get_mut(&ViewportId(1))
            .expect("viewport");
        viewport.view_range = Some(range);
        let saved = viewport.view_mode.saved_2d_camera();
        viewport.view_mode = ViewMode2d3d::ThreeD { saved_2d: saved };
    }
    h.session.active_space = SpaceId::Paper(PAPER_LAYOUT);
    h.session.selection = SelectionSet::from_refs([ref_of(WALL), ref_of(DOOR), ref_of(WINDOW)]);
    let hidden_ref = ref_of(PLAIN);
    assert!(h.session.hidden_entities.insert(hidden_ref.clone()));
    let before = h.state();
    // Top-level model-space entities: 10, 11, 12, 20, 40, 41. The paper row
    // (30) and both block members (31, 32) are not top-level model rows.
    let expected_hidden = vec![
        EntityId(WINDOW),
        EntityId(PLAIN),
        EntityId(TOWER_MARKER),
        EntityId(PAIR_MARKER),
    ];
    let expected_view = {
        let snapshot = ViewSnapshot::capture(h.viewport());
        crate::view_persist::named_view_from_snapshot(
            "Tower A".to_string(),
            &snapshot,
            before.active_space.clone(),
            Some(range),
            Some(expected_hidden.clone()),
        )
    };

    let outcome = h.run_name("Tower A").expect("ASSEMBLYVIEW");
    assert!(outcome.objects.is_empty(), "VIEW SAVE-style empty objects");
    assert!(outcome.changes.is_none(), "VIEW SAVE-style no change set");
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "assemblyview.created");
    for expected in [
        "Tower A",
        "2 member(s)",
        "4 hidden",
        "10, 11",
        "marker entity 40",
    ] {
        assert!(
            diagnostic.message.contains(expected),
            "missing {expected:?} in {:?}",
            diagnostic.message
        );
    }

    let after = h.state();
    assert_eq!(
        after.revision,
        Revision(before.revision.0 + 1),
        "one revision"
    );
    assert_eq!(after.entities, before.entities, "no entity is written");
    assert_eq!(after.bims, before.bims, "no BIM row is written");
    assert_eq!(after.views, 1, "the named view is added to the table");
    assert_eq!((after.undo, after.redo), (1, 0), "one undo step");
    assert_eq!(after.hidden, before.hidden, "session hidden set unchanged");
    assert_eq!(after.selection, before.selection, "selection unchanged");
    assert_eq!(
        after.active_space, before.active_space,
        "active space unchanged"
    );
    assert_eq!(after.viewport, before.viewport, "viewport unchanged");

    let view = named_view(&h.app, "Tower A").expect("saved view");
    assert_eq!(view, &expected_view);
    assert_eq!(view.name, "Tower A");
    assert!(view.is_3d, "3D mode is captured");
    assert_eq!(view.view_range, Some(range));
    assert_eq!(view.space, SpaceId::Paper(PAPER_LAYOUT));
    assert_eq!(view.hidden, Some(expected_hidden.clone()));
    let hidden = view.hidden.as_ref().expect("hidden snapshot");
    assert!(hidden.contains(&EntityId(TOWER_MARKER)), "marker is hidden");
    assert!(
        hidden.contains(&EntityId(PLAIN)),
        "non-BIM model row is hidden"
    );
    for member in [WALL, DOOR] {
        assert!(
            !hidden.contains(&EntityId(member)),
            "member {member} stays visible"
        );
    }
    for excluded in [PAPER, BLOCK_MEMBER, BLOCK_MODEL_MEMBER] {
        assert!(
            !hidden.contains(&EntityId(excluded)),
            "non-top-level row {excluded} is never hidden"
        );
    }

    // One undo removes the view; redo restores the exact same row. Neither
    // touches the session hidden set, selection or viewport.
    let saved_view = view.clone();
    h.undo();
    assert!(named_view(&h.app, "Tower A").is_none(), "undo removes view");
    assert_eq!(h.state().views, 0);
    assert_eq!((h.state().undo, h.state().redo), (0, 1));
    assert_eq!(h.state().hidden, before.hidden);
    assert_eq!(h.state().selection, before.selection);

    h.redo();
    assert_eq!(
        named_view(&h.app, "Tower A"),
        Some(&saved_view),
        "redo restores the same view row"
    );
    assert_eq!(h.state().views, 1);
    assert_eq!((h.state().undo, h.state().redo), (1, 0));
    assert_eq!(h.state().hidden, before.hidden);
    assert_eq!(h.state().selection, before.selection);
}

#[test]
fn assembly_view_refuses_duplicate_view_names_without_overwriting() {
    // A view saved by VIEW SAVE occupies the name before ASSEMBLYVIEW runs.
    let mut h = Harness::new();
    h.view_save("Tower A");
    let existing = named_view(&h.app, "Tower A")
        .expect("VIEW SAVE row")
        .clone();
    assert_eq!(existing.hidden, Some(Vec::new()));
    assert_view_refused(&mut h, "Tower A", "assemblyview.duplicate");
    assert_eq!(
        named_view(&h.app, "Tower A"),
        Some(&existing),
        "the existing view is not overwritten"
    );

    // The table compares names case-insensitively.
    let mut h = Harness::new();
    h.view_save("tower a");
    let existing = named_view(&h.app, "tower a")
        .expect("VIEW SAVE row")
        .clone();
    assert_view_refused(&mut h, "Tower A", "assemblyview.duplicate");
    assert_eq!(
        named_view(&h.app, "tower a"),
        Some(&existing),
        "case-insensitive collision keeps the original row"
    );

    // A view created by ASSEMBLYVIEW blocks a second creation of the same name.
    let mut h = Harness::new();
    h.run_name("Tower A").expect("first ASSEMBLYVIEW");
    let created = named_view(&h.app, "Tower A").expect("created row").clone();
    assert_view_refused(&mut h, "Tower A", "assemblyview.duplicate");
    assert_eq!(named_view(&h.app, "Tower A"), Some(&created));
}

#[test]
fn assembly_view_refuses_missing_and_ambiguous_markers_with_zero_writes() {
    let mut h = Harness::new();
    assert_view_refused(&mut h, "Missing Assembly", "assemblyview.not_found");
    assert_eq!(h.state().views, 0);

    let (mut app, mut session) = ambiguous_app();
    let before = (
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .named_views()
            .len(),
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
    );
    let error = run_command(&mut app, &mut session, payload("Dup")).expect_err("ambiguous");
    let text = format!("{error:?}");
    assert!(text.contains("assemblyview.ambiguous"), "{text}");
    assert!(
        text.contains("40") && text.contains("41"),
        "candidate ids: {text}"
    );
    assert_eq!(
        (
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .named_views()
                .len(),
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entities()
                .count(),
            app.history
                .get(&DocumentId(1))
                .map(|history| history.undo_depth())
                .unwrap_or(0),
        ),
        before,
        "ambiguous refusal writes nothing"
    );
}

#[test]
fn assembly_view_refuses_malformed_and_non_top_level_members_with_zero_writes() {
    // (Members property, what is wrong)
    let cases: [(Option<&str>, &str); 10] = [
        (None, "absent Members property"),
        (Some(""), "empty Members list"),
        (Some("   "), "blank Members list"),
        (Some("10, x"), "non-decimal token"),
        (Some("10 11"), "missing comma"),
        (Some("10, "), "trailing empty token"),
        (Some("9999"), "missing member entity"),
        (Some("30"), "paper-space member"),
        (Some("31"), "Block-space member"),
        (Some("32"), "Model row that is a block member"),
    ];
    for (members, label) in cases {
        let (mut app, mut session) = single_marker_app("Broken", members);
        let before = (
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .named_views()
                .len(),
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entities()
                .count(),
            app.history
                .get(&DocumentId(1))
                .map(|history| history.undo_depth())
                .unwrap_or(0),
        );
        let error = run_command(&mut app, &mut session, payload("Broken"))
            .expect_err("malformed members must refuse");
        let text = format!("{error:?}");
        assert!(
            text.contains("assemblyview.members"),
            "{label}: expected assemblyview.members in {text}"
        );
        assert_eq!(
            (
                app.workspace.documents[&DocumentId(1)].drawing.revision(),
                app.workspace.documents[&DocumentId(1)]
                    .drawing
                    .named_views()
                    .len(),
                app.workspace.documents[&DocumentId(1)]
                    .drawing
                    .entities()
                    .count(),
                app.history
                    .get(&DocumentId(1))
                    .map(|history| history.undo_depth())
                    .unwrap_or(0),
            ),
            before,
            "{label}: zero writes"
        );
    }
}

#[test]
fn assembly_view_validates_names_and_payloads_with_zero_writes() {
    let mut h = Harness::new();
    let long = "A".repeat(65);
    let control_c0 = "Tower\nA";
    let control_c1 = "Tower\u{85}A";
    for bad in ["", "   ", long.as_str(), control_c0, control_c1] {
        assert_view_refused(&mut h, bad, "assemblyview.name");
    }
    assert_payload_refused(&mut h, CommandPayload::None, "assemblyview.payload");
    assert_payload_refused(
        &mut h,
        CommandPayload::View(ViewCommand::List),
        "assemblyview.payload",
    );

    // 64 characters are accepted and become the view name.
    let name = "B".repeat(64);
    let (mut app, mut session) = single_marker_app(&name, Some("10"));
    let outcome = run_command(&mut app, &mut session, payload(&name)).expect("64-character name");
    assert_eq!(outcome.diagnostics[0].code, "assemblyview.created");
    let view = app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve(&name)
        .expect("view named after the assembly");
    assert_eq!(view.name, name);
}

#[test]
fn assembly_view_is_work_only_and_a_viewer_is_permission_denied() {
    let mut h = Harness::new();
    let before = h.state();
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    let error = h
        .app
        .execute(
            &mut viewer,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyView,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: payload("Tower A"),
            },
        )
        .expect_err("a Viewer must not write a named view");
    assert!(
        matches!(error, CadError::PermissionDenied),
        "expected PermissionDenied, got {error:?}"
    );
    assert_eq!(h.state(), before, "the work document is untouched");
    assert!(named_view(&h.app, "Tower A").is_none());
    assert!(viewer.hidden_entities.is_empty());
}

#[test]
fn assembly_views_use_each_assemblys_own_members_and_list_both_rows() {
    let mut h = Harness::new();
    h.run_name("Tower A").expect("Tower A view");
    h.run_name("Pair").expect("Pair view");
    let tower = named_view(&h.app, "Tower A").expect("Tower A");
    assert_eq!(
        tower.hidden,
        Some(vec![
            EntityId(WINDOW),
            EntityId(PLAIN),
            EntityId(TOWER_MARKER),
            EntityId(PAIR_MARKER),
        ])
    );
    let pair = named_view(&h.app, "Pair").expect("Pair");
    assert_eq!(
        pair.hidden,
        Some(vec![
            EntityId(WALL),
            EntityId(PLAIN),
            EntityId(TOWER_MARKER),
            EntityId(PAIR_MARKER),
        ])
    );
    assert_ne!(tower.hidden, pair.hidden, "different member sets");
    for member in [DOOR, WINDOW] {
        assert!(!pair.hidden.as_ref().unwrap().contains(&EntityId(member)));
    }
    assert!(!tower.hidden.as_ref().unwrap().contains(&EntityId(WALL)));
    assert!(!tower.hidden.as_ref().unwrap().contains(&EntityId(DOOR)));
    assert_eq!(h.state().views, 2);
    assert_eq!(h.state().undo, 2, "each view is its own undo step");
    let names: Vec<&str> = h.app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .views()
        .map(|view| view.name.as_str())
        .collect();
    assert_eq!(names, ["Tower A", "Pair"]);
}

#[test]
fn assembly_view_stores_an_empty_hidden_snapshot_when_members_cover_all_model_rows() {
    let (mut app, mut session) = all_members_app();
    let outcome = run_command(&mut app, &mut session, payload("All")).expect("ASSEMBLYVIEW All");
    assert_eq!(outcome.diagnostics[0].code, "assemblyview.created");
    let view = app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("All")
        .expect("All view");
    assert_eq!(
        view.hidden,
        Some(Vec::new()),
        "Some([]) is a real capture; None would leave visibility untouched"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(1), "one revision");
    assert_eq!(drawing.named_views().len(), 1);
}

#[test]
fn assembly_view_round_trips_through_snapshot_and_reopen() {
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
    let range = ViewRange {
        top: 12.0,
        cut: 6.0,
        bottom: 0.0,
        depth: -3.0,
        crop: None,
    };
    host.application
        .workspace
        .viewports
        .get_mut(&host.viewport_id)
        .expect("host viewport")
        .view_range = Some(range);
    host.session.active_space = SpaceId::Paper(PAPER_LAYOUT);
    let outcome = host
        .application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyView,
                document,
                viewport: host.viewport_id,
                payload: payload("Tower A"),
            },
        )
        .expect("ASSEMBLYVIEW before save");
    assert_eq!(outcome.diagnostics[0].code, "assemblyview.created");
    let before_view = host.application.workspace.documents[&document]
        .drawing
        .named_views()
        .resolve("Tower A")
        .expect("saved view")
        .clone();
    assert_eq!(
        before_view.hidden,
        Some(vec![
            EntityId(WINDOW),
            EntityId(PLAIN),
            EntityId(TOWER_MARKER),
            EntityId(PAIR_MARKER),
        ])
    );

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("assemblyview.ymodel".into()),
        )
        .expect("install");
    let db = &reopened.application.workspace.documents[&reopened.document_id].drawing;
    let restored = db
        .named_views()
        .resolve("Tower A")
        .expect("view survives save/reopen");
    assert_eq!(
        restored, &before_view,
        "name, camera, mode, space, view range and hidden snapshot survive"
    );
    assert_eq!(restored.name, "Tower A");
    assert_eq!(restored.view_range, Some(range));
    assert_eq!(restored.space, SpaceId::Paper(PAPER_LAYOUT));
    assert_eq!(
        restored.hidden,
        Some(vec![
            EntityId(WINDOW),
            EntityId(PLAIN),
            EntityId(TOWER_MARKER),
            EntityId(PAIR_MARKER),
        ])
    );

    // The reopened document still resolves the same assembly and refuses a
    // duplicate view name without overwriting the persisted row.
    let before = db.named_views().len();
    let error = reopened
        .application
        .execute(
            &mut reopened.session,
            Command {
                schema_version: 1,
                id: CommandId::AssemblyView,
                document: reopened.document_id,
                viewport: reopened.viewport_id,
                payload: payload("Tower A"),
            },
        )
        .expect_err("duplicate after reopen");
    assert!(
        format!("{error:?}").contains("assemblyview.duplicate"),
        "duplicate after reopen: {error:?}"
    );
    let db = &reopened.application.workspace.documents[&reopened.document_id].drawing;
    assert_eq!(db.named_views().len(), before);
    assert_eq!(db.named_views().resolve("Tower A"), Some(&before_view));
}

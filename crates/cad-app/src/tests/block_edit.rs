//! `BEDIT` / `-BEDIT` / `BCLOSE` / `BSAVE` / `BSAVEAS` contracts: the bounded
//! block-definition editor.
//!
//! Every test asserts the **actual database effect** (the model-space working
//! copies, the block row/member rows rewritten by `BCLOSE SAVE` / `BSAVE`, the
//! newly created block definition of `BSAVEAS`, the untouched definition after
//! `DISCARD`), exactly one transaction / one undo step per write, and that
//! every named refusal writes nothing. The block table stays the single
//! authority throughout; the definition is addressed by name from its stored
//! metadata.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder,
    DynamicBlockParameter, DynamicBlockParameterValue, DynamicBlockState, DynamicBlockVisibility,
    ExternalReference, ExternalReferenceStatus, Layer,
};

mod bsave;
mod save;
mod session;

pub(crate) use bsave::{
    bsave_and_bsaveas_are_work_only_and_refuse_a_changed_definition,
    bsave_and_bsaveas_refuse_bad_payloads_names_and_no_session_without_writing,
    bsave_preserves_dynamic_visibility_and_read_only_dynamic_parameters,
    bsave_refuses_an_adopted_self_reference_while_bsaveas_allows_a_reference_to_the_original,
    bsave_undo_restores_the_pre_save_state_and_drops_the_session,
    bsave_without_changes_is_a_named_noop,
    bsave_writes_back_rebuilds_the_session_and_bclose_save_still_works,
    bsaveas_creates_a_new_block_and_switches_the_session,
    bsaveas_from_a_dynamic_block_creates_a_plain_new_block,
    bsaveas_undo_removes_the_new_block_and_drops_the_session,
};
pub(crate) use save::{
    bclose_discard_deletes_the_copies_and_keeps_the_definition,
    bclose_save_keeps_a_nested_insert_member_as_a_reference,
    bclose_save_preserves_dynamic_visibility_and_read_only_dynamic_parameters,
    bclose_save_prunes_a_deleted_governed_member_from_the_visibility_descriptor,
    bclose_save_refuses_when_the_definition_changed_while_open,
    bclose_save_replaces_members_adopts_new_entities_and_is_one_undo_step,
    empty_block_opens_without_a_transaction_and_can_adopt_drawn_geometry,
};
pub(crate) use session::{
    bclose_refuses_without_a_session_and_bare_needs_option,
    bedit_blocks_save_until_bclose_and_viewer_mode_refuses_all_three,
    bedit_copies_every_member_and_opens_a_session,
    bedit_refuses_a_second_session_and_a_refedit_session,
    bedit_refuses_ambiguous_case_insensitive_matches,
    bedit_refuses_bare_and_bad_names_self_reference_and_xref_blocks_without_writing,
    bedit_resolves_names_exactly_then_case_insensitively,
    undo_of_bedit_drops_the_stale_session_and_bclose_no_longer_saves,
};

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn line(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Line { start, end }
}
pub(crate) fn circle(center: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
    }
}
pub(crate) fn insert_geom(block: u128, transform: Transform3) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: BlockId(block),
        transform,
        attributes: Vec::new(),
    }
}
pub(crate) fn part(
    id: u128,
    geometry: SemanticGeometry,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: order,
    }
}

/// A fresh builder holding the two fixture layers `0` and `WALLS`.
pub(crate) fn builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b
}

pub(crate) fn install(app: &mut Application, b: DrawingDatabaseBuilder) {
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

/// The placement used by the fixtures: `T(5, 5) · S(2)`.
pub(crate) fn placement() -> Transform3 {
    Transform3::translation(p3(5.0, 5.0, 0.0)).matrix_mul(&Transform3::scale(2.0))
}

/// Block 1 is named `DOOR` and has a LINE member 100 `(0,0)-(1,0)` (layer 0)
/// and a CIRCLE member 101 at `(0,0)` radius 1 (layer WALLS). Entity 1 is an
/// INSERT of it in model space (`T(5,5)·S(2)`); entity 2 is a plain host LINE.
pub(crate) fn two_member_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100), EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "DOOR", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        101,
        circle(p3(0.0, 0.0, 0.0), 1.0),
        LayerId(3),
        SpaceId::Block(BlockId(1)),
        "AcDbCircle",
        1,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert_geom(1, placement()),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        2,
        line(p3(10.0, 10.0, 0.0), p3(11.0, 10.0, 0.0)),
        LayerId(0),
        SpaceId::Model,
        "AcDbLine",
        1,
    ))
    .unwrap();
    install(&mut app, b);
    (app, session)
}

/// Block 1 is named `EMPTY` and has no members; entity 2 is a host LINE.
pub(crate) fn empty_block_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "EMPTY", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        2,
        line(p3(10.0, 10.0, 0.0), p3(11.0, 10.0, 0.0)),
        LayerId(0),
        SpaceId::Model,
        "AcDbLine",
        0,
    ))
    .unwrap();
    install(&mut app, b);
    (app, session)
}

/// Block 2 (`INNER`) holds LINE 200; block 1 (`OUTER`) holds LINE 100 and an
/// INSERT 101 of `INNER` at `T(2,0)`; entity 1 inserts `OUTER` at `T(5,5)`.
pub(crate) fn nested_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(2),
        entities: vec![EntityId(200)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(2), "INNER", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100), EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "OUTER", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        200,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(2)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        101,
        insert_geom(2, Transform3::translation(p3(2.0, 0.0, 0.0))),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert_geom(1, Transform3::translation(p3(5.0, 5.0, 0.0))),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        0,
    ))
    .unwrap();
    install(&mut app, b);
    (app, session)
}

/// Block 1 is named `DYN` with LINE 100 and CIRCLE 101, both governed by a
/// visibility descriptor whose active state is `A` (only 100 visible). One
/// read-only dynamic parameter descriptor is attached.
pub(crate) fn dynamic_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100), EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "DYN", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        101,
        circle(p3(0.0, 0.0, 0.0), 1.0),
        LayerId(3),
        SpaceId::Block(BlockId(1)),
        "AcDbCircle",
        1,
    ))
    .unwrap();
    b.set_block_dynamic_visibility(
        BlockId(1),
        DynamicBlockVisibility {
            member_entities: vec![EntityId(100), EntityId(101)],
            states: vec![
                DynamicBlockState {
                    name: "A".into(),
                    entities: vec![EntityId(100)],
                },
                DynamicBlockState {
                    name: "B".into(),
                    entities: vec![EntityId(101)],
                },
            ],
            active_state: Some("A".into()),
        },
    )
    .unwrap();
    b.set_block_dynamic_parameters(
        BlockId(1),
        vec![DynamicBlockParameter {
            name: "Angle".into(),
            description: String::new(),
            type_code: 1,
            units: 1,
            value: DynamicBlockParameterValue::Real(0.5),
            allowed_values: Vec::new(),
            show: true,
            visible: true,
            read_only: true,
            parameter_handle: Some(7),
            source_unresolved: false,
        }],
    )
    .unwrap();
    b.insert_entity(part(
        1,
        insert_geom(1, placement()),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        0,
    ))
    .unwrap();
    install(&mut app, b);
    (app, session)
}

/// Block 1 is named `XR`; it belongs to a loaded external reference.
pub(crate) fn xref_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "XR", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_external_reference(ExternalReference {
        name: "XREF-A".into(),
        raw_path: r".\xref\base.dwg".into(),
        resolved_path: Some("/work/xref/base.dwg".into()),
        block: Some(BlockId(1)),
        overlay: false,
        depth: 0,
        status: ExternalReferenceStatus::Loaded,
        reason: None,
        path_type: None,
    })
    .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert_geom(1, placement()),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        0,
    ))
    .unwrap();
    install(&mut app, b);
    (app, session)
}

/// Block 1 named `SELF` contains a reference to itself (member 101).
pub(crate) fn self_reference_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100), EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "SELF", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        101,
        insert_geom(1, Transform3::identity()),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    install(&mut app, b);
    (app, session)
}

/// Two blocks whose names differ only by case (`Door` id 1, `door` id 2),
/// each with one LINE member; plus an unnamed block 3.
pub(crate) fn duplicate_name_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = builder();
    for (id, name) in [
        (BlockId(1), Some("Door")),
        (BlockId(2), Some("door")),
        (BlockId(3), None),
    ] {
        b.insert_block(BlockDefinition {
            id,
            entities: vec![EntityId(100 + id.0)],
            dynamic_visibility: None,
        })
        .unwrap();
        if let Some(name) = name {
            b.set_block_metadata(id, name, p3(0.0, 0.0, 0.0)).unwrap();
        }
        b.insert_entity(part(
            100 + id.0,
            line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            LayerId(0),
            SpaceId::Block(id),
            "AcDbLine",
            0,
        ))
        .unwrap();
    }
    install(&mut app, b);
    (app, session)
}

pub(crate) fn drawing_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}
pub(crate) fn revision(app: &Application) -> Revision {
    drawing_of(app).revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn model_count(app: &Application) -> usize {
    drawing_of(app).model_space().len()
}
pub(crate) fn ref_of(id: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
/// `BEDIT <name>`; returns the working copy ids.
pub(crate) fn begin(app: &mut Application, session: &mut SessionState, name: &str) -> Vec<u128> {
    let outcome = execute(
        app,
        session,
        CommandId::BlockEdit,
        CommandPayload::BEdit(name.to_string()),
    )
    .expect("BEDIT opens the block definition");
    outcome.objects.iter().map(|object| object.0).collect()
}
/// `BCLOSE SAVE`.
pub(crate) fn close_save(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::BlockEditorClose,
        CommandPayload::BClose(BCloseOption::Save),
    )
}
/// `BCLOSE DISCARD`.
pub(crate) fn close_discard(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::BlockEditorClose,
        CommandPayload::BClose(BCloseOption::Discard),
    )
}
/// `BSAVE` (no payload).
pub(crate) fn save_block(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::BSave),
        CommandPayload::None,
    )
}
/// `BSAVEAS <new-name>`.
pub(crate) fn save_block_as(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::BSaveAs),
        CommandPayload::BSaveAs(name.to_string()),
    )
}
/// `MOVE` an explicit selection by delta.
pub(crate) fn move_refs(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
    delta: Point3,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: ids.iter().map(|id| ref_of(*id)).collect(),
            delta,
        },
    )
}
/// `ERASE` the current selection.
pub(crate) fn erase_selection(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::EraseEntities, CommandPayload::None)
}
/// Draw one LINE via the ordinary `LINE` command; returns its new id.
pub(crate) fn draw_line(
    app: &mut Application,
    session: &mut SessionState,
    start: Point3,
    end: Point3,
) -> u128 {
    execute(
        app,
        session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![start, end]),
    )
    .expect("LINE draws one model-space line");
    drawing_of(app)
        .model_space()
        .last()
        .expect("the new line")
        .id
        .0
}

/// The appearance of an error message for a named-code assertion.
pub(crate) fn error_text(error: &CadError) -> String {
    format!("{error:?}")
}

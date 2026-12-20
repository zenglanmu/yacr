//! Layout viewport objectification P0 (minor 63): MVIEW/VPORTS create linked
//! `AcDbViewport` frame entities in the same undo step, LAYOUT COPY clones and
//! re-points them, ERASE/LAYOUT DELETE cascade the pair, and a selected frame is
//! refused by name as editable polyline geometry (its properties are read-only).

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout, PaperViewport};

const DOC: DocumentId = DocumentId(1);

fn cmd(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DOC,
        viewport: ViewportId(1),
        payload,
    }
}

fn layout_command(payload: LayoutPayload) -> Command {
    cmd(CommandId::Layout, CommandPayload::Layout(Box::new(payload)))
}

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn frame_entity(id: u128, layout: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbViewport".into(),
            revision: Revision(0),
            source_handle: Some(format!("{id:X}")),
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Paper(LayoutId(layout)),
        geometry: SemanticGeometry::Polyline {
            points: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 5.0), p(0.0, 5.0)],
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        draw_order: 11,
    }
}

fn viewport(frame: Option<EntityId>) -> PaperViewport {
    PaperViewport {
        clip: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 5.0), p(0.0, 5.0)],
        model_to_paper: Transform3::scale(1.0),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame,
        source_handle: frame.map(|_| "B".to_string()),
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn fixture(layouts: Vec<Layout>, entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for layout in layouts {
        builder.insert_layout(layout).unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().expect("valid fixture");
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DOC, [800.0, 600.0]),
    );
    let mut session = SessionState::new(DOC, AppMode::Work);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DOC].drawing.as_ref()
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DOC,
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|d| d.code.as_str())
        .collect()
}

fn single_sheet() -> (Application, SessionState) {
    fixture(
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
        Vec::new(),
    )
}

#[test]
fn mview_creates_a_linked_frame_entity_in_one_undo_step() {
    let (mut app, mut session) = single_sheet();
    let before = drawing(&app).revision();
    let outcome = app
        .execute(
            &mut session,
            cmd(
                CommandId::Extended(ExtendedCommandId::MView),
                CommandPayload::Points(vec![p(10.0, 20.0), p(60.0, 80.0)]),
            ),
        )
        .expect("MVIEW writes");
    assert!(codes(&outcome).contains(&"mview.created"));
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    let layout = drawing(&app).layout(LayoutId(1)).unwrap();
    assert_eq!(layout.viewports.len(), 1);
    let frame = layout.viewports[0].frame.expect("MVIEW links its frame");
    let entity = drawing(&app).entity(frame).expect("frame entity exists");
    assert_eq!(entity.object.type_key, "AcDbViewport");
    assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
    assert_eq!(
        entity.geometry,
        SemanticGeometry::Polyline {
            points: layout.viewports[0].clip.clone(),
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        }
    );
    assert_eq!(outcome.objects, vec![ObjectId(frame.0)]);

    app.execute(&mut session, cmd(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(drawing(&app)
        .layout(LayoutId(1))
        .unwrap()
        .viewports
        .is_empty());
    assert!(
        drawing(&app).entity(frame).is_none(),
        "undo removes the frame entity too"
    );
    app.execute(&mut session, cmd(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let layout = drawing(&app).layout(LayoutId(1)).unwrap();
    assert_eq!(layout.viewports[0].frame, Some(frame));
    assert!(
        drawing(&app).entity(frame).is_some(),
        "redo restores the linked pair"
    );
}

#[test]
fn vports_creates_frames_and_replaces_the_old_linked_frame() {
    let (mut app, mut session) = fixture(
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![viewport(Some(EntityId(11)))],
        }],
        vec![frame_entity(11, 1)],
    );
    let before = drawing(&app).revision();
    let outcome = app
        .execute(
            &mut session,
            layout_command(LayoutPayload::Viewports { rows: 1, cols: 2 }),
        )
        .expect("VPORTS writes");
    assert!(codes(&outcome).contains(&"vports.created"));
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    let layout = drawing(&app).layout(LayoutId(1)).unwrap();
    assert_eq!(layout.viewports.len(), 2);
    let first = layout.viewports[0].frame.expect("frame 0");
    let second = layout.viewports[1].frame.expect("frame 1");
    assert_ne!(first, second, "each viewport owns its own frame");
    for frame in [first, second] {
        let entity = drawing(&app).entity(frame).expect("frame entity");
        assert_eq!(entity.object.type_key, "AcDbViewport");
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
    }
    assert!(
        drawing(&app).entity(EntityId(11)).is_none(),
        "old linked frame deleted"
    );

    app.execute(&mut session, cmd(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let layout = drawing(&app).layout(LayoutId(1)).unwrap();
    assert_eq!(layout.viewports.len(), 1);
    assert_eq!(layout.viewports[0].frame, Some(EntityId(11)));
    assert!(drawing(&app).entity(EntityId(11)).is_some());
    assert!(drawing(&app).entity(first).is_none());
    assert!(drawing(&app).entity(second).is_none());

    app.execute(&mut session, cmd(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let layout = drawing(&app).layout(LayoutId(1)).unwrap();
    assert_eq!(layout.viewports.len(), 2);
    assert!(drawing(&app).entity(first).is_some());
    assert!(drawing(&app).entity(second).is_some());
    assert!(drawing(&app).entity(EntityId(11)).is_none());
}

#[test]
fn layout_copy_clones_and_repoints_linked_frames_without_aliasing() {
    let (mut app, mut session) = fixture(
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![viewport(Some(EntityId(11)))],
        }],
        vec![frame_entity(11, 1)],
    );
    let outcome = app
        .execute(
            &mut session,
            layout_command(LayoutPayload::Copy {
                source: "Sheet1".into(),
                name: "Sheet2".into(),
            }),
        )
        .expect("LAYOUT COPY writes");
    assert!(
        codes(&outcome).contains(&"layout.copy.viewport_frames"),
        "{:?}",
        codes(&outcome)
    );
    let copied = drawing(&app)
        .layouts()
        .find(|l| l.name == "Sheet2")
        .unwrap();
    let copied_frame = copied.viewports[0].frame.expect("copied frame link");
    assert_ne!(
        copied_frame,
        EntityId(11),
        "copy never aliases the source frame"
    );
    let entity = drawing(&app)
        .entity(copied_frame)
        .expect("copied frame entity");
    assert_eq!(entity.space, SpaceId::Paper(copied.id));
    assert_eq!(entity.object.type_key, "AcDbViewport");
    assert!(
        drawing(&app).entity(EntityId(11)).is_some(),
        "source frame untouched"
    );
    assert_eq!(
        drawing(&app).entity(EntityId(11)).unwrap().space,
        SpaceId::Paper(LayoutId(1))
    );

    app.execute(&mut session, cmd(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(drawing(&app).layouts().all(|l| l.name != "Sheet2"));
    assert!(drawing(&app).entity(copied_frame).is_none());
    assert!(drawing(&app).entity(EntityId(11)).is_some());
}

#[test]
fn a_selected_frame_is_refused_as_polyline_geometry_and_its_properties_are_read_only() {
    let (mut app, mut session) = fixture(
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![viewport(Some(EntityId(11)))],
        }],
        vec![frame_entity(11, 1)],
    );
    session.selection = SelectionSet::from_refs([ref_of(11)]);
    let before = drawing(&app).revision();
    let error = app
        .execute(
            &mut session,
            cmd(
                CommandId::MoveEntities,
                CommandPayload::Move {
                    refs: vec![ref_of(11)],
                    delta: Point3 {
                        x: 5.0,
                        y: 0.0,
                        z: 0.0,
                    },
                },
            ),
        )
        .expect_err("frame move refused");
    assert!(
        error.to_string().contains("viewport.not_a_polyline"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), before);

    let properties =
        SelectionProperties::extract(drawing(&app), &SelectionSet::from_refs([ref_of(11)]));
    let find = |key: &str| {
        properties
            .rows
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("row {key}"))
    };
    assert_eq!(find("viewport_layout").value.as_deref(), Some("Sheet1 (1)"));
    assert_eq!(find("viewport_locked").value.as_deref(), Some("false"));
    assert_eq!(find("viewport_hide_plot").value.as_deref(), Some("false"));
    assert_eq!(find("viewport_off").value.as_deref(), Some("false"));
    assert_eq!(find("viewport_source_handle").value.as_deref(), Some("B"));
    // Only the viewport-row flags are writable through the properties
    // palette; every other frame row stays read-only.
    let editable: Vec<&str> = properties
        .rows
        .iter()
        .filter(|row| row.editable)
        .map(|row| row.key.as_ref())
        .collect();
    assert_eq!(
        editable,
        vec!["viewport_locked", "viewport_hide_plot", "viewport_off"]
    );
    assert!(properties
        .rows
        .iter()
        .any(|row| row.key == "viewport_layout"));
}

#[test]
fn erase_and_layout_delete_cascade_the_viewport_row_and_frame_together() {
    let (mut app, mut session) = fixture(
        vec![
            Layout {
                id: LayoutId(1),
                name: "Sheet1".into(),
                viewports: vec![viewport(Some(EntityId(11)))],
            },
            Layout {
                id: LayoutId(2),
                name: "Sheet2".into(),
                viewports: Vec::new(),
            },
        ],
        vec![frame_entity(11, 1)],
    );
    session.selection = SelectionSet::from_refs([ref_of(11)]);
    let before = drawing(&app).revision();
    app.execute(
        &mut session,
        cmd(CommandId::EraseEntities, CommandPayload::None),
    )
    .expect("ERASE frame");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert!(drawing(&app).entity(EntityId(11)).is_none());
    assert!(
        drawing(&app)
            .layout(LayoutId(1))
            .unwrap()
            .viewports
            .is_empty(),
        "the frame's viewport row is removed with it"
    );
    app.execute(&mut session, cmd(CommandId::Undo, CommandPayload::None))
        .expect("undo erase");
    assert_eq!(
        drawing(&app).layout(LayoutId(1)).unwrap().viewports[0].frame,
        Some(EntityId(11))
    );
    assert!(drawing(&app).entity(EntityId(11)).is_some());

    // LAYOUT DELETE on a layout whose only paper entity is the linked frame.
    let before = drawing(&app).revision();
    app.execute(
        &mut session,
        layout_command(LayoutPayload::Delete {
            name: "Sheet1".into(),
        }),
    )
    .expect("LAYOUT DELETE cascades the frame");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert!(drawing(&app).layout(LayoutId(1)).is_none());
    assert!(drawing(&app).entity(EntityId(11)).is_none());
    app.execute(&mut session, cmd(CommandId::Undo, CommandPayload::None))
        .expect("undo layout delete");
    assert!(drawing(&app).layout(LayoutId(1)).is_some());
    assert!(drawing(&app).entity(EntityId(11)).is_some());
    assert_eq!(
        drawing(&app).layout(LayoutId(1)).unwrap().viewports[0].frame,
        Some(EntityId(11))
    );
}

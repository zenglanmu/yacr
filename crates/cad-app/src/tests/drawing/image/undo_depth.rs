#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(History::undo_depth)
        .unwrap_or(0)
}
/// A work- or viewer-mode drawing with layer `0` plus `WALLS`, `WALLS` current.
pub(crate) fn image_app(mode: AppMode) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([77u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), mode);
    session.active_layer = LayerId(7);
    (app, session)
}
/// The one stored `SemanticGeometry::Image` row.
pub(crate) fn stored_image(app: &Application, id: EntityId) -> cad_db::DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .cloned()
        .expect("the stored image")
}
pub(crate) fn attach_payload(
    file: &str,
    origin: Point3,
    pixels: [f64; 2],
    units_per_pixel: f64,
) -> CommandPayload {
    CommandPayload::ImageAttach(Box::new(ImageAttachCommand {
        file: file.into(),
        origin,
        pixels,
        units_per_pixel,
        rotation: 0.0,
    }))
}
pub(crate) fn clip_payload(rect: Option<[f64; 4]>) -> CommandPayload {
    CommandPayload::ImageClip(Box::new(match rect {
        Some(rect) => ImageClipCommand::Rect(rect),
        None => ImageClipCommand::Off,
    }))
}
pub(crate) fn attach_default(
    app: &mut Application,
    session: &mut SessionState,
    file: &str,
    pixels: [f64; 2],
    units_per_pixel: f64,
) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::ImageAttach),
        attach_payload(file, p3(10.0, 20.0, 0.0), pixels, units_per_pixel),
    )
    .expect("IMAGEATTACH creates one image");
    assert_eq!(outcome.objects.len(), 1);
    EntityId(outcome.objects[0].0)
}
pub(crate) fn image_geometry(app: &Application, id: EntityId) -> SemanticGeometry {
    stored_image(app, id).geometry
}
#[test]
pub(crate) fn imageattach_builds_the_exact_image_entity_in_one_undo_step() {
    let (mut app, mut session) = image_app(AppMode::Work);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageAttach),
        attach_payload(
            "Textures/Logo.PNG",
            p3(10.0, 20.0, 0.0),
            [640.0, 480.0],
            0.05,
        ),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1, "one image entity");
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    let id = EntityId(outcome.objects[0].0);
    let entity = stored_image(&app, id);
    let stored = entity.clone();
    assert_eq!(entity.layer, LayerId(7), "attached on the active layer");
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.object.type_key, "AcDbRasterImage");
    match entity.geometry {
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            file,
            clip,
            visible,
            adjust,
        } => {
            assert_eq!(origin, p3(10.0, 20.0, 0.0));
            assert_eq!(u, p3(0.05, 0.0, 0.0), "u is the per-pixel edge vector");
            assert_eq!(v, p3(0.0, 0.05, 0.0), "v is the per-pixel edge vector");
            assert_eq!(pixels, [640.0, 480.0]);
            assert_eq!(
                adjust,
                cad_domain::ImageAdjust::default(),
                "a fresh attach starts neutral (50/50/0/colour)"
            );
            assert_eq!(
                file.as_deref(),
                Some("textures/logo.png"),
                "the stored key is normalised (relative, lower-case), never the raw path"
            );
            assert!(clip.is_none());
            assert!(visible);
        }
        other => panic!("expected an image, got {other:?}"),
    }

    // The created diagnostic names the file, pixel size and extent.
    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "imageattach.created")
        .expect("imageattach.created");
    assert!(
        created.message.contains("textures/logo.png"),
        "{}",
        created.message
    );
    assert!(created.message.contains("640 x 480"), "{}", created.message);
    assert!(created.message.contains("32 x 24"), "{}", created.message);

    // UNDO removes it and REDO restores the byte-identical row.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(id)
            .is_none(),
        "undo removes the image"
    );
    assert_eq!(undo_depth(&app), 0);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(id)
            .unwrap(),
        &stored,
        "redo restores the exact entity"
    );
}
#[test]
pub(crate) fn imageattach_refusals_write_nothing() {
    let (mut app, mut session) = image_app(AppMode::Work);
    let before = revision(&app);
    for (payload, code) in [
        (
            attach_payload("/etc/passwd", point(0.0, 0.0), [1.0, 1.0], 1.0),
            "imageattach.unsafe_reference",
        ),
        (
            attach_payload("../secret.png", point(0.0, 0.0), [1.0, 1.0], 1.0),
            "imageattach.unsafe_reference",
        ),
        (
            attach_payload("https://host/logo.png", point(0.0, 0.0), [1.0, 1.0], 1.0),
            "imageattach.unsafe_reference",
        ),
        (
            attach_payload(
                "logo.png",
                Point3 {
                    x: f64::NAN,
                    y: 0.0,
                    z: 0.0,
                },
                [1.0, 1.0],
                1.0,
            ),
            "imageattach.invalid_origin",
        ),
        (
            attach_payload("logo.png", point(0.0, 0.0), [0.0, 1.0], 1.0),
            "imageattach.invalid_pixels",
        ),
        (
            attach_payload("logo.png", point(0.0, 0.0), [1.0, -2.0], 1.0),
            "imageattach.invalid_pixels",
        ),
        (
            attach_payload("logo.png", point(0.0, 0.0), [1.0, 1.0], 0.0),
            "imageattach.invalid_units_per_pixel",
        ),
        (
            attach_payload("logo.png", point(0.0, 0.0), [1.0, 1.0], f64::INFINITY),
            "imageattach.invalid_units_per_pixel",
        ),
        (
            // finite operands whose product overflows: no representable extent.
            attach_payload("logo.png", point(0.0, 0.0), [f64::MAX, 1.0], 2.0),
            "imageattach.invalid_extent",
        ),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::ImageAttach),
            payload,
        )
        .expect_err("the refusal never creates an image");
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "expected {code}, got {error:?}"
        );
        assert_eq!(revision(&app), before, "a refusal bumps no revision");
        assert_eq!(undo_depth(&app), 0, "a refusal records no undo entry");
    }
}
#[test]
pub(crate) fn imageclip_sets_a_two_vertex_pixel_space_clip_in_one_undo_step() {
    let (mut app, mut session) = image_app(AppMode::Work);
    let id = attach_default(&mut app, &mut session, "logo.png", [640.0, 480.0], 0.05);
    session.selection.replace([ref_of(id.0)]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 320.0, 240.0])),
    )
    .unwrap();
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(changes.after.0, before.0 + 1);
    assert_eq!(changes.changes.len(), 1);
    let depth = undo_depth(&app);
    assert_eq!(depth, 2, "attach + clip = two undo steps");
    match image_geometry(&app, id) {
        SemanticGeometry::Image { clip, .. } => assert_eq!(
            clip,
            Some(ImageClip {
                vertices: vec![[0.0, 0.0], [320.0, 240.0]],
                inside: true,
            })
        ),
        other => panic!("expected an image, got {other:?}"),
    }
    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "imageclip.applied")
        .expect("imageclip.applied");
    assert!(applied.message.contains("320"), "{}", applied.message);

    // UNDO restores the previous (no) clip.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    match image_geometry(&app, id) {
        SemanticGeometry::Image { clip, .. } => assert!(clip.is_none()),
        other => panic!("expected an image, got {other:?}"),
    }

    // REDO re-applies the same clip.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    match image_geometry(&app, id) {
        SemanticGeometry::Image { clip, .. } => assert_eq!(
            clip,
            Some(ImageClip {
                vertices: vec![[0.0, 0.0], [320.0, 240.0]],
                inside: true,
            })
        ),
        other => panic!("expected an image, got {other:?}"),
    }
}
#[test]
pub(crate) fn imageclip_off_clears_the_clip_and_an_identical_clip_is_unchanged() {
    let (mut app, mut session) = image_app(AppMode::Work);
    let id = attach_default(&mut app, &mut session, "logo.png", [640.0, 480.0], 0.05);
    session.selection.replace([ref_of(id.0)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 320.0, 240.0])),
    )
    .unwrap();

    // The identical clip writes nothing and opens no transaction.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let unchanged = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 320.0, 240.0])),
    )
    .unwrap();
    assert!(unchanged.changes.is_none(), "no transaction");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert!(unchanged
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "imageclip.unchanged"));

    // OFF clears it in one transaction / one undo step.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(None),
    )
    .unwrap();
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), depth + 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "imageclip.removed"));
    match image_geometry(&app, id) {
        SemanticGeometry::Image { clip, .. } => assert!(clip.is_none()),
        other => panic!("expected an image, got {other:?}"),
    }

    // OFF again is the identical (empty) clip: unchanged, no transaction.
    let unchanged = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(None),
    )
    .unwrap();
    assert!(unchanged.changes.is_none());
    assert_eq!(undo_depth(&app), depth + 1);
}

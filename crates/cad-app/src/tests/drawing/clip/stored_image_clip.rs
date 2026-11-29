#![allow(unused_imports, unused_macros)]
use super::*;

/// The image's pixel-space clip, read back from the stored entity.
pub(crate) fn stored_image_clip(app: &Application, entity: u128) -> Option<ImageClip> {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(entity))
        .expect("the stored image")
        .geometry
    {
        SemanticGeometry::Image { clip, .. } => clip.clone(),
        other => panic!("entity {entity} is not an image: {other:?}"),
    }
}
/// The INSERT's display-only clip boundary.
pub(crate) fn stored_block_clip(app: &Application, entity: u128) -> Option<BlockClip> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_render_attributes(EntityId(entity))
        .clip
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0)
}
pub(crate) fn image_entity(id: u128, origin: Point3, order: i64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Image {
            origin,
            u: p3(1.0, 0.0, 0.0),
            v: p3(0.0, 1.0, 0.0),
            pixels: [100.0, 100.0],
            file: Some("Textures/Clip.PNG".into()),
            clip: None,
            visible: true,
            adjust: ImageAdjust::default(),
        },
        order,
    )
}
pub(crate) fn closed_polyline(
    id: u128,
    points: Vec<Point3>,
    bulges: Vec<f64>,
    order: i64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: true,
            width: 0.0,
        },
        order,
    )
}
/// One model-space `LINE` edge.
pub(crate) fn edge(id: u128, start: Point3, end: Point3, order: i64) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, order)
}
/// Layer 0, block 0 (one line member 100) and the clip fixtures:
///
/// * image 10 at the origin (100 x 100 px, one world unit per pixel, XY plane);
/// * image 11 at (200, 0) — the second clippable target;
/// * INSERT 3 of block 0 at the identity, INSERT 4 translated by (5, 5), INSERT 5
///   rotated 45 degrees about Z, INSERT 6 tilted out of the XY plane and INSERT 7
///   rotated 90 degrees about Z;
/// * closed square polyline 20 (`0..10`);
/// * the same square as four `LINE`s 21–24;
/// * the CRESCENT polyline 29 (one semicircular bulge on `0..10`);
/// * bow-tie polyline 26, two-point polyline 27, open polyline 28 and the
///   non-convex chevron polyline 31;
/// * CIRCLE 30 and a PDF-underlay-shaped `Opaque` row 40.
pub(crate) fn clip_app() -> (Application, SessionState) {
    let corners = [
        point(0.0, 0.0),
        point(10.0, 0.0),
        point(10.0, 10.0),
        point(0.0, 10.0),
    ];
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(cad_db::BlockDefinition {
        id: cad_domain::BlockId(0),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    let mut member = edge(100, point(-5.0, 0.0), point(5.0, 0.0), 0);
    member.space = SpaceId::Block(cad_domain::BlockId(0));
    b.insert_entity(member).unwrap();
    b.insert_entity(image_entity(10, point(0.0, 0.0), 1))
        .unwrap();
    b.insert_entity(image_entity(11, point(200.0, 0.0), 2))
        .unwrap();
    b.insert_entity(ent(
        3,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        3,
    ))
    .unwrap();
    b.insert_entity(ent(
        4,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: Transform3::translation(p3(5.0, 5.0, 0.0)),
            attributes: Vec::new(),
        },
        4,
    ))
    .unwrap();
    b.insert_entity(ent(
        5,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: rotation_z(45.0),
            attributes: Vec::new(),
        },
        16,
    ))
    .unwrap();
    b.insert_entity(ent(
        6,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: tilt_out_of_plane(),
            attributes: Vec::new(),
        },
        17,
    ))
    .unwrap();
    b.insert_entity(ent(
        7,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: rotation_z(90.0),
            attributes: Vec::new(),
        },
        18,
    ))
    .unwrap();
    b.insert_entity(closed_polyline(20, corners.to_vec(), Vec::new(), 5))
        .unwrap();
    for (index, window) in corners.windows(2).enumerate() {
        b.insert_entity(edge(
            21 + index as u128,
            window[0],
            window[1],
            6 + index as i64,
        ))
        .unwrap();
    }
    b.insert_entity(edge(24, corners[3], corners[0], 9))
        .unwrap();
    b.insert_entity(closed_polyline(
        26,
        vec![
            point(0.0, 0.0),
            point(10.0, 10.0),
            point(10.0, 0.0),
            point(0.0, 10.0),
        ],
        Vec::new(),
        10,
    ))
    .unwrap();
    b.insert_entity(closed_polyline(
        27,
        vec![point(0.0, 0.0), point(10.0, 0.0)],
        Vec::new(),
        11,
    ))
    .unwrap();
    b.insert_entity(ent(
        28,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(10.0, 0.0), point(10.0, 10.0)],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        12,
    ))
    .unwrap();
    b.insert_entity(closed_polyline(
        29,
        corners.to_vec(),
        vec![1.0, 0.0, 0.0, 0.0],
        13,
    ))
    .unwrap();
    // A simple (non-self-intersecting) but **non-convex** ring: the fan
    // triangulation the image renderer uses cannot fill it.
    b.insert_entity(closed_polyline(
        31,
        vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(10.0, 10.0),
            point(5.0, 5.0),
            point(0.0, 10.0),
        ],
        Vec::new(),
        19,
    ))
    .unwrap();
    b.insert_entity(ent(
        30,
        SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 4.0,
        },
        14,
    ))
    .unwrap();
    let mut underlay = ent(
        40,
        SemanticGeometry::Opaque {
            type_key: "AcDbPdfReference".into(),
            version: 1,
            payload: Vec::new(),
        },
        15,
    );
    underlay.object.type_key = "AcDbPdfReference".into();
    b.insert_entity(underlay).unwrap();

    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([21u8; 32]),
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
    let session = SessionState::new(DocumentId(1), AppMode::Work);
    (app, session)
}
/// Rotate about world Z by `degrees` (the block plane stays parallel to XY).
pub(crate) fn rotation_z(degrees: f64) -> Transform3 {
    let theta = degrees.to_radians();
    let mut m = Transform3::identity().matrix;
    m[0][0] = theta.cos();
    m[0][1] = -theta.sin();
    m[1][0] = theta.sin();
    m[1][1] = theta.cos();
    Transform3 { matrix: m }
}
/// Rotate the block plane out of world XY (the block's Y axis maps to world +Z).
pub(crate) fn tilt_out_of_plane() -> Transform3 {
    let mut m = Transform3::identity().matrix;
    m[1][1] = 0.0;
    m[2][1] = 1.0;
    m[1][2] = -1.0;
    m[2][2] = 0.0;
    Transform3 { matrix: m }
}
pub(crate) fn clip_command(payload: ClipCommand) -> CommandPayload {
    CommandPayload::Clip(Box::new(payload))
}
pub(crate) fn rect(minx: f64, miny: f64, maxx: f64, maxy: f64) -> CommandPayload {
    clip_command(ClipCommand::Rect([minx, miny, maxx, maxy]))
}
pub(crate) fn polygon(points: &[(f64, f64)]) -> CommandPayload {
    clip_command(ClipCommand::Polygon(
        points.iter().map(|(x, y)| point(*x, *y)).collect(),
    ))
}
pub(crate) fn select(session: &mut SessionState, entities: &[u128]) {
    session
        .selection
        .replace(entities.iter().copied().map(ref_of));
}
pub(crate) fn clip_id() -> CommandId {
    CommandId::Extended(ExtendedCommandId::Clip)
}
pub(crate) fn clipit_id() -> CommandId {
    CommandId::Extended(ExtendedCommandId::ClipIt)
}
/// The four `LINE`s of the `0..10` square, in selection order.
pub(crate) const SQUARE_EDGES: [u128; 4] = [21, 22, 23, 24];
#[test]
pub(crate) fn clip_rect_on_an_image_writes_the_pixel_clip_in_one_undo_step() {
    let (mut app, mut session) = clip_app();
    select(&mut session, &[10]);
    let base = revision(&app);
    assert_eq!(undo_depth(&app), 0);

    let outcome = execute(
        &mut app,
        &mut session,
        clip_id(),
        rect(10.0, 20.0, 60.0, 80.0),
    )
    .unwrap();
    assert_eq!(outcome.objects, vec![ObjectId(10)]);
    assert_eq!(revision(&app), Revision(base.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        stored_image_clip(&app, 10),
        Some(ImageClip {
            vertices: vec![[10.0, 20.0], [60.0, 80.0]],
            inside: true,
        })
    );
    // The write is reported as a CLIP step *and* by the model it wrote.
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(codes, vec!["clip.applied", "imageclip.applied"]);

    // A second clip replaces the first, and one undo restores the *previous* clip
    // (not "no clip"): the undo patch carries the real before/after row.
    execute(
        &mut app,
        &mut session,
        clip_id(),
        rect(0.0, 0.0, 100.0, 50.0),
    )
    .unwrap();
    assert_eq!(
        stored_image_clip(&app, 10),
        Some(ImageClip {
            vertices: vec![[0.0, 0.0], [100.0, 50.0]],
            inside: true,
        })
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        stored_image_clip(&app, 10),
        Some(ImageClip {
            vertices: vec![[10.0, 20.0], [60.0, 80.0]],
            inside: true,
        })
    );
    // Two clip writes recorded two steps; the single undo consumed the second.
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn clip_poly_on_an_image_maps_the_world_ring_into_pixels() {
    let (mut app, mut session) = clip_app();
    select(&mut session, &[10]);
    let outcome = execute(
        &mut app,
        &mut session,
        clip_id(),
        polygon(&[(0.0, 0.0), (40.0, 0.0), (40.0, 25.0), (0.0, 25.0)]),
    )
    .unwrap();
    assert_eq!(outcome.objects, vec![ObjectId(10)]);
    assert_eq!(
        stored_image_clip(&app, 10),
        Some(ImageClip {
            vertices: vec![[0.0, 0.0], [40.0, 0.0], [40.0, 25.0], [0.0, 25.0],],
            inside: true,
        })
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "imageclip.applied"));
}

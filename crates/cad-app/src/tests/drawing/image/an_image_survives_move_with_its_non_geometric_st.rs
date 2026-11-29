#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_image_survives_move_with_its_non_geometric_state_intact() {
    let (mut app, mut session) = image_app(AppMode::Work);
    let id = attach_default(&mut app, &mut session, "logo.png", [640.0, 480.0], 0.05);
    session.selection.replace([ref_of(id.0)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 100.0, 100.0])),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(id.0)],
            delta: p3(5.0, -2.0, 0.0),
        },
    )
    .unwrap();
    match image_geometry(&app, id) {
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
            assert_eq!(origin, p3(15.0, 18.0, 0.0), "origin translates as a point");
            assert_eq!(u, p3(0.05, 0.0, 0.0), "one pixel's width is unchanged");
            assert_eq!(v, p3(0.0, 0.05, 0.0), "one pixel's height is unchanged");
            assert_eq!(pixels, [640.0, 480.0]);
            assert_eq!(file.as_deref(), Some("logo.png"));
            assert_eq!(
                clip,
                Some(ImageClip {
                    vertices: vec![[0.0, 0.0], [100.0, 100.0]],
                    inside: true,
                }),
                "the pixel-space clip is not geometry and must survive"
            );
            assert!(visible);
            assert_eq!(
                adjust,
                cad_domain::ImageAdjust::default(),
                "the display transfer is not geometry and must survive a move"
            );
        }
        other => panic!("expected an image, got {other:?}"),
    }
}

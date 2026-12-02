//! `DATUMPLANE` through the public host controller: a named outline layer in one
//! transaction, and undo removes both the rows and the layer.

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, DatumPlaneInput};
use cad_domain::SemanticGeometry;

#[test]
fn datum_plane_creates_a_named_outline_and_undo_removes_it() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DatumPlane,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::DatumPlane(DatumPlaneInput {
                    axis: "X".into(),
                    offset: 3.0,
                    name: Some("Side".into()),
                }),
            },
        )
        .expect("DATUMPLANE");
    assert_eq!(outcome.objects.len(), 4);
    let drawing = controller.drawing().expect("drawing");
    let layer = drawing
        .layers()
        .find(|layer| layer.name == "DATUM_Side")
        .expect("datum layer");
    let lines: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id)
        .collect();
    assert_eq!(lines.len(), 4);
    for entity in &lines {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("datum outline is made of LINE rows");
        };
        assert!((start.x - 3.0).abs() < 1e-12 && (end.x - 3.0).abs() < 1e-12);
    }
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Undo,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("undo");
    assert!(controller
        .drawing()
        .expect("drawing")
        .layers()
        .all(|layer| layer.name != "DATUM_Side"));
}

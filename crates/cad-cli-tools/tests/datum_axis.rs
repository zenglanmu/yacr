//! `DATUMAXIS` through the public host controller: a named line layer in one
//! transaction, and undo removes both the row and the layer.

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, DatumAxisInput};
use cad_domain::SemanticGeometry;

#[test]
fn datum_axis_creates_a_named_line_and_undo_removes_it() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DatumAxis,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::DatumAxis(DatumAxisInput {
                    axis: "Y".into(),
                    offset: 12.0,
                    name: Some("Side Axis".into()),
                }),
            },
        )
        .expect("DATUMAXIS");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    let layer = drawing
        .layers()
        .find(|layer| layer.name == "DATUM_Side Axis")
        .expect("datum axis layer");
    let lines: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id)
        .collect();
    assert_eq!(lines.len(), 1);
    let SemanticGeometry::Line { start, end } = &lines[0].geometry else {
        panic!("datum axis is a LINE row");
    };
    assert!((start.z - 12.0).abs() < 1e-12 && (end.z - 12.0).abs() < 1e-12);
    assert!(start.y < 0.0 && end.y > 0.0, "the line runs along Y");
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
        .all(|layer| layer.name != "DATUM_Side Axis"));
}

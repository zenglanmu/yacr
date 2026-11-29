#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn single_ref(controller: &HostController, id: u128) -> SelectionRef {
    SelectionRef {
        document: controller.document_id,
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
/// A drawing with one of each editable kind plus the refusal cases:
/// 201 MTEXT, 202 LINE, 203 MULTILEADER text, 204 content-less leader,
/// 205 TEXT.
pub(crate) fn mixed_text_fixture() -> HostController {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(201, "AcDbMText", mtext_geometry("LINE1\\PLINE2"), 0))
        .unwrap();
    b.insert_entity(entity(
        202,
        "AcDbLine",
        SemanticGeometry::Line {
            start: p(-200.0, -100.0),
            end: p(-100.0, -100.0),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(entity(
        203,
        "AcDbMultiLeader",
        leader_geometry(Some("LEADER\\PNOTE")),
        2,
    ))
    .unwrap();
    b.insert_entity(entity(204, "AcDbMultiLeader", leader_geometry(None), 3))
        .unwrap();
    b.insert_entity(entity(
        205,
        "AcDbText",
        SemanticGeometry::Text {
            text: "SINGLE".into(),
            position: p(-400.0, 0.0),
            style: StyleId(0),
            height: 20.0,
            rotation: 0.0,
            font: Some("arial.ttf".into()),
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        4,
    ))
    .unwrap();
    fixture_with(b.finish().unwrap())
}
pub(crate) fn stored_string(controller: &HostController, id: u128) -> String {
    let drawing = controller.drawing().expect("a document");
    let entity = drawing.entity(EntityId(id)).expect("the entity");
    crate::selection::editable_text_source(entity)
        .map(|(text, _)| text.to_string())
        .unwrap_or_default()
}
#[test]
pub(crate) fn selected_text_edit_derives_the_payload_from_the_real_selection() {
    let mut controller = mixed_text_fixture();

    // TEXT: single-line.
    controller
        .set_selection(vec![single_ref(&controller, 205)])
        .unwrap();
    assert_eq!(
        controller.selected_text_edit().unwrap(),
        Some(("SINGLE".to_string(), false))
    );

    // MTEXT: multiline, raw `\P` preserved (the popup maps it at display time).
    controller
        .set_selection(vec![single_ref(&controller, 201)])
        .unwrap();
    assert_eq!(
        controller.selected_text_edit().unwrap(),
        Some(("LINE1\\PLINE2".to_string(), true))
    );

    // MULTILEADER text: multiline.
    controller
        .set_selection(vec![single_ref(&controller, 203)])
        .unwrap();
    assert_eq!(
        controller.selected_text_edit().unwrap(),
        Some(("LEADER\\PNOTE".to_string(), true))
    );

    // Content-less leader, non-text, multi-selection: no payload.
    for selection in [
        vec![single_ref(&controller, 204)],
        vec![single_ref(&controller, 202)],
        vec![single_ref(&controller, 201), single_ref(&controller, 203)],
    ] {
        controller.set_selection(selection).unwrap();
        assert_eq!(controller.selected_text_edit().unwrap(), None);
    }

    // A block-instance member / sub-element is never reached into.
    controller
        .set_selection(vec![SelectionRef {
            instance: InstancePath(vec![EntityId(202)]),
            ..single_ref(&controller, 201)
        }])
        .unwrap();
    assert_eq!(controller.selected_text_edit().unwrap(), None);
    controller
        .set_selection(vec![SelectionRef {
            sub_element: Some(cad_domain::SubElementId {
                source_key: "face0".into(),
                topology_revision: Revision(0),
            }),
            ..single_ref(&controller, 201)
        }])
        .unwrap();
    assert_eq!(controller.selected_text_edit().unwrap(), None);

    // Empty selection and a missing document are no payload, not a fake one.
    controller.set_selection(Vec::new()).unwrap();
    assert_eq!(controller.selected_text_edit().unwrap(), None);
}
#[test]
pub(crate) fn both_entry_paths_apply_the_same_newline_policy() {
    let mut controller = mixed_text_fixture();

    // Panel path (`SetSelectedText`) on MTEXT: convert, one transaction.
    controller
        .set_selection(vec![single_ref(&controller, 201)])
        .unwrap();
    controller.set_selected_text("A\r\nB\rC\nD").unwrap();
    assert_eq!(stored_string(&controller, 201), "A\\PB\\PC\\PD");

    // Panel path on TEXT: refused by name, nothing written.
    controller
        .set_selection(vec![single_ref(&controller, 205)])
        .unwrap();
    let rev = controller.drawing().unwrap().revision();
    let error = controller.set_selected_text("A\nB").unwrap_err();
    assert!(
        format!("{error:?}").contains("textedit.newline_text"),
        "{error:?}"
    );
    assert_eq!(stored_string(&controller, 205), "SINGLE");
    assert_eq!(controller.drawing().unwrap().revision(), rev);

    // Interactive path (`TEXTEDIT` pick + terminal text): same command, same
    // policy, and the leader prefill is the stored raw string.
    controller
        .set_selection(vec![single_ref(&controller, 203)])
        .unwrap();
    controller.begin_draw_tool(DrawToolKind::TextEdit).unwrap();
    controller.capture_tool_point(p(300.0, 0.0)).unwrap();
    let preview = controller.session.draw_preview().expect("the tool");
    assert_eq!(preview.text_prefill.as_deref(), Some("LEADER\\PNOTE"));
    controller.session.set_tool_text("X\nY").unwrap();
    controller.confirm_draw().unwrap();
    assert_eq!(stored_string(&controller, 203), "X\\PY");
}

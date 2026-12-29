
/// The production blank document (the one `New` installs) must carry the
/// STANDARD text style: ATTDEF's write path resolves its text style through the
/// STYLE table and refuses a dangling reference. A blank STYLE table used to
/// make ATTDEF fail with `attribute definition references missing style
/// StyleId(0)` even though TEXT/MTEXT stored the same fallback.
#[test]
pub(crate) fn attdef_writes_on_a_blank_document_that_carries_the_standard_style() {
    let mut controller =
        crate::host::HostController::with_demo_document([800.0, 600.0]).expect("host");
    controller.new_blank_document().expect("blank document");

    let drawing = controller.drawing().expect("document");
    let standard = drawing.style(StyleId(0)).expect("the STANDARD style row");
    assert_eq!(standard.name, "Standard");

    controller
        .create_line(point(0.0, 0.0), point(10.0, 0.0))
        .expect("member line");
    let line = controller
        .drawing()
        .expect("document")
        .model_space()
        .last()
        .expect("the line")
        .id;
    controller.session.selection = SelectionSet::from_refs([SelectionRef {
        document: controller.document_id,
        entity: line,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    controller
        .begin_draw_tool(DrawToolKind::BlockDefine)
        .expect("BLOCK starts");
    controller.session.set_pending_tool_text(Some("B1".into()));
    controller
        .capture_tool_point(point(0.0, 0.0))
        .expect("base point");
    controller.confirm_draw().expect("block defined");

    let outcome = controller
        .execute(crate::Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::AttDef),
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::Attribute(AttributeCommand::Definition(
                AttributeDefinitionCommand {
                    block: "B1".into(),
                    tag: "TAG".into(),
                    prompt: "TAG?".into(),
                    default_value: "V".into(),
                    flags: AttributeFlags::default(),
                    order: None,
                    position: point(1.0, 1.0),
                    height: 1.0,
                    rotation: 0.0,
                    width_factor: 1.0,
                    wrap_width: None,
                    oblique: 0.0,
                    backwards: false,
                    upside_down: false,
                    style: None,
                    h_align: TextAlignH::Left,
                    v_align: TextAlignV::Baseline,
                },
            )),
        })
        .expect("ATTDEF writes on a blank document");
    assert!(outcome.changes.is_some(), "the definition is committed");
    let drawing = controller.drawing().expect("document");
    let block = drawing.block_by_name("B1").expect("block");
    assert_eq!(block.entities.len(), 2, "line + attribute definition");
}

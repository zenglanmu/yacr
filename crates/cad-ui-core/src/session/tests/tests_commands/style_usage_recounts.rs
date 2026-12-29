
#[test]
fn style_usage_recounts_after_erasing_the_referencing_entity() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = base_builder();
    insert_table_rows(&mut builder, true, false, false);
    builder
        .insert_entity(dimension_entity(1, "Detail", SpaceId::Model, StyleId(0)))
        .unwrap();
    let drawing = builder.finish().expect("erase fixture builds");
    install_drawing(&session, drawing);
    let before = session.snapshot(None, None, 0);
    assert_eq!(
        before
            .dim_styles
            .iter()
            .find(|row| row.name == "Detail")
            .expect("Detail row")
            .usage_count,
        1
    );
    assert_eq!(
        before
            .text_styles
            .iter()
            .find(|row| row.name == "Standard")
            .expect("Standard text row")
            .usage_count,
        1
    );

    let reference = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the session drawing");
        let entity = drawing.model_space().first().expect("the dimension").id;
        cad_app::selection::model_ref(controller.document_id, entity)
    };
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace([reference]);
    session.command("ERASE").expect("ERASE is admitted");
    session.tick().expect("tick");
    let after = session.snapshot(None, None, 0);
    let detail = after
        .dim_styles
        .iter()
        .find(|row| row.name == "Detail")
        .expect("Detail row");
    assert_eq!(detail.usage_count, 0);
    assert!(!detail.in_use);
    let standard_text = after
        .text_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard text row");
    assert_eq!(standard_text.usage_count, 0);
    assert!(!standard_text.in_use);
}

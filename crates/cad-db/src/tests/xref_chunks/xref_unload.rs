
#[test]
fn xref_unload_plan_refuses_two_direct_references_sharing_a_block() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(3), "XREF-A", point3(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(BlockId(3))))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-B", Some(BlockId(3))))
        .unwrap();
    let db = builder.finish().expect("valid fixture");
    let before = db.revision();
    let error = db.plan_xref_unload("XREF-A").expect_err("shared block");
    assert!(
        format!("{error:?}").contains("xref.unload_in_use"),
        "{error:?}"
    );
    assert_eq!(db.revision(), before);
    assert_eq!(
        db.external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
}

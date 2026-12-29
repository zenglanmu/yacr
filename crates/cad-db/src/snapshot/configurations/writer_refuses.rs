
#[test]
fn the_writer_refuses_a_configuration_description_the_domain_rejects() {
    let mut config = ParamConfig::new("thin").expect("config");
    config.description = "bad\nvalue".to_string();
    let mut db = db_with(base_table(), ParamConfigTable::new());
    db.param_configs.insert(config).expect("config");
    let error = configurations::encode_configurations(&db)
        .expect_err("the writer must refuse a malformed description");
    assert!(
        error
            .detail
            .contains(cad_domain::param::PARAM_CONFIG_DESCRIPTION),
        "{}",
        error.detail
    );
}

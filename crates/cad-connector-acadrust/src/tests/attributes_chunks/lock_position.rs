
#[test]
fn lock_position_roundtrips_from_the_separate_dxf_field_and_the_flag_bit() {
    fn export(db: &cad_db::DrawingDatabase) -> Vec<u8> {
        let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
            database: db,
            document_id: DocumentId(1),
            space: crate::export::ExportSpace::Model,
            format: crate::export::ExportFormat::DxfText,
            acis_version: crate::export::AcisVersion::default(),
            dxf_target: crate::export::DxfTarget::default(),
            limits: crate::export::ExportLimits::default(),
            units: None,
        })
        .expect("the drawing exports");
        assert!(
            report
                .entries
                .iter()
                .all(|entry| entry.code != "attribute_definition"),
            "the ATTDEF is written, not dropped: {:?}",
            report.entries
        );
        bytes
    }

    // 1) The lock comes only from acadrust's separate `lock_position` field
    //    (DXF group 280), with the group-70 flag bit clear.
    let mut doc = fixture_document();
    for entity in doc.entities_mut() {
        match entity {
            EntityType::AttributeDefinition(definition) => {
                definition.flags.locked_position = false;
                definition.lock_position = true;
            }
            EntityType::Insert(insert) => {
                for value in &mut insert.attributes {
                    value.flags.locked_position = false;
                    value.lock_position = true;
                }
            }
            _ => {}
        }
    }
    let source = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("acadrust writes the lock-position fixture");
    let db = import(source);
    let block = db.block_by_name("TAGGED").expect("the block imports");
    let (definition, _) = definition_of(&db, block.id);
    assert!(
        definition.flags.locked_position,
        "the separate group-280 carrier maps to the domain lock flag"
    );
    assert!(definition.flags.invisible);
    assert!(definition.flags.verify);
    assert!(!definition.flags.constant);
    assert!(!definition.flags.preset);
    assert!(!definition.flags.annotative);
    let (_, values) = insert_of(&db);
    assert_eq!(values.len(), 1);
    assert!(
        values[0].flags.locked_position,
        "the ATTRIB's separate group-280 carrier maps to the domain lock flag"
    );
    assert!(values[0].flags.invisible);
    assert!(!values[0].flags.constant);

    // The export writes the separate carrier beside the flag bit, and a
    // re-import keeps the lock on both the definition and the value.
    let bytes = export(&db);
    let acad = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("the exported DXF opens")
        .read()
        .expect("the exported DXF parses");
    let mut saw_definition = false;
    let mut saw_value = false;
    for entity in acad.entities() {
        match entity {
            EntityType::AttributeDefinition(definition) => {
                saw_definition = true;
                assert!(definition.lock_position, "ATTDEF group 280 is written");
                assert!(
                    definition.flags.locked_position,
                    "ATTDEF group-70 bit is written"
                );
            }
            EntityType::Insert(insert) => {
                for value in &insert.attributes {
                    saw_value = true;
                    assert!(value.lock_position, "ATTRIB group 280 is written");
                    assert!(
                        value.flags.locked_position,
                        "ATTRIB group-70 bit is written"
                    );
                }
            }
            _ => {}
        }
    }
    assert!(saw_definition, "the exported ATTDEF record exists");
    assert!(saw_value, "the exported ATTRIB record exists");

    let round_trip = import(bytes);
    let block = round_trip
        .block_by_name("TAGGED")
        .expect("the block survives");
    let (definition_again, _) = definition_of(&round_trip, block.id);
    assert!(definition_again.flags.locked_position);
    assert_eq!(
        AttributeDefinition {
            source_handle: None,
            ..definition_again.clone()
        },
        AttributeDefinition {
            source_handle: None,
            ..definition.clone()
        }
    );
    let (_, values_again) = insert_of(&round_trip);
    assert_eq!(
        AttributeValue {
            source_handle: None,
            ..values_again[0].clone()
        },
        AttributeValue {
            source_handle: None,
            ..values[0].clone()
        }
    );

    // 2) The legacy group-70 flag bit alone still imports as locked, and the
    //    export also spells the separate carrier out.
    let mut legacy = fixture_document();
    for entity in legacy.entities_mut() {
        match entity {
            EntityType::AttributeDefinition(definition) => {
                definition.flags.locked_position = true;
                definition.lock_position = false;
            }
            EntityType::Insert(insert) => {
                for value in &mut insert.attributes {
                    value.flags.locked_position = true;
                    value.lock_position = false;
                }
            }
            _ => {}
        }
    }
    let legacy_bytes = acadrust::DxfWriter::new(&legacy)
        .write_to_vec()
        .expect("acadrust writes the legacy lock fixture");
    let legacy_db = import(legacy_bytes);
    let block = legacy_db
        .block_by_name("TAGGED")
        .expect("the block imports");
    let (legacy_definition, _) = definition_of(&legacy_db, block.id);
    assert!(legacy_definition.flags.locked_position);
    let (_, legacy_values) = insert_of(&legacy_db);
    assert!(legacy_values[0].flags.locked_position);
    let legacy_export = export(&legacy_db);
    let acad = acadrust::DxfReader::from_reader(std::io::Cursor::new(legacy_export.clone()))
        .expect("the legacy export opens")
        .read()
        .expect("the legacy export parses");
    for entity in acad.entities() {
        match entity {
            EntityType::AttributeDefinition(definition) => {
                assert!(definition.lock_position);
                assert!(definition.flags.locked_position);
            }
            EntityType::Insert(insert) => {
                for value in &insert.attributes {
                    assert!(value.lock_position);
                    assert!(value.flags.locked_position);
                }
            }
            _ => {}
        }
    }
}

#[test]
fn a_mirrored_reference_reports_dropped_attribute_values_by_name() {
    let source = acadrust::DxfWriter::new(&fixture_document())
        .write_to_vec()
        .expect("acadrust writes the fixture DXF");
    let mut db = import(source);

    // A mirrored placement is the documented representation refusal: it cannot be
    // one INSERT record, so the reference explodes and its values have nowhere to
    // attach. The export must name that loss, not drop it silently.
    let mut mirrored = Transform3::identity();
    mirrored.matrix[0][0] = -1.0;
    let mirrored = Transform3::translation(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    })
    .matrix_mul(&mirrored);
    let id = insert_id_of(&db);
    let mut entity = db.entity(id).expect("the INSERT exists").clone();
    if let SemanticGeometry::Insert { transform, .. } = &mut entity.geometry {
        *transform = mirrored;
    }
    let mut transaction = db
        .begin_drawing_transaction("test: mirror reference", TransactionId(5))
        .expect("open a transaction");
    transaction.update_entity(entity).expect("stage the mirror");
    transaction.commit().expect("commit the mirror");

    let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
        database: &db,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: crate::export::DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the mirrored drawing exports (exploded)");
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.code == "export.insert.attributes_dropped"),
        "the dropped reference-owned values are named: {:?}",
        report.entries
    );
    // Internal consistency only: the exploded members are still written.
    assert!(!bytes.is_empty());
}

#[test]
fn backwards_and_upside_down_map_to_and_from_dxf_group_71_and_roundtrip() {
    fn export(db: &cad_db::DrawingDatabase) -> Vec<u8> {
        let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
            database: db,
            document_id: DocumentId(1),
            space: crate::export::ExportSpace::Model,
            format: crate::export::ExportFormat::DxfText,
            acis_version: crate::export::AcisVersion::default(),
            dxf_target: crate::export::DxfTarget::default(),
            limits: crate::export::ExportLimits::default(),
            units: None,
        })
        .expect("the drawing exports");
        assert!(
            report
                .entries
                .iter()
                .all(|entry| entry.code != "attribute_definition"),
            "the ATTDEF is written, not dropped: {:?}",
            report.entries
        );
        bytes
    }

    // 1) A source with both generation bits set imports into the two domain
    //    booleans on the definition and on the value.
    let mut doc = fixture_document();
    for entity in doc.entities_mut() {
        match entity {
            EntityType::AttributeDefinition(definition) => {
                definition.text_generation_flags = 0x2 | 0x4;
            }
            EntityType::Insert(insert) => {
                for value in &mut insert.attributes {
                    value.text_generation_flags = 0x2 | 0x4;
                }
            }
            _ => {}
        }
    }
    let source = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("acadrust writes the generation-flag fixture");
    let db = import(source);
    let block = db.block_by_name("TAGGED").expect("the block imports");
    let (definition, _) = definition_of(&db, block.id);
    assert!(definition.text.backwards);
    assert!(definition.text.upside_down);
    let (_, values) = insert_of(&db);
    assert_eq!(values.len(), 1);
    assert!(values[0].text.backwards);
    assert!(values[0].text.upside_down);

    // 2) The export writes both bits into group 71 of the ATTDEF and the ATTRIB
    //    records, and a re-import preserves the two booleans exactly.
    let bytes = export(&db);
    let acad = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("the exported DXF opens")
        .read()
        .expect("the exported DXF parses");
    let mut saw_definition = false;
    let mut saw_value = false;
    for entity in acad.entities() {
        match entity {
            EntityType::AttributeDefinition(definition) => {
                saw_definition = true;
                assert_eq!(definition.text_generation_flags, 0x6);
            }
            EntityType::Insert(insert) => {
                for value in &insert.attributes {
                    saw_value = true;
                    assert_eq!(value.text_generation_flags, 0x6);
                }
            }
            _ => {}
        }
    }
    assert!(saw_definition, "the exported ATTDEF record exists");
    assert!(saw_value, "the exported ATTRIB record exists");

    let round_trip = import(bytes);
    let block = round_trip
        .block_by_name("TAGGED")
        .expect("the block survives");
    let (definition_again, _) = definition_of(&round_trip, block.id);
    assert!(definition_again.text.backwards);
    assert!(definition_again.text.upside_down);
    assert_eq!(
        AttributeDefinition {
            source_handle: None,
            ..definition_again.clone()
        },
        AttributeDefinition {
            source_handle: None,
            ..definition.clone()
        }
    );
    let (_, values_again) = insert_of(&round_trip);
    assert_eq!(
        AttributeValue {
            source_handle: None,
            ..values_again[0].clone()
        },
        AttributeValue {
            source_handle: None,
            ..values[0].clone()
        }
    );

    // 3) The default source (group 71 = 0) imports both flags as false; the
    //    fixture's existing round-trip test also asserts full equality.
    let plain = import(
        acadrust::DxfWriter::new(&fixture_document())
            .write_to_vec()
            .expect("write plain fixture"),
    );
    let block = plain.block_by_name("TAGGED").expect("plain block");
    let (plain_definition, _) = definition_of(&plain, block.id);
    assert!(!plain_definition.text.backwards);
    assert!(!plain_definition.text.upside_down);
    let (_, plain_values) = insert_of(&plain);
    assert!(!plain_values[0].text.backwards);
    assert!(!plain_values[0].text.upside_down);
}

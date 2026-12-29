#[test]
pub(crate) fn a_family_shaped_container_imports_metadata_without_fake_geometry() {
    let bytes = family_container();
    assert_eq!(detect_format(&bytes), DrawingFormat::Ole);

    // The decode itself exposes the parsed family metadata, including the
    // skipped unnamed type and the Unknown-export family error recorded rather
    // than turned into a refusal.
    let decoded = decode_to_glb(bytes.clone(), &ImportLimits::default(), &|| false)
        .expect("a readable family decodes");
    assert!(!decoded.has_geometry, "the synthetic family has no bodies");
    assert_eq!(decoded.release_status, "experimental");
    let family = decoded.family.as_ref().expect("family metadata is present");
    assert_eq!(family.name, "synthetic family");
    assert_eq!(family.categories, vec!["Doors", "23.40.20.14.17"]);
    assert_eq!(family.omniclass.as_deref(), Some("23.40.20.14.17"));
    assert_eq!(family.taxonomies.len(), 1);
    assert_eq!(family.types.len(), 2, "only named types are kept");
    assert_eq!(family.skipped_unnamed_types, 1);
    assert!(
        decoded
            .semantics
            .definitions()
            .iter()
            .all(|row| row.kind() == cad_db::BimDefinitionKind::Type),
        "family definitions are type rows"
    );

    let drawing = RvtImporter::new()
        .import(&request(bytes), &|| false)
        .expect("a readable family imports as metadata");
    assert_eq!(
        drawing.database.entities().count(),
        0,
        "metadata-only import must not invent geometry"
    );
    assert!(
        drawing.report.capabilities.is_empty(),
        "no geometry type key was inserted"
    );
    let cad_domain::Completeness::Partial(reasons) = &drawing.report.completeness else {
        panic!("metadata-only family import must be Partial");
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason == DIAG_FAMILY_METADATA_ONLY),
        "{reasons:?}"
    );
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    for expected in [
        DIAG_FAMILY_METADATA,
        DIAG_FAMILY_METADATA_ONLY,
        DIAG_BIM_UNVERIFIED,
    ] {
        assert!(codes.contains(&expected), "missing {expected}: {codes:?}");
    }

    let family_id = "type:rvt-family:synthetic family:Type One";
    let Some(cad_db::BimDefinition::Type {
        name,
        class,
        category,
        psets,
        source,
        ..
    }) = drawing
        .database
        .bim_definitions()
        .iter()
        .find(|row| row.id() == family_id)
    else {
        panic!("type row {family_id} is stored");
    };
    assert_eq!(name, "Type One");
    assert_eq!(class.as_deref(), Some("FamilyType"));
    assert_eq!(category.as_deref(), Some("Doors"));
    assert_eq!(source.connector, "rvt");
    let pset = |set_name: &str| {
        psets
            .iter()
            .find(|set| set.name == set_name)
            .unwrap_or_else(|| panic!("pset {set_name} is stored"))
    };
    let family_set = pset("Family");
    fn value<'a>(set: &'a cad_db::BimPropertySet, name: &str) -> Option<&'a cad_db::BimValue> {
        set.properties
            .iter()
            .find(|property| property.name == name)
            .map(|property| &property.value)
    }
    assert_eq!(
        value(family_set, "Name"),
        Some(&cad_db::BimValue::Text("synthetic family".into()))
    );
    assert_eq!(
        value(family_set, "Categories"),
        Some(&cad_db::BimValue::Text("Doors, 23.40.20.14.17".into()))
    );
    assert_eq!(
        value(family_set, "OmniClass"),
        Some(&cad_db::BimValue::Text("23.40.20.14.17".into()))
    );
    assert_eq!(
        value(family_set, "Taxonomies"),
        Some(&cad_db::BimValue::Text("Synthetic: Test Family".into()))
    );
    assert_eq!(
        value(pset("Revit Type Parameters"), "Width"),
        Some(&cad_db::BimValue::Text("600.00".into()))
    );
    let metadata = pset("Revit Type Parameter Metadata");
    assert_eq!(
        value(metadata, "Width.displayName"),
        Some(&cad_db::BimValue::Text("Width (mm)".into()))
    );
    assert_eq!(
        value(metadata, "Width.typeOfParameter"),
        Some(&cad_db::BimValue::Text("Length".into()))
    );
    assert_eq!(
        value(metadata, "Width.units"),
        Some(&cad_db::BimValue::Text("mm".into()))
    );
    assert_eq!(
        value(metadata, "Width.kind"),
        Some(&cad_db::BimValue::Text("system".into()))
    );

    let second_id = "type:rvt-family:synthetic family:Type Two";
    let Some(cad_db::BimDefinition::Type { psets, .. }) = drawing
        .database
        .bim_definitions()
        .iter()
        .find(|row| row.id() == second_id)
    else {
        panic!("type row {second_id} is stored");
    };
    let parameters = psets
        .iter()
        .find(|set| set.name == "Revit Type Parameters")
        .expect("second type parameters");
    assert_eq!(
        parameters
            .properties
            .iter()
            .find(|property| property.name == "Material")
            .map(|property| &property.value),
        Some(&cad_db::BimValue::Text("Steel".into()))
    );
    assert_eq!(
        parameters
            .properties
            .iter()
            .find(|property| property.name == "Width")
            .map(|property| &property.value),
        Some(&cad_db::BimValue::Text("900.00".into()))
    );
}
#[test]
pub(crate) fn a_family_with_unreadable_part_atom_is_still_refused() {
    // Invalid UTF-8 makes `PartAtom::from_bytes` fail, so neither the type
    // table nor the raw `<A:family>` signal can be read; the byte-level family
    // evidence is the PartAtom stream itself.
    let bytes = family_container_with_atom(&[0xFF, 0xFE, 0x00]);
    let error = import_error(&request(bytes));
    match error {
        CadError::Unsupported(message) => {
            assert!(message.contains(FAMILY_NO_GEOMETRY), "{message}");
            assert!(message.contains(".rfa/.rft"), "{message}");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_ole_container_without_revit_streams_is_not_a_revit_file() {
    let bytes = cfb_with(&[("Contents", b"not revit")]);
    let error = import_error(&request(bytes));
    match error {
        CadError::CorruptData(message) => assert!(message.contains(NOT_A_REVIT_FILE), "{message}"),
        other => panic!("expected CorruptData, got {other:?}"),
    }
}
/// `PartAtom` is family metadata, not a project invariant.
///
/// The Autodesk Revit 2024 basic sample project
/// (`racbasicsampleproject.rvt`) contains `ProjectInformation`,
/// `Global`, `ElemTable`, `PartitionTable`, `History`, `Contents`, `Formats`,
/// `RevitPreview4.0`, `TransmissionData`, `BasicFileInfo`,
/// `DocumentIncrementTable` and `ContentDocuments` — and **no** `PartAtom`.
/// Requiring all twelve of `rvt`'s "invariant" streams rejected a genuine
/// Autodesk project. Missing any other stream stays fatal.
#[test]
pub(crate) fn a_project_without_part_atom_is_readable_but_a_missing_elem_table_is_not() {
    assert!(
        crate::decode::fatal_missing_streams(vec!["PartAtom"], true).is_empty(),
        "a project may omit PartAtom"
    );
    assert_eq!(
        crate::decode::fatal_missing_streams(vec!["PartAtom"], false),
        vec!["PartAtom"],
        "a family without PartAtom is still suspicious"
    );
    assert_eq!(
        crate::decode::fatal_missing_streams(vec!["PartAtom", "ElemTable"], true),
        vec!["ElemTable"],
        "only PartAtom is excused, on projects only"
    );
}

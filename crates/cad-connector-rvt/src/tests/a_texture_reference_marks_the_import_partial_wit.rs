#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_texture_reference_marks_the_import_partial_with_its_own_code() {
    let req = request(fixture("upstream-metadata-scaffold-2024-no-geometry.rvt"));
    let mut import =
        cad_connector_core::MeshImport::new(&req, RVT_MESH_TYPE_KEY).expect("scaffold import");
    let object = import.reserve_object().expect("reserve an object");
    import
        .push_mesh(
            object,
            cad_domain::Mesh {
                vertices: vec![
                    cad_domain::Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    cad_domain::Point3 {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    cad_domain::Point3 {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    },
                ],
                triangles: vec![[0, 1, 2]],
                ..cad_domain::Mesh::default()
            },
            cad_db::EntityColor::ByLayer,
        )
        .expect("push a triangle");
    let scene = GlbScene {
        texture_references: 2,
        ..GlbScene::default()
    };
    record_scene(&mut import, &scene);
    let outcome = import.finish().expect("finish the import");
    assert!(
        matches!(outcome.completeness, cad_domain::Completeness::Partial(_)),
        "an unimported texture must not claim Complete"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == DIAG_TEXTURE_NOT_IMPORTED),
        "the texture loss is named: {:?}",
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>()
    );
}

// ---- Unit 2: glTF material colours ---------------------------------------
#[test]
pub(crate) fn linear_base_colours_use_the_srgb_transfer_function() {
    // `rvt` linearises its sRGB materials (`src/ifc/gltf.rs:828-836`); this is
    // the exact inverse, not a `powf(1.0 / 2.2)` shortcut.
    assert_eq!(linear_to_srgb_byte(0.0), 0);
    assert_eq!(linear_to_srgb_byte(1.0), 255);
    // sRGB 128 encodes from linear 0.2158605. The often-quoted 0.2140 is
    // slightly below the midpoint (it encodes to 127.49) and rounds to 127.
    assert_eq!(linear_to_srgb_byte(0.215_860_5), 128);
    assert_eq!(linear_to_srgb_byte(0.2140), 127);
    // The linear toe: 0.0031308 is the largest linear value in the linear part.
    assert_eq!(linear_to_srgb_byte(0.003_130_8), 10);
    // Out-of-range inputs clamp instead of wrapping; callers reject them first.
    assert_eq!(linear_to_srgb_byte(-1.0), 0);
    assert_eq!(linear_to_srgb_byte(2.0), 255);
}
#[test]
pub(crate) fn an_exporter_chosen_opacity_is_stored_and_counted() {
    // When the exporter chooses an alpha (a category default, or any future
    // upstream rule) it marks `extras.alphaSource = "rvt-rs"`. The reader still
    // stores the opacity but counts it, so the import report can say the
    // opacity was chosen rather than read.
    let (mut json, bin) = glb_parts(&materials_glb_fixture());
    json["materials"][1]["extras"] = json!({
        "colourSource": "rvt-rs",
        "alphaSource": "rvt-rs",
    });
    let scene = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect("the GLB with material extras reads");
    let blend = placed(&scene, "blend");
    match blend.opacity {
        Some(opacity) => assert!((opacity - 0.5).abs() < f32::EPSILON, "{opacity}"),
        None => panic!("a chosen BLEND opacity must still be stored"),
    }
    assert_eq!(scene.alpha_chosen, 1, "one mesh took a chosen opacity");

    // The committed fixture carries no extras: the same alpha is the file's
    // own, and nothing is counted as chosen.
    let plain = read_glb(&materials_glb_fixture(), &ImportLimits::default(), &|| {
        false
    })
    .expect("the committed materials GLB reads");
    assert_eq!(plain.alpha_chosen, 0);

    // A `file` alpha is never reported as chosen.
    let (mut json, bin) = glb_parts(&materials_glb_fixture());
    json["materials"][1]["extras"] = json!({"alphaSource": "file"});
    let file_alpha = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect("the GLB with a file alpha reads");
    assert_eq!(file_alpha.alpha_chosen, 0);
}
#[test]
pub(crate) fn materials_become_srgb_colour_opacity_or_bylayer() {
    let scene = read_glb(&materials_glb_fixture(), &ImportLimits::default(), &|| {
        false
    })
    .expect("the synthetic materials GLB reads");
    assert_eq!(scene.meshes.len(), 4, "one entity per node/mesh instance");

    for placed in &scene.meshes {
        assert_mesh_invariants(&placed.mesh);
        // Colour is stored on the entity, never baked per vertex: the mesh
        // channel stays empty (`Mesh` has no UV/texture either).
        assert!(
            placed.mesh.colors.is_empty(),
            "{:?} must not bake a per-vertex colour",
            placed.name
        );
    }

    // sRGB (200, 100, 50) linearised by rvt and converted back byte-exactly.
    let opaque = placed(&scene, "opaque");
    assert_eq!(opaque.color, Some([200, 100, 50]));
    assert_eq!(
        opaque.opacity, None,
        "alpha 1.0 stays opaque, no explicit value"
    );

    // alpha 0.5 under alphaMode BLEND -> explicit opacity 0.5 (not transparency).
    let blend = placed(&scene, "blend");
    assert_eq!(blend.color, Some([30, 144, 255]));
    match blend.opacity {
        Some(opacity) => assert!((opacity - 0.5).abs() < f32::EPSILON, "{opacity}"),
        None => panic!("a BLEND material with alpha 0.5 must store an opacity"),
    }

    // No material at all: keep the current ByLayer behaviour, invent nothing.
    let plain = placed(&scene, "plain");
    assert_eq!(plain.color, None);
    assert_eq!(plain.opacity, None);

    // One mesh, two primitives, two materials: the merged entity keeps ByLayer
    // (picking one material would recolour the other primitive's triangles) and
    // the loss is counted instead of hidden.
    let conflict = placed(&scene, "conflict");
    assert_eq!(conflict.color, None);
    assert_eq!(conflict.opacity, None);
    assert_eq!(
        conflict.mesh.triangles.len(),
        4,
        "both primitives' geometry survives the merge"
    );
    assert_eq!(scene.material_losses.conflicting, 1);
    assert_eq!(scene.material_losses.index_out_of_range, 0);
    assert_eq!(scene.material_losses.non_finite, 0);
    assert_eq!(scene.material_losses.out_of_range, 0);
}
#[test]
pub(crate) fn an_out_of_range_material_index_is_refused_at_parse_without_panicking() {
    // `gltf` 1.4.1's `Primitive::material()` unwraps the index, so this reader
    // never calls it. `Gltf::from_slice` rejects the file up front instead:
    // a corrupt internal GLB is refused whole (same rule as a triangle index),
    // never silently degraded and never an abort.
    let (mut json, bin) = glb_parts(&materials_glb_fixture());
    json["meshes"][0]["primitives"][0]["material"] = json!(99);
    let error = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect_err("an out-of-range material index is refused, not guessed");
    match error {
        CadError::CorruptData(message) => {
            assert!(message.contains(GLB_INVALID), "{message}");
            assert!(message.contains("Index out of bounds"), "{message}");
        }
        other => panic!("expected CorruptData, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_out_of_range_base_color_factor_keeps_bylayer() {
    let (mut json, bin) = glb_parts(&materials_glb_fixture());
    json["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([1.5, 0.0, 0.0, 1.0]);
    let scene = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect("an out-of-range factor is a loss, not a refusal");
    // Never clamped into a plausible red.
    assert_eq!(placed(&scene, "opaque").color, None);
    // Both primitives that name material 0 lose it (the opaque node and the
    // conflict mesh's first primitive), and the conflict is then reported too.
    assert_eq!(scene.material_losses.out_of_range, 2);
    assert_eq!(scene.material_losses.conflicting, 1);
}
#[test]
pub(crate) fn a_non_finite_base_color_factor_keeps_bylayer() {
    let mut losses = MaterialLosses::default();
    assert!(validate_factor([f32::NAN, 0.0, 0.0, 1.0], &mut losses).is_none());
    assert!(validate_factor([0.0, f32::INFINITY, 0.0, 1.0], &mut losses).is_none());
    assert_eq!(losses.non_finite, 2);
    assert_eq!(losses.out_of_range, 0);
    // A valid factor converts; alpha comes back untouched.
    let (color, alpha) = validate_factor([1.0, 1.0, 1.0, 0.25], &mut losses).unwrap();
    assert_eq!(color, [255, 255, 255]);
    assert_eq!(alpha, 0.25);
}
#[test]
pub(crate) fn material_losses_become_stable_diagnostics() {
    let (mut json, bin) = glb_parts(&materials_glb_fixture());
    json["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([1.5, 0.0, 0.0, 1.0]);
    let scene = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .unwrap();

    let mut import = MeshImport::new(&request(Vec::new()), RVT_MESH_TYPE_KEY).unwrap();
    record_scene(&mut import, &scene);
    let outcome = import.finish().unwrap();
    let material: Vec<&cad_domain::Diagnostic> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == DIAG_MATERIAL_IGNORED)
        .collect();
    assert_eq!(material.len(), 2, "one per loss reason: range and conflict");
    assert!(
        material
            .iter()
            .any(|diagnostic| diagnostic.message.contains("outside glTF's [0, 1] range")),
        "{:?}",
        material.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    assert!(
        material
            .iter()
            .any(|diagnostic| diagnostic.message.contains("different materials")),
        "the conflicting-materials case must be reported, not hidden"
    );
    // The colour loss does not change the completeness flag by itself; the
    // preview reason already makes every successful RVT import Partial.
    assert_eq!(outcome.completeness, cad_domain::Completeness::Complete);
}
#[test]
pub(crate) fn a_glb_without_materials_keeps_every_entity_bylayer() {
    // The original two-node fixture has no materials array at all.
    let scene = read_glb(&glb_fixture(), &ImportLimits::default(), &|| false).unwrap();
    for placed in &scene.meshes {
        assert_eq!(placed.color, None);
        assert_eq!(placed.opacity, None);
        // No material means no declared PBR either: never a spec default.
        assert_eq!(placed.mesh.pbr, None);
    }
    assert!(scene.material_losses.is_empty());
    assert_eq!(scene.pbr_meshes, 0);
    assert_eq!(scene.pbr_ignored, 0);
}

// ---- Unit 1: rvt -> GLB --------------------------------------------------
#[test]
pub(crate) fn the_rvt_scaffold_decodes_to_an_empty_glb_without_claiming_geometry() {
    let limits = ImportLimits::default();
    let decoded = decode_to_glb(
        fixture("upstream-metadata-scaffold-2024-no-geometry.rvt"),
        &limits,
        &|| false,
    )
    .expect("the upstream scaffold opens");
    assert!(!decoded.has_geometry);
    assert_eq!(decoded.building_elements, 0);
    assert_eq!(decoded.geometry_elements, 0);
    assert_eq!(decoded.confidence_level, "scaffold");
    assert_eq!(decoded.release_status, "partial", "2024 in rvt's matrix");
    assert!(decoded.glb.starts_with(b"glTF"));
    let scene = read_glb(&decoded.glb, &limits, &|| false).expect("the empty GLB parses");
    assert!(scene.meshes.is_empty(), "a scaffold has no drawable node");
}
#[test]
pub(crate) fn the_rvt_scaffold_import_is_an_explicit_refusal_not_an_empty_success() {
    let error = import_error(&request(fixture(
        "upstream-metadata-scaffold-2024-no-geometry.rvt",
    )));
    match error {
        CadError::Unsupported(message) => {
            assert!(message.contains(NO_GEOMETRY), "{message}");
            assert!(message.contains("metadata/scaffold"), "{message}");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn progress_reports_reading_then_parsing_before_the_no_geometry_refusal() {
    // A successful RVT import needs a project with bodies, which no committed
    // fixture has. The reachable phases still prove the progress plumbing: the
    // refusal happens after Reading and Parsing, never with fabricated counts.
    let phases = std::cell::RefCell::new(Vec::new());
    let sink = |progress: ImportProgress| phases.borrow_mut().push(progress.phase);
    let result = RvtImporter::new().import_with_progress(
        &request(fixture("upstream-metadata-scaffold-2024-no-geometry.rvt")),
        &|| false,
        &sink,
    );
    assert!(result.is_err(), "the scaffold must refuse");
    assert_eq!(
        &*phases.borrow(),
        &[ImportPhase::Reading, ImportPhase::Parsing]
    );
}
#[test]
pub(crate) fn decode_cancellation_is_honoured_before_the_rvt_run() {
    let error = decode_to_glb(
        fixture("upstream-metadata-scaffold-2024-no-geometry.rvt"),
        &ImportLimits::default(),
        &|| true,
    )
    .expect_err("cancelled before decode");
    assert!(matches!(error, CadError::Cancelled));
}

// ---- Family refusal ------------------------------------------------------
#[test]
pub(crate) fn family_classification_uses_byte_signals() {
    assert_eq!(classify_document(false, 3, false), DocumentKind::Family);
    assert_eq!(classify_document(true, 3, false), DocumentKind::Family);
    assert_eq!(classify_document(false, 0, true), DocumentKind::Family);
    assert_eq!(classify_document(true, 0, false), DocumentKind::Project);
    // A project whose ProjectInformation stream is unreadable is not silently
    // declared a family; it is decoded and refused only if it has no bodies.
    assert_eq!(classify_document(false, 0, false), DocumentKind::Unknown);
    assert!(part_atom_declares_family_table("<entry><A:family>"));
    assert!(part_atom_declares_family_table("<a:family>"));
    assert!(!part_atom_declares_family_table("<entry><title>x</title>"));
}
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

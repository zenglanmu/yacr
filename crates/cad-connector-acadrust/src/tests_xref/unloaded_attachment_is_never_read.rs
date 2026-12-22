#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn unloaded_attachment_is_never_read() {
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "base.dxf",
            unloaded: true,
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let source = Arc::new(MemorySource::new(&[(
        "base.dxf",
        dxf_bytes(&reference_line_doc("0", 0.0)),
    )]));
    let drawing = run_import(&document, Some(Arc::new(options(Arc::clone(&source)))))
        .expect("import succeeds");
    assert_eq!(
        reference(&drawing, "BASE").status,
        ExternalReferenceStatus::Unloaded
    );
    assert!(has_diagnostic(&drawing, "import.xref_unloaded"));
    assert_eq!(source.read_count(), 0);
}
#[test]
pub(crate) fn depth_nine_is_refused_before_reading() {
    // Host -> level0 -> ... -> level8. The attachment inside level8 is at depth
    // 9 and must be refused before its file is read (level9 is not supplied).
    let mut files = Vec::new();
    for level in 0..=8 {
        let mut document = acadrust::CadDocument::new();
        add_xref_block(
            &mut document,
            "next",
            XrefSpec {
                path: &format!("level{}.dxf", level + 1),
                ..XrefSpec::default()
            },
        );
        add_model_insert(&mut document, "next", acadrust::types::Vector3::ZERO);
        files.push((format!("level{level}.dxf"), dxf_bytes(&document)));
    }
    let source = Arc::new(MemorySource::from_owned(files));
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "level0.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let options =
        options(Arc::clone(&source)).with_max_depth(ResourceLimits::default().max_xref_depth);
    let drawing = run_import(&document, Some(Arc::new(options))).expect("import succeeds");

    let depth = drawing
        .database
        .external_references()
        .find(|reference| reference.status == ExternalReferenceStatus::DepthExceeded)
        .expect("the depth-9 attachment is recorded");
    assert_eq!(depth.depth, 9, "{depth:?}");
    assert!(has_diagnostic(&drawing, "import.xref_depth"));
    // The refused file was never requested: only level0..level8 were read.
    assert_eq!(source.read_count(), 9);
}
#[test]
pub(crate) fn total_byte_budget_is_enforced_before_parse() {
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let bytes = dxf_bytes(&reference_line_doc("0", 0.0));
    let source = Arc::new(MemorySource::new(&[("base.dxf", bytes)]));
    // The public struct-literal shape is part of the host contract; this keeps
    // private session fields from sneaking back into the public struct.
    let options = XrefOptions {
        source: source.clone(),
        drawing_dir: PathBuf::from(DIR),
        roots: Vec::new(),
        max_depth: ResourceLimits::default().max_xref_depth,
        total_bytes_budget: 16,
        visretain_mode: 0,
        xref_override: false,
    };
    let drawing = run_import(&document, Some(Arc::new(options))).expect("import succeeds");
    assert_eq!(
        reference(&drawing, "BASE").status,
        ExternalReferenceStatus::Unsupported
    );
    assert!(has_diagnostic(&drawing, "import.xref_budget"));
    assert_eq!(source.read_count(), 1);
}

// ---------------------------------------------------------------------------
// Loaded merge
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn loaded_xref_merges_model_members_and_namespaces_layers() {
    let document = host_with_xref(
        "XREF",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::new(10.0, 10.0, 0.0),
    );
    let source = Arc::new(MemorySource::new(&[(
        "base.dxf",
        dxf_bytes(&reference_line_doc("0", 0.0)),
    )]));
    let drawing = run_import(&document, Some(Arc::new(options(source)))).expect("import succeeds");

    let reference = reference(&drawing, "XREF");
    assert_eq!(reference.status, ExternalReferenceStatus::Loaded);
    assert!(reference.resolved_path.is_some());

    // Referenced model content becomes a member of the host xref block.
    let block = block_named(&drawing, "XREF");
    assert_eq!(block.entities.len(), 1, "{block:?}");
    let member = entity(&drawing, block.entities[0]);
    assert!(matches!(member.space, SpaceId::Block(id) if id == block.id));
    assert!(matches!(
        member.geometry,
        SemanticGeometry::Line { start, end }
            if (start.x).abs() < 1e-9 && (end.x - 1.0).abs() < 1e-9
    ));

    // The host INSERT expands the block at its insertion point, so the bounds
    // include the referenced line translated to x = 10.
    let (min, max) = drawing.database.bounds().expect("bounds");
    assert!((min.x - 10.0).abs() < 1e-6, "{min:?} {max:?}");

    // Xref-dependent layer row exists and carries the flag.
    let layer = drawing
        .database
        .layers()
        .find(|layer| layer.name == "XREF|0")
        .expect("namespaced xref layer");
    assert!(drawing.database.layer_attributes(layer.id).xref_dependent);
}
#[test]
pub(crate) fn empty_referenced_model_is_loaded_with_an_informational_diagnostic() {
    let document = host_with_xref(
        "EMPTY",
        XrefSpec {
            path: "empty.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    // A real drawing with a block definition but no model-space entity.
    let mut referenced = acadrust::CadDocument::new();
    let block = add_block(&mut referenced, "ONLY_BLOCK");
    add_block_line(&mut referenced, block, "0", 0.0);
    let source = Arc::new(MemorySource::new(&[("empty.dxf", dxf_bytes(&referenced))]));
    let drawing = run_import(&document, Some(Arc::new(options(source)))).expect("import succeeds");
    assert_eq!(
        reference(&drawing, "EMPTY").status,
        ExternalReferenceStatus::Loaded
    );
    assert!(has_diagnostic(&drawing, "import.xref_empty"));
    assert_eq!(block_named(&drawing, "EMPTY").entities.len(), 0);
}
#[test]
pub(crate) fn host_layer_override_wins_over_referenced_attributes() {
    let mut document = host_with_xref(
        "XREF",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    // A pre-existing xref-dependent host row with the target name and a red
    // colour. It must be reused unchanged (VISRETAIN-like host wins).
    add_layer(&mut document, "XREF|0", acadrust::Color::Index(1));
    document
        .layers
        .get_mut("XREF|0")
        .expect("host override layer")
        .flags
        .xref_dependent = true;

    let source = Arc::new(MemorySource::new(&[(
        "base.dxf",
        dxf_bytes(&reference_line_doc("0", 0.0)),
    )]));
    let drawing = run_import(&document, Some(Arc::new(options(source)))).expect("import succeeds");

    let overrides: Vec<_> = drawing
        .database
        .layers()
        .filter(|layer| layer.name == "XREF|0")
        .collect();
    assert_eq!(overrides.len(), 1, "the host row is reused, not duplicated");
    let attributes = drawing.database.layer_attributes(overrides[0].id);
    assert!(attributes.xref_dependent);
    assert_eq!(
        attributes.color.rgb,
        [255, 0, 0],
        "host colour is preserved"
    );
}
#[test]
pub(crate) fn non_xref_host_layer_with_the_target_name_is_reused_not_duplicated() {
    let mut document = host_with_xref(
        "XREF",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    // Same target name as the spliced referenced layer, but *not* marked
    // xref-dependent: the host row is still the override, never a duplicate.
    add_layer(&mut document, "XREF|0", acadrust::Color::Index(1));

    let source = Arc::new(MemorySource::new(&[(
        "base.dxf",
        dxf_bytes(&reference_line_doc("0", 0.0)),
    )]));
    let drawing = run_import(&document, Some(Arc::new(options(source)))).expect("import succeeds");

    let rows: Vec<_> = drawing
        .database
        .layers()
        .filter(|layer| layer.name == "XREF|0")
        .collect();
    assert_eq!(rows.len(), 1, "never two rows with the same name");
    assert_eq!(
        drawing.database.layer_attributes(rows[0].id).color.rgb,
        [255, 0, 0],
        "the host row attributes win"
    );
    assert!(
        has_diagnostic(&drawing, "import.xref_layer_collision"),
        "{:?}",
        drawing.report.diagnostics
    );
}
#[test]
pub(crate) fn insert_to_unloaded_xref_is_missing_with_a_stable_message() {
    let mut document = acadrust::CadDocument::new();
    add_xref_block(
        &mut document,
        "BASE",
        XrefSpec {
            path: "base.dxf",
            unloaded: true,
            ..XrefSpec::default()
        },
    );
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: Some(Arc::new(options(Arc::new(MemorySource::new(&[]))))),
    };
    let mut builder = ImporterBuilder::new(
        &request,
        &document,
        ReadStats::default(),
        compute_identity(&[]),
    );
    builder.read_blocks().expect("read blocks");
    let insert = acadrust::entities::Insert::new("BASE", acadrust::types::Vector3::ZERO);
    let (_geometry, completeness) = builder.insert_semantics(&insert);
    match completeness {
        Completeness::Missing(reasons) => {
            assert!(
                reasons.iter().any(|reason| reason.contains("xref 'BASE'")),
                "{reasons:?}"
            );
            assert!(
                reasons.iter().any(|reason| reason.contains("unloaded")),
                "{reasons:?}"
            );
        }
        other => panic!("expected Missing, got {other:?}"),
    }
}
#[test]
pub(crate) fn insert_to_a_missing_xref_is_missing_after_resolution() {
    let mut document = acadrust::CadDocument::new();
    add_xref_block(
        &mut document,
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
    );
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: Some(Arc::new(options(Arc::new(MemorySource::failing())))),
    };
    let mut builder = ImporterBuilder::new(
        &request,
        &document,
        ReadStats::default(),
        compute_identity(&[]),
    );
    builder.read_blocks().expect("read blocks");
    // Production order: entities are classified before xref resolution, so the
    // pending placeholder must not be treated as a missing reference then.
    builder.read_entities().expect("read entities");
    builder.resolve_xrefs().expect("resolve refs");
    let insert = acadrust::entities::Insert::new("BASE", acadrust::types::Vector3::ZERO);
    match builder.insert_semantics(&insert).1 {
        Completeness::Missing(reasons) => {
            assert!(
                reasons.iter().any(|reason| reason.contains("missing")),
                "{reasons:?}"
            );
        }
        other => panic!("expected Missing, got {other:?}"),
    }
}
#[test]
pub(crate) fn insert_to_an_xref_without_a_loader_is_missing() {
    let mut document = acadrust::CadDocument::new();
    add_xref_block(
        &mut document,
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
    );
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let mut builder = ImporterBuilder::new(
        &request,
        &document,
        ReadStats::default(),
        compute_identity(&[]),
    );
    builder.read_blocks().expect("read blocks");
    let insert = acadrust::entities::Insert::new("BASE", acadrust::types::Vector3::ZERO);
    match builder.insert_semantics(&insert).1 {
        Completeness::Missing(reasons) => {
            assert!(
                reasons
                    .iter()
                    .any(|reason| reason.contains("browser-unavailable")),
                "{reasons:?}"
            );
        }
        other => panic!("expected Missing, got {other:?}"),
    }
}

#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn request(key: &str) -> ResourceRequest {
    ResourceRequest {
        document: DocumentId(1),
        key: ResourceKey::sanitize(key),
        kind: ResourceKind::FontShx,
    }
}
#[test]
pub(crate) fn rejects_absolute_and_traversal_references() {
    assert!(!is_safe_reference("/etc/passwd"));
    assert!(!is_safe_reference("C:\\Windows\\font.ttf"));
    assert!(!is_safe_reference("../../secret.ttf"));
    assert!(!is_safe_reference("http://example.com/x.shx"));
    assert!(is_safe_reference("romans.shx"));
    assert!(is_safe_reference("fonts/simplex.shx"));
}
#[test]
pub(crate) fn sanitize_strips_directories_and_lowercases() {
    assert_eq!(bare_name("fonts/simplex.shx"), "simplex.shx");
    assert_eq!(
        ResourceKey::sanitize("dir/Romans.SHX").as_str(),
        "romans.shx"
    );
}
#[test]
pub(crate) fn image_key_preserves_the_relative_path_and_avoids_bare_name_collisions() {
    // Two references that share a bare file name must not collide.
    let a = image_resource_key("a/logo.png").unwrap();
    let b = image_resource_key("b/logo.png").unwrap();
    assert_eq!(a.as_str(), "a/logo.png");
    assert_eq!(b.as_str(), "b/logo.png");
    assert_ne!(a, b);
    // The old bare-name key is exactly what collapsed them together.
    assert_eq!(
        ResourceKey::sanitize("a/logo.png"),
        ResourceKey::sanitize("b/logo.png")
    );

    // Normalisation: trim, fold backslashes, strip a leading `./`, lowercase.
    assert_eq!(
        image_resource_key("  .\\Textures\\Logo.PNG  ")
            .unwrap()
            .as_str(),
        "textures/logo.png"
    );
    assert_eq!(
        image_resource_key("./nested/Logo.PNG").unwrap().as_str(),
        "nested/logo.png"
    );
    // Empty and `.` segments are canonicalised away, never kept verbatim.
    assert_eq!(
        image_resource_key("a//./Textures/./Logo.PNG")
            .unwrap()
            .as_str(),
        "a/textures/logo.png"
    );

    // Empty and unsafe references produce no key at all.
    for unsafe_reference in [
        "",
        "   ",
        ".",
        "../secret.png",
        "a/../b.png",
        "/etc/passwd",
        "C:\\logo.png",
        "http://example.com/logo.png",
        "a/\u{1}b.png",
    ] {
        assert_eq!(
            image_resource_key(unsafe_reference),
            None,
            "accepted unsafe image reference: {unsafe_reference:?}"
        );
    }
}
#[test]
pub(crate) fn decoded_image_cache_keeps_two_paths_with_the_same_file_name_separately() {
    let mut cache = DecodedImageCache::new();
    let image = decode_image(&encode_png(1, 1, &[1, 2, 3, 4]), &ResourceLimits::default()).unwrap();
    let a = image_resource_key("a/logo.png").unwrap();
    let b = image_resource_key("b/logo.png").unwrap();
    cache
        .insert(a.clone(), image.clone(), &ResourceLimits::default())
        .unwrap();
    cache
        .insert(b.clone(), image.clone(), &ResourceLimits::default())
        .unwrap();
    assert_eq!(cache.len(), 2);
    assert!(cache.get(&a).is_some());
    assert!(cache.get(&b).is_some());
}
#[test]
pub(crate) fn chain_follows_priority_order() {
    let mut user = MapResolver::new(ResourceLimits::default());
    user.grant("romans.shx", Arc::from(b"user".to_vec()), "user pack")
        .unwrap();
    let mut bundled = MapResolver::new(ResourceLimits::default());
    bundled
        .grant("romans.shx", Arc::from(b"bundled".to_vec()), "bundled")
        .unwrap();
    let empty = MapResolver::new(ResourceLimits::default());
    let chain = ResolverChain {
        user_pack: Some(&user),
        document_map: Some(&empty),
        bundled: Some(&bundled),
    };
    let data = chain.resolve(&request("romans.shx")).unwrap();
    assert_eq!(&*data.bytes, b"user");
}
#[test]
pub(crate) fn missing_resource_is_reported_not_faked() {
    let empty = MapResolver::new(ResourceLimits::default());
    assert!(empty.resolve(&request("missing.shx")).is_err());
    assert!(PendingResourceResolver.resolve(&request("x.shx")).is_err());
}
#[test]
pub(crate) fn unsafe_grant_is_rejected() {
    let mut r = MapResolver::new(ResourceLimits::default());
    assert!(r
        .grant("../evil.shx", Arc::from(b"x".to_vec()), "x")
        .is_err());
}
pub(crate) const CATALOG: &str = r#"[
        { "file": "simplex.shx", "name": ["simplex"], "type": "shx" },
        { "file": "@extfont2.shx", "name": ["@extfont2"], "type": "shx", "encoding": "shift-jis" },
        { "file": "AMGDT DWE Edits.shx", "name": ["AMGDT DWE Edits"], "type": "shx" },
        { "file": "simsun.woff", "name": ["SimSun", "宋体"], "type": "mesh" }
    ]"#;
#[test]
pub(crate) fn font_catalog_parses_and_indexes_by_name_file_and_stem() {
    let catalog = FontCatalog::from_json(CATALOG).unwrap();
    assert_eq!(catalog.len(), 4);
    // By declared name, case-insensitively and with a directory prefix.
    assert_eq!(catalog.get("Simplex").unwrap().file, "simplex.shx");
    assert_eq!(
        catalog.get("fonts/SIMPLEX.SHX").unwrap().file,
        "simplex.shx"
    );
    // By file name.
    assert_eq!(catalog.get("simsun.woff").unwrap().kind, FontKind::Mesh);
    // By file stem.
    assert_eq!(catalog.get("simsun").unwrap().file, "simsun.woff");
    // Unknown fonts resolve to nothing rather than a fabricated face.
    assert!(catalog.get("no-such-font").is_none());
}
#[test]
pub(crate) fn font_catalog_records_kind_and_encoding() {
    let catalog = FontCatalog::from_json(CATALOG).unwrap();
    let ext = catalog.get("@extfont2").unwrap();
    assert_eq!(ext.kind, FontKind::Shx);
    assert_eq!(ext.encoding.as_deref(), Some("shift-jis"));
    let sun = catalog.get("宋体").unwrap();
    assert_eq!(sun.kind, FontKind::Mesh);
}
#[test]
pub(crate) fn font_urls_encode_spaces_and_default_to_the_mlightcad_catalog() {
    let catalog = FontCatalog::from_json(CATALOG).unwrap();
    let face = catalog.get("AMGDT DWE Edits").unwrap();
    assert_eq!(
        default_font_url(face),
        "https://cdn.jsdelivr.net/gh/mlightcad/cad-data@main/fonts/AMGDT%20DWE%20Edits.shx"
    );
    let plain = catalog.get("simplex").unwrap();
    assert_eq!(
        face_url("https://example.com/f/", plain),
        "https://example.com/f/simplex.shx"
    );
}
#[test]
pub(crate) fn malformed_font_catalog_is_rejected() {
    assert!(FontCatalog::from_json("not json").is_err());
    assert!(FontCatalog::from_json("{}").is_err());
    // Missing/blank file entries are skipped, not panicked on.
    let catalog = FontCatalog::from_json(r#"[{"name":["x"]},{"file":""}]"#).unwrap();
    assert!(catalog.is_empty());
}
#[test]
pub(crate) fn font_catalog_rejects_paths_and_lossy_file_names() {
    for file in [
        "../outside.shx",
        "fonts/inside.shx",
        "fonts\\inside.shx",
        "/outside.shx",
        "C:\\outside.shx",
        "https://example.com/font.shx",
        ".",
        "..",
        "font.shx\u{0000}",
        "font\n.shx",
        " font.shx ",
        "\"font.shx\"",
    ] {
        let json = serde_json::json!([
            { "file": "safe.shx", "name": ["safe"], "type": "shx" },
            { "file": file, "name": ["unsafe"], "type": "shx" }
        ]);
        assert!(
            matches!(
                FontCatalog::from_json(&json.to_string()),
                Err(CadError::InvalidInput(_))
            ),
            "accepted invalid catalog file: {file:?}"
        );
    }
}
#[test]
pub(crate) fn font_urls_encode_reserved_characters_and_utf8_as_a_single_segment() {
    let json = serde_json::json!([
        { "file": "A #?%2F宋.shx", "name": ["special"], "type": "shx" },
        { "file": "%2e%2e%2foutside.shx", "name": ["percent"], "type": "shx" }
    ]);
    let catalog = FontCatalog::from_json(&json.to_string()).unwrap();
    let expected = "https://example.com/fonts/A%20%23%3F%252F%E5%AE%8B.shx";
    assert_eq!(
        face_url(
            "https://example.com/fonts/",
            catalog.get("special").unwrap()
        ),
        expected
    );
    assert_eq!(
        face_url("https://example.com/fonts", catalog.get("percent").unwrap()),
        "https://example.com/fonts/%252e%252e%252foutside.shx"
    );
    let requests = vec!["special".to_string()];
    let legacy = plan_fonts(&catalog, &requests, "https://example.com/fonts");
    let report = plan_fonts_report(&catalog, &requests, "https://example.com/fonts");
    assert_eq!(legacy[0].url, expected);
    assert_eq!(report.planned[0].url, expected);
    assert!(report.is_complete());
}
#[test]
pub(crate) fn manually_constructed_font_faces_cannot_inject_url_path_segments() {
    for (file, expected) in [
        ("../outside.shx", "outside.shx"),
        ("fonts\\outside.shx", "outside.shx"),
        ("..", "unnamed"),
        (".", "unnamed"),
        ("%2e%2e", "%252e%252e"),
    ] {
        let face = FontFace {
            file: file.to_string(),
            names: Vec::new(),
            kind: FontKind::Shx,
            encoding: None,
        };
        assert_eq!(
            face_url("https://example.com/fonts/", &face),
            format!("https://example.com/fonts/{expected}")
        );
    }
}
#[test]
pub(crate) fn font_plan_maps_requests_to_urls_and_dedups_files() {
    let catalog = FontCatalog::from_json(CATALOG).unwrap();
    let requested = vec![
        "SimSun".to_string(),
        "宋体".to_string(),
        "simplex.shx".to_string(),
        "missing.ttf".to_string(),
    ];
    let plan = plan_fonts(&catalog, &requested, DEFAULT_FONT_BASE_URL);
    // SimSun and 宋体 share one file; simplex resolves; missing drops.
    assert_eq!(plan.len(), 2);
    assert_eq!(plan[0].file, "simsun.woff");
    assert_eq!(plan[0].request, "SimSun");
    assert!(plan[0].url.starts_with(DEFAULT_FONT_BASE_URL));
    assert_eq!(plan[1].file, "simplex.shx");
    assert_eq!(plan[1].kind, FontKind::Shx);
}
#[test]
pub(crate) fn grant_enforces_the_running_total_budget() {
    let limits = ResourceLimits {
        max_bytes: 1024,
        total_bytes: 100,
        ..ResourceLimits::default()
    };
    let mut resolver = MapResolver::new(limits);
    resolver
        .grant("a.shx", Arc::from(vec![0u8; 60]), "pack")
        .unwrap();
    assert_eq!(resolver.used_bytes(), 60);
    // A second grant that would push the total over 100 is rejected with a
    // structured over-budget issue, not silently dropped.
    let issue = resolver
        .grant("b.shx", Arc::from(vec![0u8; 60]), "pack")
        .unwrap_err();
    assert_eq!(issue.code, codes::RESOURCE_OVER_BUDGET);
    assert_eq!(issue.budget, Some(ResourceBudget::TotalBytes));
    assert_eq!(issue.actual, 120);
    assert_eq!(issue.limit, 100);
    // The rejected grant did not consume budget.
    assert_eq!(resolver.used_bytes(), 60);
    // A later grant that fits still succeeds.
    resolver
        .grant("c.shx", Arc::from(vec![0u8; 40]), "pack")
        .unwrap();
    assert_eq!(resolver.used_bytes(), 100);
}
#[test]
pub(crate) fn replacing_a_resource_only_charges_the_resulting_total() {
    let mut resolver = MapResolver::new(ResourceLimits {
        max_bytes: 100,
        total_bytes: 100,
        ..ResourceLimits::default()
    });
    resolver
        .grant("a.shx", Arc::from(vec![1u8; 60]), "original")
        .unwrap();
    resolver
        .grant("b.shx", Arc::from(vec![2u8; 40]), "other")
        .unwrap();
    // Directory and case aliases resolve to the same granted entry.
    resolver
        .grant("fonts/A.SHX", Arc::from(vec![3u8; 60]), "replacement")
        .unwrap();
    assert_eq!(resolver.used_bytes(), 100);
    assert_eq!(resolver.len(), 2);
    let data = resolver.resolve(&request("a.shx")).unwrap();
    assert_eq!(&*data.bytes, &[3u8; 60]);
    assert_eq!(data.license_hint.as_deref(), Some("replacement"));
    resolver
        .grant("a.shx", Arc::from(vec![4u8; 20]), "smaller")
        .unwrap();
    assert_eq!(resolver.used_bytes(), 60);
    resolver
        .grant("a.shx", Arc::from(vec![5u8; 60]), "larger")
        .unwrap();
    assert_eq!(resolver.used_bytes(), 100);
    let issue = resolver
        .grant("a.shx", Arc::from(vec![6u8; 61]), "rejected")
        .unwrap_err();
    assert_eq!(issue.budget, Some(ResourceBudget::TotalBytes));
    assert_eq!(issue.actual, 101);
    assert_eq!(resolver.used_bytes(), 100);
    assert_eq!(resolver.len(), 2);
    let data = resolver.resolve(&request("a.shx")).unwrap();
    assert_eq!(&*data.bytes, &[5u8; 60]);
    assert_eq!(data.license_hint.as_deref(), Some("larger"));
    assert_eq!(
        &*resolver.resolve(&request("b.shx")).unwrap().bytes,
        &[2u8; 40]
    );
}
#[test]
pub(crate) fn chain_falls_back_only_for_missing_resources() {
    struct FailingResolver;
    impl ResourceResolver for FailingResolver {
        fn resolve(&self, _: &ResourceRequest) -> CadResult<ResourceData> {
            Err(CadError::Cancelled)
        }
    }
    let mut bundled = MapResolver::new(ResourceLimits::default());
    bundled
        .grant("romans.shx", Arc::from(b"bundled".to_vec()), "bundled")
        .unwrap();
    let missing = MapResolver::default();
    let chain = ResolverChain {
        user_pack: Some(&missing),
        document_map: None,
        bundled: Some(&bundled),
    };
    assert_eq!(
        &*chain.resolve(&request("romans.shx")).unwrap().bytes,
        b"bundled"
    );
    let failing = FailingResolver;
    for chain in [
        ResolverChain {
            user_pack: Some(&failing),
            document_map: None,
            bundled: Some(&bundled),
        },
        ResolverChain {
            user_pack: Some(&missing),
            document_map: Some(&failing),
            bundled: Some(&bundled),
        },
        ResolverChain {
            user_pack: Some(&missing),
            document_map: None,
            bundled: Some(&failing),
        },
    ] {
        assert!(matches!(
            chain.resolve(&request("romans.shx")),
            Err(CadError::Cancelled)
        ));
    }
    assert!(matches!(
        chain.resolve(&request("missing.shx")),
        Err(CadError::ResourceMissing(_))
    ));
}


#[test]
fn hole_thread_sharp_parses_all_five_numbered_sizes_on_all_three_forms() {
    for (name, nominal) in [
        ("#4-40", 2.8448),
        ("#6-32", 3.5052),
        ("#8-32", 4.1656),
        ("#10-24", 4.826),
        ("#10-32", 4.826),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 2.2606 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(explicit.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(explicit.thread_nominal, Some(nominal), "{name}");
        assert_eq!(
            explicit.counterbore, None,
            "{name}: explicit keeps no counterbore"
        );
        assert!(
            !explicit.center_from_point && !explicit.center_from_face,
            "{name}: explicit form"
        );

        let point = parse_hole_argument(&format!("POINT 2.2606 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("POINT {name}: {error}"));
        assert_eq!(point.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(point.thread_nominal, Some(nominal), "{name}");
        assert!(point.center_from_point, "{name}: point form");
        assert!(!point.center_from_face, "{name}: point form");

        let face = parse_hole_argument(&format!("FACE 2.2606 THROUGH THREAD {name}"))
            .unwrap_or_else(|error| panic!("FACE {name}: {error}"));
        assert_eq!(face.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(face.thread_nominal, Some(nominal), "{name}");
        assert!(face.center_from_face, "{name}: face form");
        assert!(!face.center_from_point, "{name}: face form");
        assert_eq!(face.depth, None, "{name}: THROUGH stays through");
    }

    // A sharp tuple works with a CBORE pair and keeps the canonical name.
    let with_cbore = parse_hole_argument("1 2 3.7973 12 CBORE 8 2 THREAD #10-24")
        .expect("sharp name with CBORE");
    assert_eq!(with_cbore.thread_standard.as_deref(), Some("#10-24"));
    assert_eq!(with_cbore.thread_nominal, Some(4.826));
    assert_eq!(
        with_cbore.counterbore,
        Some(HoleCounterbore {
            diameter: 8.0,
            depth: 2.0,
        })
    );
}

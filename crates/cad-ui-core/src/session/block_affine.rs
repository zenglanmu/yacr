#[test]
pub(crate) fn a_block_affine_with_a_nonfinite_axis_or_truncated_payload_is_rejected() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let frame = result_frame_with(
        token,
        generation,
        0,
        1,
        &[],
        &[(
            1,
            vec![VendorPrimitive::BlockAffine {
                block: 0x2c,
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                x_axis: Point3 {
                    x: f64::NAN,
                    y: 0.0,
                    z: 0.0,
                },
                y_axis: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                z_axis: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
        )],
    );
    assert_eq!(
        store.settle_bytes_full(token, generation, &frame),
        Err("vendor.nonfinite_primitive".to_string())
    );
    let valid = result_frame_with(
        token,
        generation,
        0,
        1,
        &[],
        &[(
            1,
            vec![VendorPrimitive::BlockAffine {
                block: 0x2c,
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                x_axis: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                y_axis: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                z_axis: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
        )],
    );
    let truncated = &valid[..valid.len() - 1];
    assert_eq!(
        store.settle_bytes_full(token, generation, truncated),
        Err("vendor.truncated".to_string())
    );
}
#[test]
pub(crate) fn a_block_fit_primitive_round_trips_with_target_size_and_flags() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let primitive = VendorPrimitive::BlockFit {
        block: 0x3dd82,
        origin: Point3 {
            x: 10.0,
            y: 20.0,
            z: 30.0,
        },
        target_size: Point3 {
            x: 400.0,
            y: 300.0,
            z: -1.0,
        },
        rotation: 0.5,
        anchor: 2,
        flags: 1,
    };
    let frame = result_frame_with(
        token,
        generation,
        0,
        1,
        &[],
        &[(1, vec![primitive.clone()])],
    );
    let settlement = store
        .settle_bytes_full(token, generation, &frame)
        .expect("settles");
    assert!(settlement.ack.accepted);
    assert_eq!(settlement.ack.applied, 1);
    assert_eq!(settlement.primitives[0].primitives[0], primitive);
}
#[test]
pub(crate) fn a_block_fit_with_invalid_anchor_flags_block_or_rotation_is_rejected() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let base = VendorPrimitive::BlockFit {
        block: 0x2c,
        origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        target_size: Point3 {
            x: 100.0,
            y: 100.0,
            z: -1.0,
        },
        rotation: 0.0,
        anchor: 1,
        flags: 0,
    };
    let mut variants = vec![];
    if let VendorPrimitive::BlockFit {
        origin,
        target_size,
        rotation,
        anchor,
        flags,
        ..
    } = &base
    {
        variants.push(VendorPrimitive::BlockFit {
            block: 0,
            origin: *origin,
            target_size: *target_size,
            rotation: *rotation,
            anchor: *anchor,
            flags: *flags,
        });
        variants.push(VendorPrimitive::BlockFit {
            block: 0x2c,
            origin: *origin,
            target_size: *target_size,
            rotation: *rotation,
            anchor: 3,
            flags: *flags,
        });
        variants.push(VendorPrimitive::BlockFit {
            block: 0x2c,
            origin: *origin,
            target_size: *target_size,
            rotation: *rotation,
            anchor: *anchor,
            flags: 8,
        });
        variants.push(VendorPrimitive::BlockFit {
            block: 0x2c,
            origin: *origin,
            target_size: *target_size,
            rotation: f64::INFINITY,
            anchor: *anchor,
            flags: *flags,
        });
    }
    for (index, primitive) in variants.into_iter().enumerate() {
        let frame = result_frame_with(token, generation, 0, 1, &[], &[(1, vec![primitive])]);
        assert_eq!(
            store.settle_bytes_full(token, generation, &frame),
            Err("vendor.invalid_block_fit".to_string()),
            "case {index}"
        );
    }
}
#[test]
pub(crate) fn a_block_fit_with_a_nonfinite_target_or_truncated_payload_is_rejected() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let frame = result_frame_with(
        token,
        generation,
        0,
        1,
        &[],
        &[(
            1,
            vec![VendorPrimitive::BlockFit {
                block: 0x2c,
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                target_size: Point3 {
                    x: f64::NAN,
                    y: 0.0,
                    z: 0.0,
                },
                rotation: 0.0,
                anchor: 0,
                flags: 0,
            }],
        )],
    );
    assert_eq!(
        store.settle_bytes_full(token, generation, &frame),
        Err("vendor.nonfinite_primitive".to_string())
    );
    let valid = result_frame_with(
        token,
        generation,
        0,
        1,
        &[],
        &[(
            1,
            vec![VendorPrimitive::BlockFit {
                block: 0x2c,
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                target_size: Point3 {
                    x: 100.0,
                    y: 100.0,
                    z: -1.0,
                },
                rotation: 0.0,
                anchor: 0,
                flags: 0,
            }],
        )],
    );
    assert_eq!(
        store.settle_bytes_full(token, generation, &valid[..valid.len() - 1]),
        Err("vendor.truncated".to_string())
    );
}
#[test]
pub(crate) fn stale_tokens_and_generations_are_rejected() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let frame = result_frame_with(token, generation, 0, 1, &[], &[line(1)]);
    assert_eq!(
        store.settle_bytes(token + 1, generation, &frame),
        Err("vendor.stale_token".into())
    );
    assert_eq!(
        store.settle_bytes(token, generation + 1, &frame),
        Err("vendor.stale_generation".into())
    );
    store.clear();
    assert_eq!(
        store.settle_bytes(token, generation, &frame),
        Err("vendor.no_pending_pass".into())
    );
}
#[test]
pub(crate) fn corrupt_frames_are_rejected_in_order() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let mut bad_magic = result_frame_with(token, generation, 0, 1, &[], &[line(1)]);
    bad_magic[0] ^= 0xff;
    assert_eq!(
        store.settle_bytes(token, generation, &bad_magic),
        Err("vendor.bad_magic".into())
    );
    let mut bad_abi = result_frame_with(token, generation, 0, 1, &[], &[line(1)]);
    bad_abi[4..8].copy_from_slice(&(VENDOR_ABI_VERSION + 1).to_le_bytes());
    assert!(store
        .settle_bytes(token, generation, &bad_abi)
        .unwrap_err()
        .starts_with("vendor.unsupported_abi"));
    let mut wrong_token = result_frame_with(token + 1, generation, 0, 1, &[], &[line(1)]);
    wrong_token[8..16].copy_from_slice(&(token + 1).to_le_bytes());
    assert_eq!(
        store.settle_bytes(token, generation, &wrong_token),
        Err("vendor.frame_token_mismatch".into())
    );
    assert_eq!(
        store.settle_bytes(
            token,
            generation,
            &result_frame(token, generation, 7, 0, &[])
        ),
        Err("vendor.invalid_status".into())
    );
    assert_eq!(
        store.settle_bytes(
            token,
            generation,
            &result_frame(token, generation, 0, 1, &[])
        ),
        Err("vendor.applied_mismatch".into())
    );
}
#[test]
#[ignore]
pub(crate) fn parses_a_real_plugin_result() {
    let Ok(path) = std::env::var("YACR_VENDOR_RESULT") else {
        return;
    };
    let bytes = std::fs::read(path).expect("read result frame");
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let settlement = store
        .settle_bytes_full(token, generation, &bytes)
        .expect("real plugin frame settles");
    let total = settlement
        .primitives
        .iter()
        .map(|entity| entity.primitives.len())
        .sum::<usize>();
    eprintln!(
        "real plugin result: applied={} entities={} primitives={} diagnostics={}",
        settlement.ack.applied,
        settlement.primitives.len(),
        total,
        settlement.ack.diagnostics.len()
    );
    assert_eq!(settlement.ack.applied as usize, total);
    assert!(total > 0);
}
#[test]
pub(crate) fn a_record_pass_may_not_settle_as_an_empty_success() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    assert_eq!(
        store.settle_bytes(
            token,
            generation,
            &result_frame(token, generation, 0, 0, &[])
        ),
        Err("vendor.empty_success".into())
    );
}
#[test]
pub(crate) fn diagnostics_are_bounded_and_eof_is_exact() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let many: Vec<String> = (0..=MAX_DIAGNOSTICS).map(|i| i.to_string()).collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(
        store.settle_bytes(
            token,
            generation,
            &result_frame(token, generation, 0, 0, &refs)
        ),
        Err("vendor.too_many_diagnostics".into())
    );

    let mut trailing = result_frame(token, generation, 0, 0, &[]);
    trailing.push(0);
    assert_eq!(
        store.settle_bytes(token, generation, &trailing),
        Err("vendor.trailing_bytes".into())
    );

    let unsupported = result_frame(token, generation, 1, 0, &["vendor.unsupported_layout"]);
    let ack = store
        .settle_bytes(token, generation, &unsupported)
        .expect("settles as unsupported");
    assert!(!ack.accepted);
    assert_eq!(ack.diagnostics, ["vendor.unsupported_layout"]);
}
#[test]
pub(crate) fn a_result_over_4_mib_settles_and_validates_as_extra_view() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let point = Point3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let points = vec![point; 180_000];
    let frame = result_frame_with(
        token,
        generation,
        0,
        1,
        &[],
        &[(1, vec![VendorPrimitive::Lines(points)])],
    );
    assert!(frame.len() > 4 * 1024 * 1024);
    assert!(frame.len() <= MAX_RESULT_BYTES);
    let settlement = store
        .settle_bytes_full(token, generation, &frame)
        .expect("a >4 MiB result frame settles");
    assert_eq!(settlement.ack.applied, 1);
    match &settlement.primitives[0].primitives[0] {
        VendorPrimitive::Lines(points) => assert_eq!(points.len(), 180_000),
        other => panic!("expected lines, got {other:?}"),
    }
    let encoded = encode_base64(&frame);
    let extra = store
        .validate_extra_base64(token, generation, &encoded)
        .expect("a >4 MiB extra view result frame validates");
    assert_eq!(extra.ack.applied, 1);
    assert_eq!(extra.primitives[0].primitives.len(), 1);
}
#[test]
pub(crate) fn the_result_frame_byte_cap_is_exact_and_bounded() {
    assert_eq!(MAX_RESULT_BYTES, 32 * 1024 * 1024);
    let mut bytes = vec![0u8; MAX_RESULT_BYTES];
    assert_eq!(
        parse_result_frame(&bytes),
        Err("vendor.bad_magic".to_string())
    );
    bytes.push(0);
    assert_eq!(
        parse_result_frame(&bytes),
        Err("vendor.payload_too_large".to_string())
    );
    drop(bytes);
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let oversized = "A".repeat(MAX_RESULT_BYTES / 3 * 4 + 16);
    assert_eq!(
        store.settle_base64_full(token, generation, &oversized),
        Err("vendor.payload_too_large".to_string())
    );
    assert_eq!(
        store.validate_extra_base64(token, generation, &oversized),
        Err("vendor.payload_too_large".to_string())
    );
}


pub(crate) fn record(handle: u64) -> VendorRecord {
    VendorRecord {
        class_name: "TCH_WALL".to_string(),
        handle,
        dwg_version: 1027,
        source: VendorSource::UnknownEntity,
        main: vec![0x06, 0b1010_0000],
        main_bits: 10,
        text: vec![0b1100_0000],
        text_bits: 2,
        handle_stream: vec![0b0100_0000],
        handle_bits: 2,
        main_skip_bits: 3,
        text_skip_bits: 0,
        handle_skip_bits: 0,
        references: vec![0x2c],
        xdata: Vec::new(),
    }
}
pub(crate) fn result_frame(
    token: u64,
    generation: u64,
    status: u32,
    applied: u32,
    diagnostics: &[&str],
) -> Vec<u8> {
    result_frame_with(token, generation, status, applied, diagnostics, &[])
}
pub(crate) fn result_frame_with(
    token: u64,
    generation: u64,
    status: u32,
    applied: u32,
    diagnostics: &[&str],
    entities: &[(u64, Vec<VendorPrimitive>)],
) -> Vec<u8> {
    let mut frame = Vec::new();
    frame.extend_from_slice(&RESULT_MAGIC.to_le_bytes());
    frame.extend_from_slice(&VENDOR_ABI_VERSION.to_le_bytes());
    frame.extend_from_slice(&token.to_le_bytes());
    frame.extend_from_slice(&generation.to_le_bytes());
    frame.extend_from_slice(&status.to_le_bytes());
    frame.extend_from_slice(&applied.to_le_bytes());
    frame.extend_from_slice(&(diagnostics.len() as u32).to_le_bytes());
    for diagnostic in diagnostics {
        frame.extend_from_slice(&(diagnostic.len() as u16).to_le_bytes());
        frame.extend_from_slice(diagnostic.as_bytes());
    }
    frame.extend_from_slice(&(entities.len() as u32).to_le_bytes());
    for (handle, primitives) in entities {
        frame.extend_from_slice(&handle.to_le_bytes());
        frame.extend_from_slice(&(primitives.len() as u32).to_le_bytes());
        for primitive in primitives {
            match primitive {
                VendorPrimitive::Lines(points) => {
                    frame.push(0);
                    frame.extend_from_slice(&(points.len() as u32).to_le_bytes());
                    for point in points {
                        for value in [point.x, point.y, point.z] {
                            frame.extend_from_slice(&value.to_le_bytes());
                        }
                    }
                }
                VendorPrimitive::Segments(points) => {
                    frame.push(1);
                    frame.extend_from_slice(&(points.len() as u32).to_le_bytes());
                    for point in points {
                        for value in [point.x, point.y, point.z] {
                            frame.extend_from_slice(&value.to_le_bytes());
                        }
                    }
                }
                VendorPrimitive::Arc {
                    center,
                    radius,
                    start,
                    sweep,
                } => {
                    frame.push(2);
                    for value in [center.x, center.y, center.z, *radius, *start, *sweep] {
                        frame.extend_from_slice(&value.to_le_bytes());
                    }
                }
                VendorPrimitive::Circle { center, radius } => {
                    frame.push(3);
                    for value in [center.x, center.y, center.z, *radius] {
                        frame.extend_from_slice(&value.to_le_bytes());
                    }
                }
                VendorPrimitive::Text(text) => {
                    frame.push(4);
                    for value in [
                        text.origin.x,
                        text.origin.y,
                        text.origin.z,
                        text.height,
                        text.rotation,
                        text.wrap_width.unwrap_or(0.0),
                    ] {
                        frame.extend_from_slice(&value.to_le_bytes());
                    }
                    frame.push(text.attachment);
                    let bytes = text.text.as_bytes();
                    frame.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
                    frame.extend_from_slice(bytes);
                }
                VendorPrimitive::Block {
                    block,
                    origin,
                    scale,
                    rotation,
                } => {
                    frame.push(5);
                    frame.extend_from_slice(&block.to_le_bytes());
                    for value in [
                        origin.x, origin.y, origin.z, scale.x, scale.y, scale.z, *rotation,
                    ] {
                        frame.extend_from_slice(&value.to_le_bytes());
                    }
                }
                VendorPrimitive::BlockAffine {
                    block,
                    origin,
                    x_axis,
                    y_axis,
                    z_axis,
                } => {
                    frame.push(6);
                    frame.extend_from_slice(&block.to_le_bytes());
                    for point in [origin, x_axis, y_axis, z_axis] {
                        for value in [point.x, point.y, point.z] {
                            frame.extend_from_slice(&value.to_le_bytes());
                        }
                    }
                }
                VendorPrimitive::BlockFit {
                    block,
                    origin,
                    target_size,
                    rotation,
                    anchor,
                    flags,
                } => {
                    frame.push(7);
                    frame.extend_from_slice(&block.to_le_bytes());
                    for point in [origin, target_size] {
                        for value in [point.x, point.y, point.z] {
                            frame.extend_from_slice(&value.to_le_bytes());
                        }
                    }
                    frame.extend_from_slice(&rotation.to_le_bytes());
                    frame.push(*anchor);
                    frame.push(*flags);
                }
            }
        }
    }
    frame
}
pub(crate) fn line(handle: u64) -> (u64, Vec<VendorPrimitive>) {
    (
        handle,
        vec![VendorPrimitive::Lines(vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        ])],
    )
}
#[test]
pub(crate) fn records_frame_is_the_frozen_v1_layout() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(0x2c)]).expect("stage");
    let frame = store.records_frame(token).expect("active token");
    assert_eq!(&frame[0..4], &RECORDS_MAGIC.to_le_bytes());
    assert_eq!(&frame[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
    assert_eq!(&frame[8..16], &token.to_le_bytes());
    assert_eq!(&frame[16..24], &generation.to_le_bytes());
    assert_eq!(&frame[24..28], &1u32.to_le_bytes());
    let class_len = u16::from_le_bytes([frame[28], frame[29]]) as usize;
    assert_eq!(&frame[30..30 + class_len], b"TCH_WALL");
    assert_eq!(
        store.records_frame(token + 1),
        Err("vendor.stale_token".into())
    );
}
#[test]
pub(crate) fn staging_without_enable_is_refused() {
    let mut store = VendorStore::default();
    assert_eq!(
        store.stage(vec![record(1)]),
        Err("vendor.disabled".to_string())
    );
}
#[test]
pub(crate) fn a_primitive_result_settles_once_and_reports() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    assert_eq!(
        store.announce_pending().map(|(t, _, n)| (t, n)),
        Some((token, 1))
    );
    assert_eq!(store.announce_pending(), None, "announced once");
    let entity = line(1);
    let frame = result_frame_with(token, generation, 0, 1, &[], &[entity]);
    let settlement = store
        .settle_bytes_full(token, generation, &frame)
        .expect("settles");
    assert!(settlement.ack.accepted);
    assert_eq!(settlement.ack.applied, 1);
    assert_eq!(settlement.primitives.len(), 1);
    assert_eq!(settlement.primitives[0].primitives.len(), 1);
    assert_eq!(store.take_unreported().map(|(t, _)| t), Some(token));
    assert_eq!(store.take_unreported(), None, "reported only once");
    let again = store
        .settle_bytes(token, generation, &frame)
        .expect("same ack");
    assert_eq!(again, settlement.ack);
}
#[test]
pub(crate) fn a_block_insert_primitive_keeps_its_handle_scale_and_rotation() {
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
            vec![VendorPrimitive::Block {
                block: 0x3dd82,
                origin: Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                },
                scale: Point3 {
                    x: 2.0,
                    y: -0.5,
                    z: 2.0,
                },
                rotation: 0.25,
            }],
        )],
    );
    let settlement = store
        .settle_bytes_full(token, generation, &frame)
        .expect("settles");
    assert!(settlement.ack.accepted);
    match &settlement.primitives[0].primitives[0] {
        VendorPrimitive::Block {
            block,
            scale,
            rotation,
            ..
        } => {
            assert_eq!(*block, 0x3dd82);
            assert_eq!(scale.y, -0.5, "the mirror scale is preserved");
            assert_eq!(*rotation, 0.25);
        }
        other => panic!("expected a block primitive, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_block_insert_with_a_zero_scale_is_rejected() {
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
            vec![VendorPrimitive::Block {
                block: 0x3dd82,
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                scale: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 1.0,
                },
                rotation: 0.0,
            }],
        )],
    );
    assert_eq!(
        store.settle_bytes_full(token, generation, &frame),
        Err("vendor.invalid_block".to_string())
    );
}
#[test]
pub(crate) fn a_block_affine_primitive_round_trips_with_its_basis() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let primitive = VendorPrimitive::BlockAffine {
        block: 0x3dd82,
        origin: Point3 {
            x: 10.0,
            y: 20.0,
            z: 30.0,
        },
        x_axis: Point3 {
            x: 1.0,
            y: 0.5,
            z: 0.0,
        },
        y_axis: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        z_axis: Point3 {
            x: 0.0,
            y: -1.0,
            z: 0.0,
        },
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
pub(crate) fn a_block_affine_with_a_degenerate_or_zero_basis_is_rejected() {
    let mut store = VendorStore::default();
    store.enable();
    let (token, generation) = store.stage(vec![record(1)]).expect("stage");
    let identity = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let y_axis = Point3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    let z_axis = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let origin = Point3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let cases = [
        // Zero block handle.
        VendorPrimitive::BlockAffine {
            block: 0,
            origin,
            x_axis: identity,
            y_axis,
            z_axis,
        },
        // Zero basis vector (singular).
        VendorPrimitive::BlockAffine {
            block: 0x2c,
            origin,
            x_axis: identity,
            y_axis: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            z_axis,
        },
        // Coplanar basis vectors (zero determinant).
        VendorPrimitive::BlockAffine {
            block: 0x2c,
            origin,
            x_axis: identity,
            y_axis,
            z_axis: Point3 {
                x: 2.0,
                y: 1.0,
                z: 0.0,
            },
        },
    ];
    for (index, primitive) in cases.into_iter().enumerate() {
        let frame = result_frame_with(token, generation, 0, 1, &[], &[(1, vec![primitive])]);
        assert_eq!(
            store.settle_bytes_full(token, generation, &frame),
            Err("vendor.invalid_block_affine".to_string()),
            "case {index}"
        );
    }
}

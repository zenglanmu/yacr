//! Unit tests.

use super::*;
use metafile::encode_for_test;

fn source() -> ProxySource {
    ProxySource {
        handle: "1A".into(),
        class_name: "TCH_WALL".into(),
        application: Some("Tianzheng".into()),
        dwg_version: "AC1027".into(),
    }
}

fn text_record(text: &str) -> Vec<u8> {
    let mut payload = vec![0u8; KnownOpcodeDecoder::UNICODE_TEXT_FIXED];
    // position (0,0,0), direction (1,0,0), height 2.5
    payload[72..80].copy_from_slice(&2.5f64.to_le_bytes());
    payload[48..56].copy_from_slice(&1.0f64.to_le_bytes());
    for u in text.encode_utf16() {
        payload.extend_from_slice(&u.to_le_bytes());
    }
    payload.extend_from_slice(&0u16.to_le_bytes());
    // acadrust 0.7.0's checked decoder requires the record payload to be the
    // exact 4-byte-aligned form its encoder produces.
    while !(8 + payload.len()).is_multiple_of(4) {
        payload.push(0);
    }
    encode_for_test(36, &payload)
}

#[test]
fn known_records_replay_to_geometry() {
    let data = metafile::concat(&[encode_for_test(21, &[]), text_record("room")]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 1);
    assert_eq!(out.completeness, Completeness::Complete);
    match &out.geometry[0] {
        SemanticGeometry::Text { text, .. } => assert_eq!(text, "room"),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn all_geometry_records_are_preserved_not_just_the_first() {
    // Three UnicodeText records before any unknown opcode: the decoder must
    // return all three (audit B21: import used to keep only the first).
    let data = metafile::concat(&[text_record("a"), text_record("b"), text_record("c")]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 3);
    assert_eq!(out.completeness, Completeness::Complete);
    let texts: Vec<&str> = out
        .geometry
        .iter()
        .map(|g| match g {
            SemanticGeometry::Text { text, .. } => text.as_str(),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(texts, vec!["a", "b", "c"]);
}

#[test]
fn unknown_opcode_degrades_and_flags_incomplete() {
    let data = metafile::concat(&[encode_for_test(999, &[1u8, 2, 3, 4]), text_record("after")]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert!(out.geometry.is_empty());
    assert!(matches!(out.completeness, Completeness::Missing(_)));
    assert!(out
        .diagnostics
        .iter()
        .any(|d| d.code == "proxy.unknown_opcode"));
}

#[test]
fn empty_cache_is_missing_not_faked() {
    let out = ProxyPlayer::default().replay(&source(), &[]).unwrap();
    assert!(out.geometry.is_empty());
    assert!(matches!(out.completeness, Completeness::Missing(_)));
}

#[test]
fn oversize_input_is_rejected() {
    let limits = DecodeLimits {
        max_bytes: 4,
        ..Default::default()
    };
    let player = ProxyPlayer::new(limits);
    assert!(player.replay(&source(), &[0u8; 32]).is_err());
}

/// A truncated type-36 payload must not yield guessed text; the record is
/// reported unsupported and its raw bytes retained.
#[test]
fn truncated_text_record_is_unsupported_with_raw_bytes() {
    // The framing is valid, but the payload is far shorter than 96 bytes.
    let body = encode_for_test(36, &[0xAB; 8]);
    let data = metafile::concat(&[body]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert!(out.geometry.is_empty());
    assert!(matches!(out.completeness, Completeness::Missing(_)));
    assert!(out
        .diagnostics
        .iter()
        .any(|d| d.code == "proxy.corrupt" && d.message.contains("truncated")));
    assert_eq!(out.unsupported.len(), 1);
    assert_eq!(out.unsupported[0].record_type, 36);
    assert_eq!(out.unsupported[0].data, vec![0xAB; 8]);
}

/// A type-36 payload with no `0x0000` terminator is rejected rather than
/// silently accepting the whole tail (which acadrust types as `Unknown`).
#[test]
fn text_without_terminator_is_unsupported() {
    let mut payload = vec![0u8; KnownOpcodeDecoder::UNICODE_TEXT_FIXED];
    payload[72..80].copy_from_slice(&2.5f64.to_le_bytes());
    // "hi" with no terminator.
    for u in "hi".encode_utf16() {
        payload.extend_from_slice(&u.to_le_bytes());
    }
    let data = metafile::concat(&[encode_for_test(36, &payload)]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert!(out.geometry.is_empty());
    assert_eq!(out.unsupported.len(), 1);
    assert!(out.unsupported[0].reason.contains("terminator"));
}

/// An absurd vertex count from a decoder must be rejected before any of its
/// geometry is emitted (this previously appended the over-limit primitive).
#[test]
fn absurd_vertex_count_is_rejected_before_emitting() {
    struct BombDecoder;
    impl ProxyRecordDecoder for BombDecoder {
        fn registration(&self) -> Registration {
            Registration {
                type_key: "test.bomb".into(),
                version: 1,
                priority: 1,
                entity_types: vec!["ACAD_PROXY_ENTITY".into()],
                capabilities: vec!["bomb".into()],
            }
        }
        fn decode(
            &self,
            _record: &ProxyRecord<'_>,
            _state: &mut ReplayState,
            _limits: &DecodeLimits,
        ) -> CadResult<Vec<SemanticGeometry>> {
            Ok(vec![SemanticGeometry::Polyline {
                points: vec![Point3::default(); 1_000],
                bulges: Vec::new(),
                closed: false,
                width: 0.0,
            }])
        }
    }
    let limits = DecodeLimits {
        max_vertices: 4,
        ..Default::default()
    };
    let player = ProxyPlayer::new(limits).with_decoder(Box::new(BombDecoder));
    let data = metafile::concat(&[encode_for_test(77, &[0u8; 4])]);
    let out = player.replay(&source(), &data).unwrap();
    assert!(
        out.geometry.is_empty(),
        "over-budget geometry must not be emitted: {:?}",
        out.geometry
    );
    // Nothing was emitted, so the result is Missing, never a faked Partial.
    assert!(matches!(out.completeness, Completeness::Missing(_)));
    assert!(out
        .diagnostics
        .iter()
        .any(|d| d.code == "proxy.limit" && d.message.contains("vertex")));
}

/// A decoder chain deeper than `max_stack_depth` is rejected before it is
/// consulted, so a caller cannot build an unbounded dispatch bomb.
#[test]
fn recursion_bomb_decoder_chain_is_bounded() {
    struct NoopDecoder(u32);
    impl ProxyRecordDecoder for NoopDecoder {
        fn registration(&self) -> Registration {
            Registration {
                type_key: format!("test.noop.{}", self.0),
                version: 1,
                priority: 0,
                entity_types: vec!["ACAD_PROXY_ENTITY".into()],
                capabilities: vec!["noop".into()],
            }
        }
        fn decode(
            &self,
            _record: &ProxyRecord<'_>,
            _state: &mut ReplayState,
            _limits: &DecodeLimits,
        ) -> CadResult<Vec<SemanticGeometry>> {
            Err(CadError::Unsupported("noop".into()))
        }
    }
    let limits = DecodeLimits {
        max_stack_depth: 2,
        ..Default::default()
    };
    // One built-in decoder + three extras = 4 > 2.
    let mut player = ProxyPlayer::new(limits);
    for i in 0..3 {
        player = player.with_decoder(Box::new(NoopDecoder(i)));
    }
    let data = metafile::concat(&[encode_for_test(77, &[])]);
    let out = player.replay(&source(), &data).unwrap();
    assert!(out.geometry.is_empty());
    assert!(matches!(out.completeness, Completeness::Missing(_)));
    assert!(out.unsupported[0].reason.contains("stack-depth"));
}

/// A mixed sequence: the known FillOff decodes, the unknown opcode is
/// reported, and the trailing text (after the unknown) is not claimed.
#[test]
fn mixed_known_then_unknown_keeps_known_and_reports_unknown() {
    let data = metafile::concat(&[
        encode_for_test(21, &[]),
        encode_for_test(999, &[9u8, 9, 9]),
        text_record("after"),
    ]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.unsupported.len(), 1);
    assert_eq!(out.unsupported[0].record_type, 999);
    assert_eq!(out.unsupported[0].data, vec![9u8, 9, 9]);
    assert!(
        out.geometry.is_empty(),
        "the only decoded record is state-only FillOff"
    );
    // Known state decoded + unknown reported => partial/missing, never complete.
    assert_ne!(out.completeness, Completeness::Complete);
    assert!(out
        .diagnostics
        .iter()
        .any(|d| d.code == "proxy.unknown_opcode"));
}

/// A known record before an unknown one still contributes geometry.
#[test]
fn known_geometry_before_unknown_is_preserved() {
    let data = metafile::concat(&[
        text_record("before"),
        encode_for_test(999, &[1u8, 2]),
        text_record("after"),
    ]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 1);
    match &out.geometry[0] {
        SemanticGeometry::Text { text, .. } => assert_eq!(text, "before"),
        other => panic!("unexpected {other:?}"),
    }
    assert!(matches!(out.completeness, Completeness::Partial(_)));
    assert_eq!(out.unsupported.len(), 1);
    assert!(!out.unsupported[0].data.is_empty());
}

#[test]
fn raw_dwg_bytes_are_not_treated_as_graphic_data() {
    let out = ProxyPlayer::default().inspect_raw_dwg(&[0xAB; 64]).unwrap();
    assert!(out.geometry.is_empty());
    assert_eq!(out.completeness, Completeness::Unverified);
}

// ---- acadrust 0.7.0 typed command records (synthetic bytes) ----
//
// Every payload below is hand-built from the documented acadrust 0.7.0 layout
// (`entities/proxy_graphics/records.rs` and `lwpolyline.rs`). They are
// synthetic: passing them proves our decoder matches that layout and the
// fail-closed contract, not any vendor sample.

fn point_bytes(point: [f64; 3]) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    for value in point {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

fn two_point_record(record_type: u32, first: [f64; 3], second: [f64; 3]) -> Vec<u8> {
    let mut payload = point_bytes(first);
    payload.extend_from_slice(&point_bytes(second));
    encode_for_test(record_type, &payload)
}

fn mesh_record(rows: u32, columns: u32, points: &[[f64; 3]], traits: &[u8]) -> Vec<u8> {
    let mut payload = rows.to_le_bytes().to_vec();
    payload.extend_from_slice(&columns.to_le_bytes());
    for point in points {
        payload.extend_from_slice(&point_bytes(*point));
    }
    payload.extend_from_slice(traits);
    encode_for_test(8, &payload)
}

fn shell_record(points: &[[f64; 3]], face_list: &[i32], traits: &[u8]) -> Vec<u8> {
    let mut payload = (points.len() as u32).to_le_bytes().to_vec();
    for point in points {
        payload.extend_from_slice(&point_bytes(*point));
    }
    payload.extend_from_slice(&(face_list.len() as u32).to_le_bytes());
    for entry in face_list {
        payload.extend_from_slice(&entry.to_le_bytes());
    }
    payload.extend_from_slice(traits);
    encode_for_test(9, &payload)
}

/// Canonical DWG bit writer for a type-33 payload (mirrors the upstream
/// `Out` encoder: bit short/long/double, MSB-first).
#[derive(Default)]
struct BitWriter {
    data: Vec<u8>,
    used: usize,
}

impl BitWriter {
    fn put(&mut self, value: u64, count: usize) {
        for index in (0..count).rev() {
            if self.used.is_multiple_of(8) {
                self.data.push(0);
            }
            if (value >> index) & 1 == 1 {
                *self.data.last_mut().expect("a byte was pushed") |= 0x80 >> (self.used % 8);
            }
            self.used += 1;
        }
    }

    fn bit_short(&mut self, value: u16) {
        match value {
            0 => self.put(2, 2),
            256 => self.put(3, 2),
            1..=255 => {
                self.put(1, 2);
                self.put(u64::from(value), 8);
            }
            _ => {
                self.put(0, 2);
                self.put(u64::from(value & 0xFF), 8);
                self.put(u64::from(value >> 8), 8);
            }
        }
    }

    fn bit_long(&mut self, value: i32) {
        match value {
            0 => self.put(2, 2),
            1..=255 => {
                self.put(1, 2);
                self.put(value as u64, 8);
            }
            _ => {
                self.put(0, 2);
                for byte in value.to_le_bytes() {
                    self.put(u64::from(byte), 8);
                }
            }
        }
    }

    fn raw_double(&mut self, value: f64) {
        for byte in value.to_le_bytes() {
            self.put(u64::from(byte), 8);
        }
    }

    fn bit_double(&mut self, value: f64) {
        if value.to_bits() == 1.0f64.to_bits() {
            self.put(1, 2);
        } else if value.to_bits() == 0 {
            self.put(2, 2);
        } else {
            self.put(0, 2);
            self.raw_double(value);
        }
    }

    fn default_double(&mut self, value: f64, default: f64) {
        if value.to_bits() == default.to_bits() {
            self.put(0, 2);
        } else {
            self.put(3, 2);
            self.raw_double(value);
        }
    }

    fn payload(self) -> Vec<u8> {
        let mut payload = (self.data.len() as u32).to_le_bytes().to_vec();
        payload.extend_from_slice(&self.data);
        while !(8 + payload.len()).is_multiple_of(4) {
            payload.push(0);
        }
        payload
    }
}

fn lwpolyline_record(
    points: &[[f64; 2]],
    closed: bool,
    elevation: Option<f64>,
    extrusion: Option<[f64; 3]>,
    bulges: &[f64],
    const_width: Option<f64>,
) -> Vec<u8> {
    let mut flags: u16 = if closed { 512 } else { 0 };
    if const_width.is_some() {
        flags |= 4;
    }
    if elevation.is_some() {
        flags |= 8;
    }
    if extrusion.is_some() {
        flags |= 1;
    }
    if !bulges.is_empty() {
        flags |= 16;
    }
    let mut writer = BitWriter::default();
    writer.bit_short(flags);
    if let Some(value) = const_width {
        writer.bit_double(value);
    }
    if let Some(value) = elevation {
        writer.bit_double(value);
    }
    if let Some(values) = extrusion {
        for value in values {
            writer.bit_double(value);
        }
    }
    writer.bit_long(points.len() as i32);
    if !bulges.is_empty() {
        writer.bit_long(bulges.len() as i32);
    }
    for (index, point) in points.iter().enumerate() {
        if index == 0 {
            writer.raw_double(point[0]);
            writer.raw_double(point[1]);
        } else {
            writer.default_double(point[0], points[index - 1][0]);
            writer.default_double(point[1], points[index - 1][1]);
        }
    }
    for value in bulges {
        writer.bit_double(*value);
    }
    encode_for_test(33, &writer.payload())
}

fn replay_one(record_type: u32, payload: &[u8]) -> ProxyOutput {
    let data = metafile::concat(&[encode_for_test(record_type, payload)]);
    ProxyPlayer::default().replay(&source(), &data).unwrap()
}

fn partial_reasons(output: &ProxyOutput) -> &[String] {
    match &output.completeness {
        Completeness::Partial(reasons) => reasons,
        other => panic!("expected Partial completeness, got {other:?}"),
    }
}

#[test]
fn typed_xline_and_ray_records_produce_partial_segments() {
    let data = metafile::concat(&[
        two_point_record(12, [1.0, 2.0, 0.0], [4.0, 2.0, 0.0]),
        two_point_record(13, [0.0, 0.0, 0.0], [0.0, 5.0, 0.0]),
    ]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 2);
    let reasons = partial_reasons(&out);
    assert!(reasons.iter().any(|r| r == crate::records::XLINE_PARTIAL));
    assert!(reasons.iter().any(|r| r == crate::records::RAY_PARTIAL));
    match &out.geometry[0] {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(
                *start,
                Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0
                }
            );
            assert_eq!(
                *end,
                Point3 {
                    x: 4.0,
                    y: 2.0,
                    z: 0.0
                }
            );
        }
        other => panic!("unexpected XLine geometry {other:?}"),
    }
    match &out.geometry[1] {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(
                *start,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0
                }
            );
            assert_eq!(
                *end,
                Point3 {
                    x: 0.0,
                    y: 5.0,
                    z: 0.0
                }
            );
        }
        other => panic!("unexpected Ray geometry {other:?}"),
    }
}

#[test]
fn typed_lwpolyline_decodes_world_and_mirrored_ocs_geometry() {
    let data = metafile::concat(&[
        lwpolyline_record(
            &[[0.0, 0.0], [4.0, 0.0], [4.0, 2.0]],
            true,
            Some(3.0),
            None,
            &[0.5, 0.0, 0.0],
            Some(0.25),
        ),
        lwpolyline_record(
            &[[1.0, 2.0], [3.0, 2.0]],
            false,
            Some(2.0),
            Some([0.0, 0.0, -1.0]),
            &[0.5, 0.0],
            None,
        ),
    ]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 2);
    assert_eq!(out.completeness, Completeness::Complete);
    match &out.geometry[0] {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert!(*closed);
            assert_eq!(points.len(), 3);
            assert_eq!(
                points[0],
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 3.0
                }
            );
            assert_eq!(
                points[1],
                Point3 {
                    x: 4.0,
                    y: 0.0,
                    z: 3.0
                }
            );
            assert_eq!(
                points[2],
                Point3 {
                    x: 4.0,
                    y: 2.0,
                    z: 3.0
                }
            );
            assert_eq!(*bulges, vec![0.5, 0.0, 0.0]);
            assert!((*width - 0.25).abs() < 1e-12);
        }
        other => panic!("unexpected LwPolyline geometry {other:?}"),
    }
    match &out.geometry[1] {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert!(!*closed);
            assert_eq!(points.len(), 2);
            // A -Z extrusion mirrors the OCS plane: (x, y, e) -> (-x, y, -e),
            // and the bulge sign flips with the mirrored plane.
            assert_eq!(
                points[0],
                Point3 {
                    x: -1.0,
                    y: 2.0,
                    z: -2.0
                }
            );
            assert_eq!(
                points[1],
                Point3 {
                    x: -3.0,
                    y: 2.0,
                    z: -2.0
                }
            );
            assert_eq!(*bulges, vec![-0.5, 0.0]);
            assert_eq!(*width, 0.0);
        }
        other => panic!("unexpected mirrored LwPolyline geometry {other:?}"),
    }
}

#[test]
fn typed_lwpolyline_bulge_count_mismatch_is_named_partial() {
    let record = lwpolyline_record(&[[0.0, 0.0], [2.0, 0.0]], false, None, None, &[0.5], None);
    let out = replay_one(33, {
        // The record is already framed: unwrap its payload from the record.
        &record[8..]
    });
    let reasons = partial_reasons(&out);
    assert!(reasons
        .iter()
        .any(|r| r == crate::records::LWPLOYLINE_BULGE_COUNT));
    match &out.geometry[0] {
        SemanticGeometry::Polyline { bulges, .. } => assert_eq!(*bulges, vec![0.5, 0.0]),
        other => panic!("unexpected LwPolyline geometry {other:?}"),
    }
}

#[test]
fn typed_mesh_and_shell_records_decode_to_display_meshes_partial() {
    let mesh = mesh_record(
        2,
        2,
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
        &[0xAA, 0xBB],
    );
    let shell = shell_record(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        &[4, 0, 1, 2, 3],
        &[],
    );
    let data = metafile::concat(&[mesh, shell]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 2);
    let reasons = partial_reasons(&out);
    assert!(reasons.iter().any(|r| r == crate::records::MESH_PARTIAL));
    assert!(reasons
        .iter()
        .any(|r| r == crate::records::MESH_TRAITS_RETAINED));
    assert!(reasons.iter().any(|r| r == crate::records::SHELL_PARTIAL));
    for geometry in &out.geometry {
        let SemanticGeometry::Mesh(mesh) = geometry else {
            panic!("Mesh/Shell must decode to a display Mesh, got {geometry:?}");
        };
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles.len(), 2);
        assert!(mesh.normals.is_empty());
        assert!(mesh.uvs.is_empty());
    }
    // The mesh traits payload is retained verbatim as data, never interpreted.
    assert!(out
        .retained
        .iter()
        .any(|r| r.record_type == 8 && r.data == vec![0xAA, 0xBB]));
}

#[test]
fn shell_hole_faces_are_not_filled_and_fail_closed_partial() {
    let record = shell_record(
        &[
            [0.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [4.0, 4.0, 0.0],
            [0.0, 4.0, 0.0],
            [1.0, 1.0, 0.0],
            [2.0, 1.0, 0.0],
            [1.0, 2.0, 0.0],
        ],
        &[4, 0, 1, 2, 3, -3, 4, 5, 6],
        &[],
    );
    let out = replay_one(9, &record[8..]);
    assert!(
        out.geometry.is_empty(),
        "a face with a hole must not be drawn as a solid face: {:?}",
        out.geometry
    );
    let reasons = partial_reasons(&out);
    assert!(reasons.iter().any(|r| r == crate::records::SHELL_HOLES));
    assert!(reasons.iter().any(|r| r == crate::records::SHELL_EMPTY));
    assert!(out
        .retained
        .iter()
        .any(|r| r.record_type == 9 && r.data.as_slice() == &record[8..]));
}

#[test]
fn typed_state_commands_are_retained_and_mark_the_stream_partial() {
    let data = metafile::concat(&[
        encode_for_test(26, b"Normal"),
        encode_for_test(27, &[0x10, 0x20]),
        encode_for_test(28, &[]),
        encode_for_test(30, &[0x30, 0x40, 0x50]),
        text_record("after"),
    ]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(
        out.geometry.len(),
        1,
        "retained state records must not stop later geometry records"
    );
    let reasons = partial_reasons(&out);
    for expected in [
        crate::records::PLOT_STYLE_NAME_RETAINED,
        crate::records::PUSH_CLIP_RETAINED,
        crate::records::POP_CLIP_RETAINED,
        crate::records::PUSH_TRANSFORM2_RETAINED,
    ] {
        assert!(
            reasons.iter().any(|r| r == expected),
            "missing reason {expected:?} in {reasons:?}"
        );
    }
    let retained: Vec<(u32, &[u8])> = out
        .retained
        .iter()
        .map(|record| (record.record_type, record.data.as_slice()))
        .collect();
    let empty: &[u8] = &[];
    assert!(retained.contains(&(26, b"Normal".as_slice())));
    assert!(retained.contains(&(27, &[0x10u8, 0x20][..])));
    assert!(retained.contains(&(28, empty)));
    assert!(retained.contains(&(30, &[0x30u8, 0x40, 0x50][..])));
    assert!(out.unsupported.is_empty());
}

#[test]
fn typed_circle_polyline_and_fill_records_decode_cleanly() {
    let mut circle_payload = point_bytes([0.0, 0.0, 0.0]);
    circle_payload.extend_from_slice(&2.5f64.to_le_bytes());
    circle_payload.extend_from_slice(&point_bytes([0.0, 0.0, 1.0]));
    let mut polyline_payload = 3u32.to_le_bytes().to_vec();
    for point in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]] {
        polyline_payload.extend_from_slice(&point_bytes(point));
    }
    let data = metafile::concat(&[
        encode_for_test(2, &circle_payload),
        encode_for_test(6, &polyline_payload),
        encode_for_test(20, &2u32.to_le_bytes()),
    ]);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert_eq!(out.geometry.len(), 2);
    assert_eq!(out.completeness, Completeness::Complete);
    assert!(out.retained.is_empty());
    match &out.geometry[0] {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert_eq!(
                *center,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0
                }
            );
            assert_eq!(
                *normal,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0
                }
            );
            assert!((*radius - 2.5).abs() < 1e-12);
        }
        other => panic!("unexpected Circle geometry {other:?}"),
    }
    match &out.geometry[1] {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(points.len(), 3);
            assert!(bulges.is_empty());
            assert!(!*closed);
            assert_eq!(*width, 0.0);
        }
        other => panic!("unexpected Polyline geometry {other:?}"),
    }
}

#[test]
fn malformed_typed_payloads_are_corrupt_with_raw_bytes_retained() {
    let mut circle_truncated = point_bytes([0.0, 0.0, 0.0]);
    circle_truncated.extend_from_slice(&2.5f64.to_le_bytes());
    let mesh_truncated = mesh_record(2, 2, &[[0.0, 0.0, 0.0]], &[]);
    let shell_bad_index = shell_record(
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
        &[3, 0, 1, 9],
        &[],
    );
    let cases: Vec<(u32, Vec<u8>, &str)> = vec![
        (2, circle_truncated, "truncated"),
        (8, mesh_truncated[8..].to_vec(), "vertex count"),
        (9, shell_bad_index[8..].to_vec(), "outside the vertex list"),
        (14, 257u32.to_le_bytes().to_vec(), "ColorIndex"),
        (20, 3u32.to_le_bytes().to_vec(), "Fill"),
        (29, vec![0u8; 100], "truncated"),
        (31, vec![1u8], "trailing"),
        (33, 100u32.to_le_bytes().to_vec(), "bit-stream length"),
        (51, vec![1u8, 0, 0, 0], "Compatibility51Zero"),
    ];
    for (record_type, payload, needle) in cases {
        let out = replay_one(record_type, &payload);
        assert!(
            out.geometry.is_empty(),
            "malformed record {record_type} must not emit geometry"
        );
        assert_eq!(out.unsupported.len(), 1, "record {record_type}");
        assert_eq!(out.unsupported[0].record_type, record_type);
        assert_eq!(out.unsupported[0].data, payload);
        assert!(
            out.unsupported[0].reason.contains(needle),
            "record {record_type}: {:?}",
            out.unsupported[0].reason
        );
        assert!(out
            .diagnostics
            .iter()
            .any(|d| d.code == "proxy.corrupt" && d.message.contains(needle)));
        assert!(matches!(out.completeness, Completeness::Missing(_)));
    }
}

#[test]
fn transform_nesting_above_the_limit_is_rejected() {
    let push = vec![0u8; 128];
    let mut records: Vec<Vec<u8>> = (0..17).map(|_| encode_for_test(29, &push)).collect();
    let data = metafile::concat(&records);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert!(out.geometry.is_empty());
    assert!(out
        .unsupported
        .iter()
        .any(|r| r.record_type == 29 && r.reason.contains("nesting limit")));
    assert!(out
        .diagnostics
        .iter()
        .any(|d| d.code == "proxy.limit" && d.message.contains("nest transforms")));
    assert!(matches!(out.completeness, Completeness::Missing(_)));
    assert_eq!(
        out.retained.iter().filter(|r| r.record_type == 29).count(),
        16
    );

    // Pops release the depth again: 16 pushes, 16 pops, then one more push is
    // legal and re-enters at depth 1.
    records.truncate(16);
    records.extend((0..16).map(|_| encode_for_test(31, &[])));
    records.push(encode_for_test(29, &push));
    let data = metafile::concat(&records);
    let out = ProxyPlayer::default().replay(&source(), &data).unwrap();
    assert!(
        !out.unsupported
            .iter()
            .any(|r| r.reason.contains("nesting limit")),
        "pops must release transform depth: {:?}",
        out.unsupported
    );
    assert_eq!(
        out.retained.iter().filter(|r| r.record_type == 29).count(),
        17
    );
    assert!(matches!(out.completeness, Completeness::Partial(_)));
}

#[test]
fn unicode_text_requires_the_exact_padded_length() {
    let mut payload = vec![0u8; KnownOpcodeDecoder::UNICODE_TEXT_FIXED];
    payload[72..80].copy_from_slice(&2.5f64.to_le_bytes());
    for unit in "room".encode_utf16() {
        payload.extend_from_slice(&unit.to_le_bytes());
    }
    payload.extend_from_slice(&0u16.to_le_bytes());
    // "room" ends at 106 bytes and must be padded to 108; omit the padding.
    let out = replay_one(36, &payload);
    assert!(out.geometry.is_empty());
    assert_eq!(out.unsupported.len(), 1);
    assert_eq!(out.unsupported[0].record_type, 36);
    assert_eq!(out.unsupported[0].data, payload);
    assert!(
        out.unsupported[0].reason.contains("padded record"),
        "{:?}",
        out.unsupported[0].reason
    );
    // The padded form (as acadrust's encoder writes it) decodes cleanly.
    while !(8 + payload.len()).is_multiple_of(4) {
        payload.push(0);
    }
    let out = replay_one(36, &payload);
    assert_eq!(out.geometry.len(), 1);
    assert_eq!(out.completeness, Completeness::Complete);
}


fn expect_err(result: CadResult<DecodedPointCloud>, marker: &str) -> CadError {
    match result {
        Ok(_) => panic!("expected error containing {marker}"),
        Err(error) => {
            let text = match &error {
                CadError::InvalidInput(message)
                | CadError::Unsupported(message)
                | CadError::CorruptData(message) => message.clone(),
                other => format!("{other:?}"),
            };
            assert!(
                text.starts_with(marker),
                "error {text:?} does not start with {marker:?}"
            );
            error
        }
    }
}

fn xyz_line(x: &str, y: &str, z: &str) -> String {
    format!("{x} {y} {z}")
}

fn las_header(version_minor: u8, format: u8, record_len: u16, count: u32) -> Vec<u8> {
    let mut header = vec![0u8; 227];
    header[0..4].copy_from_slice(b"LASF");
    header[24] = 1;
    header[25] = version_minor;
    header[94..96].copy_from_slice(&227u16.to_le_bytes());
    header[96..100].copy_from_slice(&227u32.to_le_bytes());
    header[104] = format;
    header[105..107].copy_from_slice(&record_len.to_le_bytes());
    header[107..111].copy_from_slice(&count.to_le_bytes());
    for offset in [131usize, 139, 147] {
        header[offset..offset + 8].copy_from_slice(&0.01f64.to_le_bytes());
    }
    header
}

fn las_format_2_record(x: i32, y: i32, z: i32, intensity: u16, rgb: [u16; 3]) -> Vec<u8> {
    let mut record = vec![0u8; 26];
    record[0..4].copy_from_slice(&x.to_le_bytes());
    record[4..8].copy_from_slice(&y.to_le_bytes());
    record[8..12].copy_from_slice(&z.to_le_bytes());
    record[12..14].copy_from_slice(&intensity.to_le_bytes());
    record[20..22].copy_from_slice(&rgb[0].to_le_bytes());
    record[22..24].copy_from_slice(&rgb[1].to_le_bytes());
    record[24..26].copy_from_slice(&rgb[2].to_le_bytes());
    record
}

#[test]
fn point_cloud_format_extensions_and_labels_are_stable() {
    let table = [
        (PointCloudFormat::Las, "las"),
        (PointCloudFormat::Ply, "ply"),
        (PointCloudFormat::Pcd, "pcd"),
        (PointCloudFormat::Xyz, "xyz"),
        (PointCloudFormat::Pts, "pts"),
        (PointCloudFormat::Ptx, "ptx"),
        (PointCloudFormat::Csv, "csv"),
    ];
    for (format, extension) in table {
        assert_eq!(format.extension(), extension);
        assert!(!format.label().is_empty());
    }
}

#[test]
fn resource_key_is_sha256_prefix_plus_extension() {
    // sha256("abc") = ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
    let key = point_cloud_resource_key(b"abc", PointCloudFormat::Xyz);
    assert_eq!(key, "ba7816bf8f01cfea414140de5dae2223.xyz");
    assert_eq!(key.len(), 36);
    assert!(key
        .chars()
        .take(32)
        .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()));
    let other = point_cloud_resource_key(b"abcd", PointCloudFormat::Las);
    assert_ne!(key, other);
    assert!(other.ends_with(".las"));
}

#[test]
fn las_1_2_format_2_decodes_xyz_and_rgb() {
    let mut bytes = las_header(2, 2, 26, 2);
    bytes.extend_from_slice(&las_format_2_record(
        100,
        -50,
        25,
        1000,
        [0xFFFF, 0x8000, 0],
    ));
    bytes.extend_from_slice(&las_format_2_record(200, 0, -100, 0, [0, 0xFFFF, 0xFFFF]));
    assert_eq!(detect_point_cloud(&bytes), Some(PointCloudFormat::Las));
    let decoded = decode_point_cloud(&bytes, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Las);
    assert_eq!(decoded.point_count, 2);
    assert_eq!(decoded.points.len(), 2);
    assert_eq!(
        decoded.points[0],
        Point3 {
            x: 1.0,
            y: -0.5,
            z: 0.25
        }
    );
    assert_eq!(
        decoded.points[1],
        Point3 {
            x: 2.0,
            y: 0.0,
            z: -1.0
        }
    );
    assert_eq!(decoded.colors, Some(vec![[255, 128, 0], [0, 255, 255]]));
    assert_eq!(
        decoded.bounds.0,
        Point3 {
            x: 1.0,
            y: -0.5,
            z: -1.0
        }
    );
    assert_eq!(
        decoded.bounds.1,
        Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.25
        }
    );
    assert!(decoded
        .notes
        .iter()
        .any(|note| note.contains("las version 1.2")));
}

#[test]
fn las_format_0_uses_intensity_as_grayscale() {
    let mut bytes = las_header(2, 0, 20, 1);
    let mut record = vec![0u8; 20];
    record[0..4].copy_from_slice(&1i32.to_le_bytes());
    record[4..8].copy_from_slice(&2i32.to_le_bytes());
    record[8..12].copy_from_slice(&3i32.to_le_bytes());
    record[12..14].copy_from_slice(&0xFFFFu16.to_le_bytes());
    bytes.extend_from_slice(&record);
    let decoded = decode_point_cloud(&bytes, None).unwrap();
    assert_eq!(decoded.colors, Some(vec![[255, 255, 255]]));
}

#[test]
fn las_rejects_compression_and_truncation_and_limit() {
    let mut compressed = las_header(2, 2, 26, 0);
    compressed[104] = 0x80 | 2;
    expect_err(
        decode_point_cloud(&compressed, None),
        "pointcloud.unsupported_compression:",
    );

    let mut global_compressed = las_header(2, 2, 26, 0);
    global_compressed[6..8].copy_from_slice(&1u16.to_le_bytes());
    expect_err(
        decode_point_cloud(&global_compressed, None),
        "pointcloud.unsupported_compression:",
    );

    let mut truncated = las_header(2, 2, 26, 1);
    truncated.extend_from_slice(&[0u8; 10]);
    expect_err(decode_point_cloud(&truncated, None), "pointcloud.corrupt:");

    let short = b"LASF\x00\x00";
    expect_err(
        decode_point_cloud(short, Some(PointCloudFormat::Las)),
        "pointcloud.corrupt:",
    );

    let over = las_header(2, 0, 20, (POINT_CLOUD_MAX_POINTS as u32).saturating_add(1));
    expect_err(
        decode_point_cloud(&over, Some(PointCloudFormat::Las)),
        "pointcloud.limit:",
    );
}

#[test]
fn ply_ascii_decodes_rgb_and_skips_extra_properties() {
    let input = b"ply
format ascii 1.0
comment point cloud fixture
element vertex 2
property float x
property float y
property float z
property uchar red
property uchar green
property uchar blue
property float confidence
end_header
0 0 0 255 0 0 0.5
1 2 3 0 255 0 0.75
";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Ply));
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Ply);
    assert_eq!(
        decoded.points,
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0
            },
        ]
    );
    assert_eq!(decoded.colors, Some(vec![[255, 0, 0], [0, 255, 0]]));
    assert_eq!(
        decoded.bounds.0,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert_eq!(
        decoded.bounds.1,
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
}

#[test]
fn ply_binary_little_endian_decodes_intensity_grayscale() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(
        b"ply
format binary_little_endian 1.0
element vertex 2
property float x
property float y
property float z
property ushort intensity
end_header
",
    );
    let mut push_point = |x: f32, y: f32, z: f32, intensity: u16| {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&y.to_le_bytes());
        bytes.extend_from_slice(&z.to_le_bytes());
        bytes.extend_from_slice(&intensity.to_le_bytes());
    };
    push_point(1.0, 2.0, 3.0, 0xFFFF);
    push_point(-1.0, 0.0, 0.5, 0);
    let decoded = decode_point_cloud(&bytes, None).unwrap();
    assert_eq!(
        decoded.points[0],
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
    assert_eq!(
        decoded.points[1],
        Point3 {
            x: -1.0,
            y: 0.0,
            z: 0.5
        }
    );
    assert_eq!(decoded.colors, Some(vec![[255, 255, 255], [0, 0, 0]]));
    assert_eq!(
        decoded.bounds.0,
        Point3 {
            x: -1.0,
            y: 0.0,
            z: 0.5
        }
    );
    assert_eq!(
        decoded.bounds.1,
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
}

#[test]
fn ply_binary_big_endian_decodes_xyz_and_uchar_rgb() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(
        b"ply
format binary_big_endian 1.0
element vertex 1
property float x
property float y
property float z
property uchar r
property uchar g
property uchar b
end_header
",
    );
    for value in [1.5f32, -2.5, 3.0] {
        bytes.extend_from_slice(&value.to_be_bytes());
    }
    bytes.extend_from_slice(&[10, 20, 30]);
    let decoded = decode_point_cloud(&bytes, None).unwrap();
    assert_eq!(
        decoded.points,
        vec![Point3 {
            x: 1.5,
            y: -2.5,
            z: 3.0
        }]
    );
    assert_eq!(decoded.colors, Some(vec![[10, 20, 30]]));
}

#[test]
fn ply_with_faces_is_not_claimed_but_hint_decodes_vertices() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(
        b"ply
format ascii 1.0
element vertex 3
property float x
property float y
property float z
element face 1
property list uchar int vertex_indices
end_header
0 0 0
1 0 0
0 1 0
3 0 1 2
",
    );
    assert_eq!(detect_point_cloud(&bytes), None);
    expect_err(
        decode_point_cloud(&bytes, None),
        "pointcloud.unsupported_format:",
    );
    let decoded = decode_point_cloud(&bytes, Some(PointCloudFormat::Ply)).unwrap();
    assert_eq!(decoded.point_count, 3);
    assert_eq!(
        decoded.points[2],
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0
        }
    );
    assert!(decoded.notes.iter().any(|note| note.contains("face")));
}

#[test]
fn ply_zero_faces_is_claimed() {
    let input = b"ply
format ascii 1.0
element vertex 1
property float x
property float y
property float z
element face 0
property list uchar int vertex_indices
end_header
1 2 3
";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Ply));
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(
        decoded.points[0],
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
}

#[test]
fn ply_rejects_truncated_and_oversized_headers() {
    let truncated = b"ply
format ascii 1.0
element vertex 1
property float x
property float y
property float z
end_header
1 2
";
    expect_err(
        decode_point_cloud(truncated, Some(PointCloudFormat::Ply)),
        "pointcloud.corrupt:",
    );

    let over = format!(
        "ply\nformat ascii 1.0\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nend_header\n",
        POINT_CLOUD_MAX_POINTS + 1
    );
    expect_err(
        decode_point_cloud(over.as_bytes(), Some(PointCloudFormat::Ply)),
        "pointcloud.limit:",
    );
}

#[test]
fn pcd_ascii_decodes_packed_rgb() {
    let input = b"# .PCD v0.7 - Point Cloud Data file format
VERSION 0.7
FIELDS x y z rgb
SIZE 4 4 4 4
TYPE F F F U
COUNT 1 1 1 1
WIDTH 2
HEIGHT 1
POINTS 2
DATA ascii
1.0 2.0 3.0 16711680
4.0 5.0 6.0 255
";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Pcd));
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Pcd);
    assert_eq!(
        decoded.points,
        vec![
            Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0
            },
            Point3 {
                x: 4.0,
                y: 5.0,
                z: 6.0
            },
        ]
    );
    assert_eq!(decoded.colors, Some(vec![[255, 0, 0], [0, 0, 255]]));
    assert_eq!(
        decoded.bounds.0,
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
    assert_eq!(
        decoded.bounds.1,
        Point3 {
            x: 4.0,
            y: 5.0,
            z: 6.0
        }
    );
}

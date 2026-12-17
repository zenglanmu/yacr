//! Unit tests for point-cloud detection and decoding.

use super::*;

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

#[test]
fn pcd_binary_decodes_points_and_rgb() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(
        b"VERSION 0.7
FIELDS x y z rgb
SIZE 4 4 4 4
TYPE F F F U
COUNT 1 1 1 1
POINTS 2
DATA binary
",
    );
    for (x, y, z, rgb) in [
        (1.0f32, 2.0f32, 3.0f32, 0x00FF0000u32),
        (4.0f32, 5.0f32, 6.0f32, 0x0000FF00u32),
    ] {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&y.to_le_bytes());
        bytes.extend_from_slice(&z.to_le_bytes());
        bytes.extend_from_slice(&rgb.to_le_bytes());
    }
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
            x: 4.0,
            y: 5.0,
            z: 6.0
        }
    );
    assert_eq!(decoded.colors, Some(vec![[255, 0, 0], [0, 255, 0]]));
}

#[test]
fn pcd_ascii_intensity_becomes_grayscale() {
    let input = b"FIELDS x y z intensity\nSIZE 4 4 4 4\nTYPE F F F F\nCOUNT 1 1 1 1\nPOINTS 1\nDATA ascii\n1 2 3 0.5\n";
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(decoded.colors, Some(vec![[128, 128, 128]]));
}

#[test]
fn pcd_rejects_binary_compressed_and_truncation_and_limit() {
    let compressed = b"FIELDS x y z\nSIZE 4 4 4\nTYPE F F F\nPOINTS 1\nDATA binary_compressed\n";
    expect_err(
        decode_point_cloud(compressed, None),
        "pointcloud.unsupported_compression:",
    );

    let truncated =
        b"FIELDS x y z\nSIZE 4 4 4\nTYPE F F F\nPOINTS 2\nDATA binary\n\x00\x00\x80\x3f";
    expect_err(decode_point_cloud(truncated, None), "pointcloud.corrupt:");

    let over = format!(
        "FIELDS x y z\nSIZE 4 4 4\nTYPE F F F\nPOINTS {}\nDATA ascii\n",
        POINT_CLOUD_MAX_POINTS + 1
    );
    expect_err(
        decode_point_cloud(over.as_bytes(), None),
        "pointcloud.limit:",
    );
}

#[test]
fn xyz_decodes_whitespace_rows_comments_and_rgb() {
    let input = b"# header comment
1 2 3 255 0 128
4 5 6 0 255 0
";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Xyz));
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Xyz);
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
    assert_eq!(decoded.colors, Some(vec![[255, 0, 128], [0, 255, 0]]));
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

#[test]
fn xyz_intensity_becomes_grayscale_and_rejects_non_finite() {
    let input = b"1 2 3 200\n4 5 6 0\n";
    let decoded = decode_point_cloud(input, Some(PointCloudFormat::Xyz)).unwrap();
    assert_eq!(decoded.colors, Some(vec![[200, 200, 200], [0, 0, 0]]));
    assert_eq!(decoded.points[1].z, 6.0);

    let bad = b"1 inf 3\n";
    expect_err(
        decode_point_cloud(bad, Some(PointCloudFormat::Xyz)),
        "pointcloud.corrupt:",
    );
    let nan = b"1 2 3 1.0\n1 NaN 3 2.0\n";
    expect_err(
        decode_point_cloud(nan, Some(PointCloudFormat::Xyz)),
        "pointcloud.corrupt:",
    );
}

#[test]
fn pts_with_count_and_7_columns_decodes_rgb() {
    let input = b"2
1 2 3 50 10 20 30
4 5 6 100 40 50 60
";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Pts));
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Pts);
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
    assert_eq!(decoded.colors, Some(vec![[10, 20, 30], [40, 50, 60]]));
    assert!(decoded
        .notes
        .iter()
        .any(|note| note.contains("leading point count")));
}

#[test]
fn pts_without_count_and_4_columns_uses_intensity() {
    let input = b"1 2 3 0.5\n4 5 6 255\n";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Xyz));
    let decoded = decode_point_cloud(input, Some(PointCloudFormat::Pts)).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Pts);
    assert_eq!(decoded.colors, Some(vec![[128, 128, 128], [255, 255, 255]]));
}

#[test]
fn pts_rejects_count_mismatch_and_limit() {
    let short = b"2\n1 2 3 50 10 20 30\n";
    expect_err(
        decode_point_cloud(short, Some(PointCloudFormat::Pts)),
        "pointcloud.corrupt:",
    );
    let over = format!("{}\n1 2 3 0 1 2 3\n", POINT_CLOUD_MAX_POINTS + 1);
    expect_err(
        decode_point_cloud(over.as_bytes(), Some(PointCloudFormat::Pts)),
        "pointcloud.limit:",
    );
}

#[test]
fn ptx_skips_matrix_and_decodes_points() {
    let input = b"2
1 0 0 0
0 1 0 0
0 0 1 0
0 0 0 1
10 20 30 255 1 2 3
40 50 60 128 4 5 6
";
    assert_eq!(detect_point_cloud(input), Some(PointCloudFormat::Ptx));
    let decoded = decode_point_cloud(input, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Ptx);
    assert_eq!(
        decoded.points,
        vec![
            Point3 {
                x: 10.0,
                y: 20.0,
                z: 30.0
            },
            Point3 {
                x: 40.0,
                y: 50.0,
                z: 60.0
            },
        ]
    );
    assert_eq!(decoded.colors, Some(vec![[1, 2, 3], [4, 5, 6]]));
    assert!(decoded
        .notes
        .iter()
        .any(|note| note.contains("matrix skipped")));
}

#[test]
fn ptx_rejects_truncated_and_limit() {
    let truncated = b"2\n1 0 0 0\n0 1 0 0\n0 0 1 0\n0 0 0 1\n10 20 30 255 1 2 3\n";
    expect_err(
        decode_point_cloud(truncated, Some(PointCloudFormat::Ptx)),
        "pointcloud.corrupt:",
    );
    let over = format!(
        "{}\n1 0 0 0\n0 1 0 0\n0 0 1 0\n0 0 0 1\n",
        POINT_CLOUD_MAX_POINTS + 1
    );
    expect_err(
        decode_point_cloud(over.as_bytes(), Some(PointCloudFormat::Ptx)),
        "pointcloud.limit:",
    );
}

#[test]
fn csv_comma_and_semicolon_with_header_decode() {
    let comma = b"x,y,z,r,g,b\n1,2,3,255,0,0\n4,5,6,0,255,0\n";
    assert_eq!(detect_point_cloud(comma), Some(PointCloudFormat::Csv));
    let decoded = decode_point_cloud(comma, None).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Csv);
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
    assert_eq!(decoded.colors, Some(vec![[255, 0, 0], [0, 255, 0]]));

    let semicolon = b"1;2;3;0.5\n4;5;6;1.0\n";
    assert_eq!(detect_point_cloud(semicolon), Some(PointCloudFormat::Csv));
    let decoded = decode_point_cloud(semicolon, Some(PointCloudFormat::Csv)).unwrap();
    assert_eq!(decoded.colors, Some(vec![[128, 128, 128], [255, 255, 255]]));
}

#[test]
fn csv_rejects_malformed_rows() {
    let bad_columns = b"1,2,3,4,5\n";
    expect_err(
        decode_point_cloud(bad_columns, Some(PointCloudFormat::Csv)),
        "pointcloud.corrupt:",
    );
    let no_delimiter = b"1 2 3\n";
    expect_err(
        decode_point_cloud(no_delimiter, Some(PointCloudFormat::Csv)),
        "pointcloud.corrupt:",
    );
}

#[test]
fn detection_does_not_claim_dxf_or_empty_or_garbage() {
    let dxf = b"0\nSECTION\n2\nHEADER\n0\nENDSEC\n0\nEOF\n";
    assert_eq!(detect_point_cloud(dxf), None);
    expect_err(
        decode_point_cloud(dxf, None),
        "pointcloud.unsupported_format:",
    );
    assert_eq!(detect_point_cloud(b""), None);
    assert_eq!(detect_point_cloud(b"   \n# only a comment\n"), None);
    expect_err(decode_point_cloud(b"", None), "pointcloud.empty:");
    expect_err(
        decode_point_cloud(b"   \n# only a comment\n", Some(PointCloudFormat::Xyz)),
        "pointcloud.empty:",
    );
    assert_eq!(detect_point_cloud(&[0xff, 0xfe, 0xfd]), None);
}

#[test]
fn format_hint_wins_over_ambiguous_text_detection() {
    let input = xyz_line("1", "2", "3") + "\n";
    assert_eq!(
        detect_point_cloud(input.as_bytes()),
        Some(PointCloudFormat::Xyz)
    );
    let decoded = decode_point_cloud(input.as_bytes(), Some(PointCloudFormat::Xyz)).unwrap();
    assert_eq!(decoded.format, PointCloudFormat::Xyz);
    let decoded_pts = decode_point_cloud(input.as_bytes(), Some(PointCloudFormat::Pts)).unwrap();
    assert_eq!(decoded_pts.format, PointCloudFormat::Pts);
}

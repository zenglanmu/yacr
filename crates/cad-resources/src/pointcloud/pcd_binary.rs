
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

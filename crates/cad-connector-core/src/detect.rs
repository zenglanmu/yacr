//! Conservative format sniffing shared by the import dispatcher.
//!
//! This never parses a drawing and never relaxes a format's own validation. It
//! answers exactly one question — which [`Importer`](crate::Importer) should be
//! handed the bytes — and answers `Unknown` rather than guessing.
//!
//! The DWG/DXF arms are byte-for-byte the predicates the acadrust adapter used
//! before this module existed (`looks_like_dwg` plus the ASCII/binary DXF
//! section test). They are copied, not "improved": format detection changing
//! would silently change which files reach the DWG reader.

#![allow(unused_imports, unused_macros)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dwg_signature_is_dwg() {
        assert_eq!(detect_format(b"AC1027\x00\x00"), DrawingFormat::Dwg);
    }

    #[test]
    fn ascii_dxf_section_stream_is_dxf() {
        assert_eq!(
            detect_format(b"0\nSECTION\n2\nHEADER\n0\nENDSEC\n0\nEOF\n"),
            DrawingFormat::Dxf
        );
    }

    #[test]
    fn binary_dxf_signature_is_dxf() {
        assert_eq!(
            detect_format(b"AutoCAD Binary DXF\r\n\x1a\0rest"),
            DrawingFormat::Dxf
        );
    }

    #[test]
    fn obj_comments_and_blank_lines_are_skipped() {
        assert_eq!(
            detect_format(b"# exported by a tool\n\nv 0 0 0\nf 1 1 1\n"),
            DrawingFormat::Obj
        );
    }

    #[test]
    fn obj_accepts_every_documented_opening_directive() {
        for directive in OBJ_OPENING_DIRECTIVES {
            let bytes = format!("{directive} something\n");
            assert_eq!(
                detect_format(bytes.as_bytes()),
                DrawingFormat::Obj,
                "directive {directive} must open an OBJ file"
            );
        }
    }

    #[test]
    fn ascii_stl_header_is_stl() {
        assert_eq!(
            detect_format(b"solid cube\nfacet normal 0 0 1\nouter loop\n"),
            DrawingFormat::Stl
        );
    }

    #[test]
    fn binary_stl_layout_is_stl() {
        // 80-byte header + count=1 + one 50-byte facet.
        let mut bytes = vec![0u8; 84];
        bytes[80..84].copy_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 50]);
        assert_eq!(detect_format(&bytes), DrawingFormat::Stl);
    }

    /// A minimal binary glTF container: magic, version, total length.
    fn glb_header(version: u32) -> Vec<u8> {
        let mut bytes = b"glTF".to_vec();
        bytes.extend_from_slice(&version.to_le_bytes());
        bytes.extend_from_slice(&20u32.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 8]);
        bytes
    }

    #[test]
    fn a_version_2_glb_header_is_gltf() {
        assert_eq!(detect_format(&glb_header(2)), DrawingFormat::Gltf);
    }

    #[test]
    fn a_version_1_glb_header_is_not_gltf() {
        // glTF 1.0 is a different format: the version is part of the signature.
        assert_eq!(detect_format(&glb_header(1)), DrawingFormat::Unknown);
        // A truncated header (fewer than the 12 fixed bytes) is not a container.
        assert_eq!(
            detect_format(b"glTF\x02\x00\x00\x00"),
            DrawingFormat::Unknown
        );
    }

    #[test]
    fn a_json_gltf_document_is_gltf() {
        assert_eq!(
            detect_format(br#"{"asset":{"version":"2.0"}}"#),
            DrawingFormat::Gltf
        );
        assert_eq!(
            DrawingFormat::Gltf.label(),
            "glTF 2.0 (.gltf/.glb)",
            "both container spellings are one label"
        );
        // A BOM and leading whitespace are tolerated, as the reader tolerates
        // them.
        assert_eq!(
            detect_format(b"\xEF\xBB\xBF\n  {\"asset\": {\"version\": \"2.0\"}}"),
            DrawingFormat::Gltf
        );
    }

    #[test]
    fn a_json_object_without_the_asset_block_is_not_gltf() {
        // JSON, but not glTF: the required `asset`/`version` block is missing.
        assert_eq!(detect_format(br#"{"foo":1}"#), DrawingFormat::Unknown);
        // Non-JSON never reaches the JSON arm even when it carries the words.
        assert_eq!(
            detect_format(b"asset version {\"asset\":{\"version\":\"2.0\"}}"),
            DrawingFormat::Unknown
        );
    }

    /// The fixed `.skp` header: the document type record, a version record and
    /// the 16-byte model GUID (the signature is only the first record).
    fn skp_header(document_type: &str) -> Vec<u8> {
        fn record(text: &str) -> Vec<u8> {
            let mut bytes = vec![0xFF, 0xFE, 0xFF, text.encode_utf16().count() as u8];
            for unit in text.encode_utf16() {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            bytes
        }
        let mut bytes = record(document_type);
        bytes.extend_from_slice(&record("{17.3.116}"));
        bytes.extend_from_slice(&[0u8; 16]);
        bytes
    }

    #[test]
    fn sketchup_header_is_skp() {
        assert_eq!(
            detect_format(&skp_header("SketchUp Model")),
            DrawingFormat::Skp
        );
        // The signature is the record itself, so trailing container bytes do
        // not change the answer.
        assert_eq!(
            detect_format(&[skp_header("SketchUp Model"), vec![0u8; 64]].concat()),
            DrawingFormat::Skp
        );
    }

    #[test]
    fn a_sketchup_header_with_a_wrong_document_type_is_not_skp() {
        assert_eq!(
            detect_format(&skp_header("SketchUp LayOut")),
            DrawingFormat::Unknown
        );
        assert_eq!(
            detect_format(&skp_header("Sketchup Model")),
            DrawingFormat::Unknown
        );
    }

    #[test]
    fn a_truncated_sketchup_header_is_not_skp() {
        let bytes = skp_header("SketchUp Model");
        // 31 bytes: the marker and 13½ code units are not the signature.
        assert_eq!(detect_format(&bytes[..31]), DrawingFormat::Unknown);
        // The first four bytes alone are not enough either.
        assert_eq!(detect_format(&bytes[..4]), DrawingFormat::Unknown);
    }

    #[test]
    fn v7_design_file_header_is_dgn() {
        for header in [
            [0x08, 0x05, 0x17, 0x00],
            [0x08, 0x09, 0xFE, 0x02],
            [0xC8, 0x09, 0xFE, 0x02],
        ] {
            assert_eq!(
                detect_format(&header),
                DrawingFormat::Dgn,
                "magic {header:02X?} must be DGN"
            );
        }
        // The fixture itself is the committed V7 sample.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/dgn/smalltest.dgn");
        let bytes = std::fs::read(path).expect("fixture is committed");
        assert_eq!(detect_format(&bytes), DrawingFormat::Dgn);
        assert_eq!(DrawingFormat::Dgn.label(), "Bentley DGN V7 (MicroStation)");
    }

    #[test]
    fn a_dgn_near_miss_is_not_dgn() {
        // Six of the seven non-matching bytes of the V7 forms are not enough,
        // and neither is a truncated header.
        assert_eq!(detect_format(&[0x08, 0x05, 0x17]), DrawingFormat::Unknown);
        assert_eq!(
            detect_format(&[0x08, 0x05, 0x18, 0x00, b'r', b'e', b's', b't']),
            DrawingFormat::Unknown
        );
        assert_eq!(
            detect_format(&[0x09, 0x09, 0xFE, 0x02, b'r', b'e', b's', b't']),
            DrawingFormat::Unknown
        );
    }

    #[test]
    fn the_v8_fixture_is_an_ole_container_not_a_dwg() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/dgn/test_dgnv8.dgn");
        let bytes = std::fs::read(path).expect("fixture is committed");
        assert_eq!(detect_format(&bytes), DrawingFormat::Ole);
    }

    #[test]
    fn ole_magic_is_the_ole_container() {
        assert_eq!(
            detect_format(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1rest"),
            DrawingFormat::Ole
        );
        assert_eq!(
            DrawingFormat::Ole.label(),
            "OLE compound file (Revit or DGN V8)"
        );
        // Seven bytes are not enough, and a near-miss is not OLE.
        assert_eq!(detect_format(b"\xD0\xCF\x11\xE0"), DrawingFormat::Unknown);
        assert_eq!(
            detect_format(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE2"),
            DrawingFormat::Unknown
        );
        // glTF is a user-visible connector; the 8-byte truncated header is
        // still `Unknown` because the GLB probe requires the 12-byte header and
        // version 2.
        assert_eq!(
            detect_format(b"glTF\x02\x00\x00\x00"),
            DrawingFormat::Unknown
        );
    }

    #[test]
    fn unknown_text_is_not_obj() {
        assert_eq!(detect_format(b"hello world\n"), DrawingFormat::Unknown);
        assert_eq!(detect_format(b""), DrawingFormat::Unknown);
        assert_eq!(detect_format(b"\xde\xad\xbe\xef"), DrawingFormat::Unknown);
        assert_eq!(detect_format(b"OFFICE\n"), DrawingFormat::Unknown);
        assert_eq!(detect_format(b"plywood\n"), DrawingFormat::Unknown);
    }

    #[test]
    fn ply_magic_is_ply_in_every_encoding() {
        assert_eq!(
            detect_format(b"ply\nformat ascii 1.0\nelement vertex 0\nend_header\n"),
            DrawingFormat::Ply
        );
        assert_eq!(
            detect_format(b"ply\r\nformat binary_little_endian 1.0\r\nend_header\r\n"),
            DrawingFormat::Ply
        );
        assert_eq!(
            detect_format(b"ply\nformat binary_big_endian 1.0\nelement vertex 0\nend_header\n"),
            DrawingFormat::Ply
        );
    }

    #[test]
    fn off_and_coff_are_off() {
        assert_eq!(
            detect_format(b"# a comment\n\nOFF\n4 2 0\n"),
            DrawingFormat::Off
        );
        assert_eq!(detect_format(b"COFF\n4 2 0\n"), DrawingFormat::Off);
    }

    #[test]
    fn known_off_variants_are_routed_to_the_off_adapter_for_explicit_refusal() {
        for variant in OFF_FAMILY_PREFIXES {
            let bytes = format!("{variant}\n1 0 0\n");
            assert_eq!(
                detect_format(bytes.as_bytes()),
                DrawingFormat::Off,
                "variant {variant} must reach the OFF adapter, not Unknown"
            );
        }
    }

    #[test]
    fn iso_10303_21_exchange_header_is_step() {
        let ap214 = b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\n";
        assert_eq!(detect_format(ap214), DrawingFormat::Step);
        let ap242 = b"\xef\xbb\xbf  ISO-10303-21;\r\nHEADER;\r\nFILE_SCHEMA(('AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF'));\r\n";
        assert_eq!(detect_format(ap242), DrawingFormat::Step);
    }

    #[test]
    fn ifc_file_schema_is_ifc_not_step() {
        for schema in ["IFC2X3", "IFC4", "IFC4X3", "IFC4X3_ADD2", "IFC4X1"] {
            let bytes = format!("ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('{schema}'));\nENDSEC;\n");
            assert_eq!(
                detect_format(bytes.as_bytes()),
                DrawingFormat::Ifc,
                "schema {schema} must be refused as IFC, not routed to STEP"
            );
        }
    }

    #[test]
    fn file_schema_text_is_returned_verbatim() {
        let bytes = b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\n";
        assert_eq!(
            step_file_schema(bytes).as_deref(),
            Some("FILE_SCHEMA(('AUTOMOTIVE_DESIGN'))")
        );
        assert_eq!(ifc_schema(bytes), None);
    }
}
mod drawing_format;
pub(crate) use drawing_format::{
    contains, looks_like_dgn, looks_like_dwg, looks_like_dxf, looks_like_gltf, looks_like_obj,
    looks_like_off, looks_like_ole, looks_like_ply, looks_like_skp, looks_like_step,
    looks_like_stl, OBJ_OPENING_DIRECTIVES,
};
pub use drawing_format::{
    detect_format, ifc_schema, step_file_schema, DrawingFormat, OFF_FAMILY_PREFIXES,
};

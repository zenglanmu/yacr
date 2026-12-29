
/// Normalize one absolute local drawing path for **exact** comparison.
///
/// Returns `None` when the value cannot be compared reliably: empty, a URI, a
/// UNC path, a relative path, a control character, or a `..` that would climb
/// above the root. Both `/` and `\` separators are accepted and unified, `.`
/// segments are dropped, `..` pops one segment, and a drive letter is
/// upper-cased (`c:/a` -> `C:/a`). The suffix and the directory spelling keep
/// their case: two paths are equal only when the normalized strings are equal,
/// so no case-folding guess is made for a case-sensitive filesystem.
pub fn normalize_drawing_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    if trimmed.contains("://") {
        return None;
    }
    let unified = trimmed.replace('\\', "/");
    if unified.starts_with("//") {
        return None;
    }
    let (prefix, rest) = if let Some(rest) = unified.strip_prefix('/') {
        ("/".to_string(), rest)
    } else {
        let bytes = unified.as_bytes();
        if bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && bytes[2] == b'/'
        {
            (
                format!("{}:", (bytes[0] as char).to_ascii_uppercase()),
                &unified[3..],
            )
        } else {
            return None;
        }
    };
    let mut segments: Vec<&str> = Vec::new();
    for segment in rest.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            other => segments.push(other),
        }
    }
    if prefix == "/" {
        Some(format!("/{}", segments.join("/")))
    } else {
        Some(format!("{prefix}/{}", segments.join("/")))
    }
}

/// Whether a normalized path names a DWG file (case-insensitive suffix).
pub fn normalized_path_is_dwg(normalized: &str) -> bool {
    let lower = normalized.to_ascii_lowercase();
    lower.ends_with(".dwg") && lower.len() > 4
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\u{feff}[DWF6Version]\r\n\
Ver=1\r\n\
[DWF6MinorVersion]\r\n\
MinorVer=1\r\n\
[DWF6Sheet:Plan-Sheet A]\r\n\
DWG=C:\\Work\\Plan.dwg\r\n\
Layout=Sheet A\r\n\
Setup=\r\n\
OriginalSheetPath=C:\\Work\\Plan.dwg\r\n\
Has Plot Port=0\r\n\
Has3DDWF=0\r\n\
Extra Key=kept\r\n\
[DWF6Sheet:Plan-Sheet B]\r\n\
DWG=C:\\Work\\Plan.dwg\r\n\
Layout=Sheet B\r\n\
Setup=Monochrome\r\n\
Has Plot Port=1\r\n\
Has3DDWF=false\r\n\
[Target]\r\n\
Type=2\r\n\
DWF=C:\\Out\\set.dwfx\r\n\
OUT=C:\\Out\r\n\
PWD=\r\n\
TargetExtra=x=y\r\n\
[AutoCAD Block Data]\r\n\
IncludeBlockInfo=0\r\n\
BlockTmplFilePath=\r\n\
[SheetSet Properties]\r\n\
IsSheetSet=FALSE\r\n\
NoOfCopies=1\r\n\
3DDWFOptions=0 0\r\n\
PromptForDwfName=TRUE\r\n\
[Custom Section]\r\n\
Anything=goes\r\n";

    #[test]
    fn parses_the_real_sample_shape_and_preserves_order_and_unknowns() {
        let doc = parse_dsd(SAMPLE.as_bytes()).expect("the sample parses");
        assert_eq!(doc.version, "1");
        assert_eq!(doc.minor_version, "1");
        assert_eq!(doc.sheets.len(), 2);
        assert_eq!(doc.sheets[0].sheet_name, "Plan-Sheet A");
        assert_eq!(doc.sheets[0].dwg, "C:\\Work\\Plan.dwg");
        assert_eq!(doc.sheets[0].layout, "Sheet A");
        assert_eq!(doc.sheets[0].setup, "");
        assert_eq!(
            doc.sheets[0].original_sheet_path.as_deref(),
            Some("C:\\Work\\Plan.dwg")
        );
        assert_eq!(doc.sheets[0].has_plot_port, Some(false));
        assert_eq!(doc.sheets[0].has_3ddwf, Some(false));
        assert_eq!(
            doc.sheets[0].unknown_keys,
            vec![DsdKeyValue {
                key: "Extra Key".into(),
                value: "kept".into()
            }]
        );
        assert_eq!(doc.sheets[1].sheet_name, "Plan-Sheet B");
        assert_eq!(doc.sheets[1].setup, "Monochrome");
        assert_eq!(doc.sheets[1].has_plot_port, Some(true));
        assert_eq!(doc.sheets[1].has_3ddwf, Some(false));
        assert_eq!(doc.target.target_type, "2");
        assert_eq!(doc.target.dwf.as_deref(), Some("C:\\Out\\set.dwfx"));
        assert_eq!(doc.target.out.as_deref(), Some("C:\\Out"));
        assert!(!doc.target.has_pwd);
        assert!(!doc.has_pwd);
        assert_eq!(
            doc.target.unknown_keys,
            vec![DsdKeyValue {
                key: "TargetExtra".into(),
                value: "x=y".into()
            }]
        );
        assert_eq!(doc.block_data.len(), 2);
        assert_eq!(
            sheet_set_property(&doc, "3DDWFOptions"),
            Some("0 0"),
            "property lookup is case-insensitive"
        );
        assert!(!dsd_3d_options_requested(&doc));
        assert_eq!(doc.unknown_sections.len(), 1);
        assert_eq!(doc.unknown_sections[0].name, "Custom Section");
        assert_eq!(
            doc.unknown_sections[0].keys,
            vec![DsdKeyValue {
                key: "Anything".into(),
                value: "goes".into()
            }]
        );
    }

    #[test]
    fn pwd_is_reported_only_as_a_boolean_and_never_kept() {
        let text = "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/work/plan.dwg\nLayout=A\n\
[Target]\nType=2\nPWD=super-secret\n\
[SheetSet Properties]\nPWD=nested-secret\n";
        let doc = parse_dsd(text.as_bytes()).expect("parses");
        assert!(doc.has_pwd);
        assert!(doc.target.has_pwd);
        let debug = format!("{doc:?}");
        assert!(!debug.contains("super-secret"), "{debug}");
        assert!(!debug.contains("nested-secret"), "{debug}");
        assert!(doc
            .target
            .unknown_keys
            .iter()
            .all(|pair| !pair.key.eq_ignore_ascii_case("PWD")));
        assert!(doc
            .sheet_set_properties
            .iter()
            .all(|pair| !pair.key.eq_ignore_ascii_case("PWD")));
    }

    #[test]
    fn duplicate_sections_and_keys_are_stable_refusals() {
        let duplicate_section = "[DWF6Version]\nVer=1\n[DWF6Version]\nVer=2\n";
        let error = parse_dsd(duplicate_section.as_bytes()).unwrap_err();
        assert!(
            error.starts_with("publish.dsd.duplicate_section"),
            "{error}"
        );

        let duplicate_sheet = "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/a.dwg\nLayout=A\n[dwf6sheet:a]\nDWG=/a.dwg\nLayout=A\n";
        let error = parse_dsd(duplicate_sheet.as_bytes()).unwrap_err();
        assert!(
            error.starts_with("publish.dsd.duplicate_section"),
            "{error}"
        );

        let duplicate_key = "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/a.dwg\nLayout=A\nlayout=B\n";
        let error = parse_dsd(duplicate_key.as_bytes()).unwrap_err();
        assert!(error.starts_with("publish.dsd.duplicate_key"), "{error}");

        let duplicate_pwd = "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/a.dwg\nLayout=A\n[Target]\nType=2\nPWD=a\npwd=b\n";
        let error = parse_dsd(duplicate_pwd.as_bytes()).unwrap_err();
        assert!(error.starts_with("publish.dsd.duplicate_key"), "{error}");
    }

    #[test]
    fn missing_sections_and_keys_are_stable_refusals() {
        let cases: [(&str, &str); 8] = [
            (
                "[DWF6MinorVersion]\nMinorVer=1\n[DWF6Sheet:A]\nDWG=/a.dwg\nLayout=A\n\
[Target]\nType=2\n",
                "publish.dsd.missing_section: [DWF6Version]",
            ),
            (
                "[DWF6Version]\n[DWF6MinorVersion]\nMinorVer=1\n[DWF6Sheet:A]\nDWG=/a.dwg\n\
Layout=A\n[Target]\nType=2\n",
                "publish.dsd.missing_key: [DWF6Version] has no `Ver`",
            ),
            (
                "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/a.dwg\nLayout=A\n",
                "publish.dsd.missing_section: [Target]",
            ),
            (
                "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/a.dwg\nLayout=A\n[Target]\nDWF=/o.dwf\n",
                "publish.dsd.missing_key: [Target] has no `Type`",
            ),
            (
                "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nLayout=A\n[Target]\nType=2\n",
                "publish.dsd.missing_key: [DWF6Sheet:A] has no `DWG`",
            ),
            (
                "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/a.dwg\n[Target]\nType=2\n",
                "publish.dsd.missing_key: [DWF6Sheet:A] has no `Layout`",
            ),
            (
                "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n[Target]\nType=2\n",
                "publish.dsd.no_sheets",
            ),
            ("", "publish.dsd.no_sections"),
        ];
        for (text, code) in cases {
            let error = parse_dsd(text.as_bytes()).unwrap_err();
            assert!(error.contains(code), "{text:?}: {error}");
        }
    }

    #[test]
    fn malformed_lines_and_bytes_are_stable_refusals() {
        let cases: [(&str, &str); 7] = [
            ("Ver=1\n", "publish.dsd.malformed: line 1"),
            ("[DWF6Version\nVer=1\n", "publish.dsd.malformed: line 1"),
            ("[]\n", "publish.dsd.malformed: line 1"),
            (
                "[DWF6Version]\nnot-a-key-value\n",
                "publish.dsd.malformed: line 2",
            ),
            ("[DWF6Version]\n=1\n", "publish.dsd.malformed: line 2"),
            (
                "[DWF6Version]\nVer=1\n[DWF6Version]\n",
                "publish.dsd.duplicate_section",
            ),
            (
                "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n[DWF6Sheet:A]\n\
DWG=/a.dwg\nLayout=A\nHas3DDWF=maybe\n[Target]\nType=2\n",
                "publish.dsd.malformed: [DWF6Sheet:A] key `Has3DDWF`",
            ),
        ];
        for (text, code) in cases {
            let error = parse_dsd(text.as_bytes()).unwrap_err();
            assert!(error.contains(code), "{text:?}: {error}");
        }
        let invalid = parse_dsd(&[0xff, 0xfe, 0x00]).unwrap_err();
        assert!(invalid.starts_with("publish.dsd.not_utf8"), "{invalid}");
        let nul = parse_dsd(b"[DWF6Version]\nVer=1\x00\n").unwrap_err();
        assert!(nul.starts_with("publish.dsd.malformed"), "{nul}");
    }

    #[test]
    fn size_and_section_bounds_are_enforced_by_name() {
        let mut text = "[DWF6Version]\nVer=1\n".to_string();
        text.push_str(&"x".repeat(DSD_MAX_LINE_BYTES + 1));
        let error = parse_dsd(text.as_bytes()).unwrap_err();
        assert!(error.starts_with("publish.dsd.line_too_long"), "{error}");

        let mut many = String::new();
        for index in 0..=DSD_MAX_SECTIONS {
            many.push_str(&format!("[S{index}]\n"));
        }
        let error = parse_dsd(many.as_bytes()).unwrap_err();
        assert!(
            error.starts_with("publish.dsd.too_many_sections"),
            "{error}"
        );

        let mut huge = Vec::new();
        huge.resize(DSD_MAX_BYTES + 1, b'a');
        let error = parse_dsd(&huge).unwrap_err();
        assert!(error.starts_with("publish.dsd.too_large"), "{error}");
    }

    #[test]
    fn three_d_flags_are_read_from_the_sheet_and_the_properties() {
        let sheet = DsdSheet {
            section: "DWF6Sheet:A".into(),
            sheet_name: "A".into(),
            dwg: "/a.dwg".into(),
            layout: "A".into(),
            setup: String::new(),
            original_sheet_path: None,
            has_plot_port: None,
            has_3ddwf: Some(true),
            unknown_keys: Vec::new(),
        };
        assert!(dsd_sheet_has_3ddwf(&sheet));
        let mut doc = parse_dsd(SAMPLE.as_bytes()).unwrap();
        assert!(!dsd_3d_options_requested(&doc));
        doc.sheet_set_properties.push(DsdKeyValue {
            key: "3DDWFOptions".into(),
            value: "0 1".into(),
        });
        // The sample already carries `3DDWFOptions=0 0`, so replace it.
        let index = doc
            .sheet_set_properties
            .iter()
            .position(|pair| pair.key.eq_ignore_ascii_case("3DDWFOptions"))
            .expect("the sample carries 3DDWFOptions");
        doc.sheet_set_properties.remove(index);
        assert!(dsd_3d_options_requested(&doc));
    }

    #[test]
    fn drawing_path_normalization_is_exact_and_conservative() {
        assert_eq!(
            normalize_drawing_path("C:\\Work\\..\\Work\\.\\Plan.DWG").as_deref(),
            Some("C:/Work/Plan.DWG")
        );
        assert_eq!(
            normalize_drawing_path("c:/Work//Plan.dwg").as_deref(),
            Some("C:/Work/Plan.dwg")
        );
        assert_eq!(
            normalize_drawing_path("/tmp/dir/../plan.dwg").as_deref(),
            Some("/tmp/plan.dwg")
        );
        assert_eq!(normalize_drawing_path("plan.dwg"), None);
        assert_eq!(normalize_drawing_path("file:///tmp/plan.dwg"), None);
        assert_eq!(normalize_drawing_path("//server/share/plan.dwg"), None);
        assert_eq!(normalize_drawing_path("/../plan.dwg"), None);
        assert_eq!(normalize_drawing_path(" "), None);
        assert_eq!(
            normalize_drawing_path("/tmp/a.dwg"),
            normalize_drawing_path("/tmp/a.dwg")
        );
        assert_ne!(
            normalize_drawing_path("/tmp/A.dwg"),
            normalize_drawing_path("/tmp/a.dwg"),
            "spelling case is never folded"
        );
        assert!(normalized_path_is_dwg("/tmp/a.DWG"));
        assert!(!normalized_path_is_dwg("/tmp/a.dwg "));
        assert!(!normalized_path_is_dwg("/tmp/a.dwg.bak"));
        assert!(!normalized_path_is_dwg("/tmp/a.ymodel"));
    }
}

//! Read-only parser for PUBLISH sheet-list files (`.dsd`).
//!
//! A DSD file is a plain-text, INI-like description of a drawing set: one
//! `[DWF6Sheet:<sheet name>]` section per sheet in publish order (`DWG=`,
//! `Layout=`, `Setup=`, `OriginalSheetPath=`, `Has Plot Port=`, `Has3DDWF=`),
//! a `[Target]` section (`Type=`, `DWF=`, `OUT=`, `PWD=`), the version sections
//! `[DWF6Version]` / `[DWF6MinorVersion]`, `[AutoCAD Block Data]` and
//! `[SheetSet Properties]` with the publish options.
//!
//! The format is not published by the reference application: the layout above
//! follows the documented behaviour of Publish's *Load Sheet List* and a real
//! 2010-era sample. This parser is therefore deliberately honest:
//!
//! * **Unknown sections and keys are preserved**, never silently dropped, so a
//!   newer file's extra data is reported by the read-only preview instead of
//!   disappearing;
//! * **`PWD` is never retained**: the section key is recognised everywhere and
//!   reduced to a single [`DsdDocument::has_pwd`] / [`DsdTarget::has_pwd`] flag,
//!   so a password value cannot travel through the parse tree or the wire;
//! * **Duplicate sections, duplicate keys, missing required sections/keys and
//!   malformed lines are stable refusals** (`publish.dsd.*`), never a
//!   first-match guess;
//! * the parser reads bytes only: it writes nothing, applies nothing and has no
//!   filesystem access. `PUBLISH DSD` separately confirms everything it uses.
//!
//! Required structure: both version sections with their `Ver` / `MinorVer`
//! keys, `[Target]` with `Type`, and at least one `[DWF6Sheet:...]` section in
//! which `DWG` and `Layout` are non-empty. `Setup` may be absent or empty (that
//! is the "no named page setup" state); `[SheetSet Properties]` and
//! `[AutoCAD Block Data]` are optional.

use std::collections::BTreeSet;

/// Maximum accepted DSD file size (bytes). Larger files are refused by name
/// instead of being parsed without a bound.
pub const DSD_MAX_BYTES: usize = 4 * 1024 * 1024;

/// Maximum accepted line length (bytes, including the line terminator).
pub const DSD_MAX_LINE_BYTES: usize = 64 * 1024;

/// Maximum accepted number of sections in one DSD file.
pub const DSD_MAX_SECTIONS: usize = 4096;

/// One preserved `key=value` pair, with the key spelling from the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsdKeyValue {
    pub key: String,
    pub value: String,
}

/// One `[DWF6Sheet:<name>]` sheet section, in file (publish) order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsdSheet {
    /// The full section name as written inside the brackets.
    pub section: String,
    /// The sheet name after the `DWF6Sheet:` prefix.
    pub sheet_name: String,
    /// `DWG=` — the drawing the sheet refers to.
    pub dwg: String,
    /// `Layout=` — the layout name inside that drawing.
    pub layout: String,
    /// `Setup=` — the named page setup, empty when the file names none.
    pub setup: String,
    /// `OriginalSheetPath=` when present.
    pub original_sheet_path: Option<String>,
    /// `Has Plot Port=` when present.
    pub has_plot_port: Option<bool>,
    /// `Has3DDWF=` when present.
    pub has_3ddwf: Option<bool>,
    /// Every other key of this section, in file order.
    pub unknown_keys: Vec<DsdKeyValue>,
}

/// The `[Target]` section. The password value is never kept.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DsdTarget {
    /// `Type=` — the stored target type exactly as written.
    pub target_type: String,
    /// `DWF=` when present.
    pub dwf: Option<String>,
    /// `OUT=` when present.
    pub out: Option<String>,
    /// Whether a non-empty `PWD=` appeared anywhere in the file.
    pub has_pwd: bool,
    /// Every other key of `[Target]` (never `PWD`), in file order.
    pub unknown_keys: Vec<DsdKeyValue>,
}

/// A section this parser does not model, kept whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsdUnknownSection {
    pub name: String,
    pub keys: Vec<DsdKeyValue>,
}

/// The parsed read-only view of one DSD file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsdDocument {
    /// `[DWF6Version] Ver=` (required, non-empty).
    pub version: String,
    /// `[DWF6MinorVersion] MinorVer=` (required, non-empty).
    pub minor_version: String,
    /// Sheet sections in file order — the publish page order.
    pub sheets: Vec<DsdSheet>,
    pub target: DsdTarget,
    /// `[AutoCAD Block Data]` pairs, in file order.
    pub block_data: Vec<DsdKeyValue>,
    /// `[SheetSet Properties]` pairs, in file order (publish options).
    pub sheet_set_properties: Vec<DsdKeyValue>,
    /// Sections outside the modeled set, in file order.
    pub unknown_sections: Vec<DsdUnknownSection>,
    /// Keys of `[DWF6Version]` other than `Ver`.
    pub version_unknown_keys: Vec<DsdKeyValue>,
    /// Keys of `[DWF6MinorVersion]` other than `MinorVer`.
    pub minor_version_unknown_keys: Vec<DsdKeyValue>,
    /// Whether a non-empty `PWD=` appeared anywhere in the file.
    pub has_pwd: bool,
}

struct RawSection {
    name: String,
    keys: Vec<DsdKeyValue>,
    seen: BTreeSet<String>,
}

fn malformed(line: usize, detail: &str) -> String {
    format!("publish.dsd.malformed: line {line}: {detail}")
}

fn parse_flag(section: &str, key: &str, value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "0" | "false" | "no" => Ok(false),
        "1" | "true" | "yes" => Ok(true),
        _ => Err(format!(
            "publish.dsd.malformed: [{section}] key `{key}` is not a boolean value \
             (expected 0/1/true/false/yes/no)"
        )),
    }
}

/// Parse one DSD byte buffer. Every refusal starts with `publish.dsd.` (or
/// `publish.bp3.` at the session boundary before this parser is reached) and
/// leaves all caller state untouched.
pub fn parse_dsd(bytes: &[u8]) -> Result<DsdDocument, String> {
    if bytes.len() > DSD_MAX_BYTES {
        return Err(format!(
            "publish.dsd.too_large: the sheet list is {} bytes; the read limit is {} bytes",
            bytes.len(),
            DSD_MAX_BYTES
        ));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| "publish.dsd.not_utf8: the sheet list is not valid UTF-8 text".to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty() {
        return Err("publish.dsd.no_sections: the sheet list is empty".into());
    }

    let mut sections: Vec<RawSection> = Vec::new();
    let mut current: Option<RawSection> = None;
    let mut seen_sections: BTreeSet<String> = BTreeSet::new();
    let mut has_pwd = false;

    for (index, raw_line) in text.split('\n').enumerate() {
        let line_no = index + 1;
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line.len() > DSD_MAX_LINE_BYTES {
            return Err(format!(
                "publish.dsd.line_too_long: line {line_no} is {} bytes; the read limit is {} \
                 bytes",
                line.len(),
                DSD_MAX_LINE_BYTES
            ));
        }
        if line.chars().any(|ch| ch.is_control() && ch != '\t') {
            return Err(malformed(line_no, "the line contains a control character"));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if let Some(inner) = trimmed.strip_prefix('[') {
            let Some(name) = inner.strip_suffix(']') else {
                return Err(malformed(
                    line_no,
                    "the section header is not closed with `]`",
                ));
            };
            if name.contains('[') || name.contains(']') {
                return Err(malformed(line_no, "the section header contains a bracket"));
            }
            let name = name.trim();
            if name.is_empty() {
                return Err(malformed(line_no, "the section header has no name"));
            }
            if !seen_sections.insert(name.to_ascii_lowercase()) {
                return Err(format!(
                    "publish.dsd.duplicate_section: section [{name}] appears more than once"
                ));
            }
            if sections.len() + usize::from(current.is_some()) >= DSD_MAX_SECTIONS {
                return Err(format!(
                    "publish.dsd.too_many_sections: the sheet list has more than {DSD_MAX_SECTIONS} \
                     sections"
                ));
            }
            if let Some(section) = current.take() {
                sections.push(section);
            }
            current = Some(RawSection {
                name: name.to_string(),
                keys: Vec::new(),
                seen: BTreeSet::new(),
            });
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            return Err(malformed(
                line_no,
                "expected `Key=Value` or a `[Section]` header",
            ));
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty() {
            return Err(malformed(line_no, "the key before `=` is empty"));
        }
        let Some(section) = current.as_mut() else {
            return Err(malformed(
                line_no,
                "a key appears before any section header",
            ));
        };
        let key_lower = key.to_ascii_lowercase();
        if !section.seen.insert(key_lower) {
            return Err(format!(
                "publish.dsd.duplicate_key: [{}] repeats key `{key}`",
                section.name
            ));
        }
        // The password value is consumed here and never stored anywhere.
        if key.eq_ignore_ascii_case("PWD") {
            has_pwd = has_pwd || !value.is_empty();
            continue;
        }
        section.keys.push(DsdKeyValue {
            key: key.to_string(),
            value: value.to_string(),
        });
    }
    if let Some(section) = current.take() {
        sections.push(section);
    }

    let mut version: Option<String> = None;
    let mut minor_version: Option<String> = None;
    let mut version_unknown_keys = Vec::new();
    let mut minor_version_unknown_keys = Vec::new();
    let mut target: Option<DsdTarget> = None;
    let mut block_data = Vec::new();
    let mut sheet_set_properties = Vec::new();
    let mut sheets = Vec::new();
    let mut unknown_sections = Vec::new();

    for section in sections {
        let lower = section.name.to_ascii_lowercase();
        match lower.as_str() {
            "dwf6version" => {
                let mut found = None;
                for pair in section.keys {
                    if pair.key.eq_ignore_ascii_case("Ver") {
                        if pair.value.is_empty() {
                            return Err(format!(
                                "publish.dsd.missing_key: [{}] has an empty `Ver`",
                                section.name
                            ));
                        }
                        found = Some(pair.value);
                    } else {
                        version_unknown_keys.push(pair);
                    }
                }
                let Some(value) = found else {
                    return Err(format!(
                        "publish.dsd.missing_key: [{}] has no `Ver`",
                        section.name
                    ));
                };
                version = Some(value);
            }
            "dwf6minorversion" => {
                let mut found = None;
                for pair in section.keys {
                    if pair.key.eq_ignore_ascii_case("MinorVer") {
                        if pair.value.is_empty() {
                            return Err(format!(
                                "publish.dsd.missing_key: [{}] has an empty `MinorVer`",
                                section.name
                            ));
                        }
                        found = Some(pair.value);
                    } else {
                        minor_version_unknown_keys.push(pair);
                    }
                }
                let Some(value) = found else {
                    return Err(format!(
                        "publish.dsd.missing_key: [{}] has no `MinorVer`",
                        section.name
                    ));
                };
                minor_version = Some(value);
            }
            "target" => {
                let mut parsed = DsdTarget {
                    has_pwd,
                    ..DsdTarget::default()
                };
                let mut found_type = false;
                for pair in section.keys {
                    if pair.key.eq_ignore_ascii_case("Type") {
                        if pair.value.is_empty() {
                            return Err(format!(
                                "publish.dsd.missing_key: [{}] has an empty `Type`",
                                section.name
                            ));
                        }
                        parsed.target_type = pair.value;
                        found_type = true;
                    } else if pair.key.eq_ignore_ascii_case("DWF") {
                        parsed.dwf = Some(pair.value);
                    } else if pair.key.eq_ignore_ascii_case("OUT") {
                        parsed.out = Some(pair.value);
                    } else {
                        parsed.unknown_keys.push(pair);
                    }
                }
                if !found_type {
                    return Err(format!(
                        "publish.dsd.missing_key: [{}] has no `Type`",
                        section.name
                    ));
                }
                target = Some(parsed);
            }
            "autocad block data" => block_data = section.keys,
            "sheetset properties" => sheet_set_properties = section.keys,
            _ if lower.starts_with("dwf6sheet:") => {
                let sheet_name = section
                    .name
                    .get("DWF6Sheet:".len()..)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if sheet_name.is_empty() {
                    return Err(format!(
                        "publish.dsd.malformed: [{}] has no sheet name after `DWF6Sheet:`",
                        section.name
                    ));
                }
                let mut dwg: Option<String> = None;
                let mut layout: Option<String> = None;
                let mut setup = String::new();
                let mut original_sheet_path = None;
                let mut has_plot_port = None;
                let mut has_3ddwf = None;
                let mut unknown_keys = Vec::new();
                for pair in section.keys {
                    if pair.key.eq_ignore_ascii_case("DWG") {
                        if pair.value.is_empty() {
                            return Err(format!(
                                "publish.dsd.missing_key: [{}] has an empty `DWG`",
                                section.name
                            ));
                        }
                        dwg = Some(pair.value);
                    } else if pair.key.eq_ignore_ascii_case("Layout") {
                        if pair.value.is_empty() {
                            return Err(format!(
                                "publish.dsd.missing_key: [{}] has an empty `Layout`",
                                section.name
                            ));
                        }
                        layout = Some(pair.value);
                    } else if pair.key.eq_ignore_ascii_case("Setup") {
                        setup = pair.value;
                    } else if pair.key.eq_ignore_ascii_case("OriginalSheetPath") {
                        original_sheet_path = Some(pair.value);
                    } else if pair.key.eq_ignore_ascii_case("Has Plot Port") {
                        has_plot_port = Some(parse_flag(&section.name, &pair.key, &pair.value)?);
                    } else if pair.key.eq_ignore_ascii_case("Has3DDWF") {
                        has_3ddwf = Some(parse_flag(&section.name, &pair.key, &pair.value)?);
                    } else {
                        unknown_keys.push(pair);
                    }
                }
                let Some(dwg) = dwg else {
                    return Err(format!(
                        "publish.dsd.missing_key: [{}] has no `DWG`",
                        section.name
                    ));
                };
                let Some(layout) = layout else {
                    return Err(format!(
                        "publish.dsd.missing_key: [{}] has no `Layout`",
                        section.name
                    ));
                };
                sheets.push(DsdSheet {
                    section: section.name,
                    sheet_name,
                    dwg,
                    layout,
                    setup,
                    original_sheet_path,
                    has_plot_port,
                    has_3ddwf,
                    unknown_keys,
                });
            }
            _ => unknown_sections.push(DsdUnknownSection {
                name: section.name,
                keys: section.keys,
            }),
        }
    }

    let Some(version) = version else {
        return Err("publish.dsd.missing_section: [DWF6Version] is missing".into());
    };
    let Some(minor_version) = minor_version else {
        return Err("publish.dsd.missing_section: [DWF6MinorVersion] is missing".into());
    };
    let Some(mut target) = target else {
        return Err("publish.dsd.missing_section: [Target] is missing".into());
    };
    if sheets.is_empty() {
        return Err(
            "publish.dsd.no_sheets: the sheet list has no [DWF6Sheet:<name>] section".into(),
        );
    }
    target.has_pwd = has_pwd;
    Ok(DsdDocument {
        version,
        minor_version,
        sheets,
        target,
        block_data,
        sheet_set_properties,
        unknown_sections,
        version_unknown_keys,
        minor_version_unknown_keys,
        has_pwd,
    })
}

/// The value of a `[SheetSet Properties]` key, matching the key spelling
/// case-insensitively, or `None` when the file does not carry it.
pub fn sheet_set_property<'a>(document: &'a DsdDocument, key: &str) -> Option<&'a str> {
    document
        .sheet_set_properties
        .iter()
        .find(|pair| pair.key.eq_ignore_ascii_case(key))
        .map(|pair| pair.value.as_str())
}

/// Whether a raw `0/1/true/false/yes/no` flag value says "false". Unknown text
/// is not false: the caller treats it as set so nothing is silently ignored.
fn flag_is_false(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "0" | "false" | "no"
    )
}

/// Whether `3DDWFOptions` (a whitespace-separated list of numeric flags) asks
/// for anything beyond the all-zero default. A missing or all-zero value is
/// `false`; any non-zero token (or unreadable token) is `true`.
pub fn dsd_3d_options_requested(document: &DsdDocument) -> bool {
    let Some(value) = sheet_set_property(document, "3DDWFOptions") else {
        return false;
    };
    value.split_whitespace().any(|token| !flag_is_false(token))
}

/// Whether a sheet's `Has3DDWF=` flag asks for the 3D DWF publisher.
pub fn dsd_sheet_has_3ddwf(sheet: &DsdSheet) -> bool {
    sheet.has_3ddwf == Some(true)
}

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
                if segments.pop().is_none() {
                    return None;
                }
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

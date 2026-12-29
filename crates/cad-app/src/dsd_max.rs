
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

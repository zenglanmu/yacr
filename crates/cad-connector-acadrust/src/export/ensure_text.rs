/// Ensure a text style named `name` exists, returning the name to reference and
/// any conversion reasons.
///
/// A missing or empty name is substituted with `Standard`; a later different
/// font key on an already-defined style is ignored. Both are returned as
/// reasons so the caller can fold them into that one entity's `Converted`
/// outcome (never counted twice, never reported as `Exact`).
pub(crate) fn ensure_text_style(
    doc: &mut CadDocument,
    name: &str,
    font_key: Option<&str>,
) -> (String, Vec<String>) {
    let name = name.trim();
    if name.is_empty() {
        return (
            "Standard".to_string(),
            vec!["text has no style name; written with 'Standard'".to_string()],
        );
    }
    if let Some(existing) = doc.text_styles.get_mut(name) {
        // The resource key is a logical font key, not a platform path. First
        // writer wins; a later different key is reported, not silently ignored.
        if existing.font_file.is_empty() {
            if let Some(key) = font_key {
                existing.font_file = key.to_string();
            }
            return (name.to_string(), Vec::new());
        }
        if let Some(key) = font_key {
            if existing.font_file != key {
                return (
                    name.to_string(),
                    vec![format!(
                        "text style '{name}' already maps font '{}'; this text's font '{key}' is \
                         ignored",
                        existing.font_file
                    )],
                );
            }
        }
        return (name.to_string(), Vec::new());
    }
    let mut entry = TextStyle::new(name);
    if let Some(key) = font_key {
        entry.font_file = key.to_string();
    }
    doc.text_styles.add_or_replace(entry);
    (name.to_string(), Vec::new())
}

pub(super) fn linetype_entry(linetype: &DbLineType) -> DxfLineType {
    let mut entry = DxfLineType::new(linetype.name.clone());
    entry.elements = linetype
        .pattern
        .elements
        .iter()
        .map(|length| LineTypeElement {
            length: *length,
            complex: None,
        })
        .collect();
    entry.pattern_length = linetype.pattern.cycle;
    entry
}

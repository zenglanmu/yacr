
/// The most child fields one host row may carry. A hand-authored template is
/// far smaller; the bound only stops a corrupt archive from allocating without
/// limit.
pub const MAX_FIELDS_PER_HOST: usize = 64;

/// One child field of a `_text` container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpan {
    /// First byte of the cached display inside the host text.
    pub start: usize,
    /// One past the last byte of the cached display inside the host text.
    pub end: usize,
    /// The field evaluator id (`AcVar`, `AcVar.16.2`, `_text`, ...).
    pub evaluator: String,
    /// The full field code, including its `\f "..."` format suffix.
    pub code: String,
    /// The stored field format (acadrust `Field.format` / value format).
    pub format: String,
    /// The stored evaluation option bit set (acadrust `evaluation_option`).
    pub evaluation_option: i32,
    /// The raw cached display value (unescaped, even for MTEXT).
    pub display: String,
}

/// One host entity's field template and children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRow {
    /// The host `TEXT`/`MTEXT` entity.
    pub entity: EntityId,
    /// The `_text` container code (literal text plus `%<\_FldIdx N>%` markers).
    pub template: String,
    /// Whether the host is MTEXT (field displays escape backslashes in text).
    pub mtext: bool,
    /// Child fields in template order; index `i` is marker `%<\_FldIdx i>%`.
    pub fields: Vec<FieldSpan>,
}

fn is_marker_start(text: &str) -> bool {
    text.starts_with("%<")
}

/// Split a template into its literal segments and child indices.
///
/// Returns `(literals, indices)` where `literals.len() == indices.len() + 1`.
/// Every `%<` must open a well-formed `%<\_FldIdx N>%` marker; anything else
/// (a literal `%<`, a truncated marker, another marker family) is refused so a
/// template this model cannot round-trip is never stored.
fn split_template(template: &str) -> Option<(Vec<String>, Vec<usize>)> {
    let mut literals = Vec::new();
    let mut indices = Vec::new();
    let mut rest = template;
    loop {
        if let Some(at) = rest.find("%<") {
            if !is_marker_start(&rest[at..]) {
                return None;
            }
            literals.push(rest[..at].to_string());
            let after = &rest[at..];
            let end = after.find(">%")?;
            let inner = after[2..end].trim();
            let number = inner
                .strip_prefix("\\_FldIdx")?
                .trim()
                .parse::<usize>()
                .ok()?;
            if inner != format!("\\_FldIdx {number}") {
                return None;
            }
            indices.push(number);
            rest = &after[end + 2..];
        } else {
            literals.push(rest.to_string());
            break;
        }
    }
    Some((literals, indices))
}

fn escape_mtext(value: &str) -> String {
    value.replace('\\', "\\\\")
}

fn unescape_mtext(escaped: &str) -> Option<String> {
    let mut out = String::with_capacity(escaped.len());
    let mut chars = escaped.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                _ => return None,
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

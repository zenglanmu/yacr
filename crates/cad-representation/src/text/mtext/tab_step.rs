#![allow(unused_imports, unused_macros)]
use super::*;

/// Spaces a tab expands to.
///
/// Tabs are rendered as a fixed run of spaces rather than snapping the pen to
/// proportional tab stops, so `\t`/`^I` spacing is an explicit approximation
/// (see the module-level limitations).
pub(crate) const TAB_STEP: usize = 4;
/// Consume a `\X...;` parameter code whose value begins at `start` (the index
/// just after the code letter), returning the index just past the terminating
/// `;` — or the end of input when no `;` is present.
pub(crate) fn skip_param_code(chars: &[char], start: usize) -> usize {
    let mut j = start;
    while j < chars.len() && chars[j] != ';' {
        j += 1;
    }
    if j < chars.len() {
        j + 1
    } else {
        j
    }
}
/// Parse MTEXT/TEXT control content into a structured run list.
///
/// `base_height` is the entity's nominal em height in world units; `\H` values
/// are resolved against it (absolute heights are used as-is, relative factors
/// multiply the current height). The result always has at least one paragraph.
///
/// Malformed or unrecognised escapes never panic: an unrecognised `\X` is
/// rendered literally and reported through [`TextFormatIssue`], while a
/// recognised code with a bad value is consumed and reported.
pub fn parse_mtext(raw: &str, base_height: f64) -> ParsedText {
    MTextParser::new(raw, base_height).run()
}
/// Project an MTEXT/TEXT control value onto the plain text it draws.
///
/// Runs the **same** tokenizer as [`parse_mtext`] — it is not a second parser —
/// and records, for every drawn character, the raw markup byte range that
/// produced it. Formatting codes therefore contribute no characters, `\P`/`\N`/
/// `^J`/literal newlines contribute one `'\n'` each, and escapes (`\~`, `%%d`,
/// `\U+XXXX`) contribute the character they decode to.
///
/// The result is for search/replace: it changes no rendering behaviour, and
/// [`parse_mtext`] remains the only path that produces drawable geometry.
pub fn mtext_projection(raw: &str) -> MTextProjection {
    MTextParser::new(raw, 1.0).projection()
}
/// Active span style while parsing; `{`/`}` push and pop a clone of this.
#[derive(Clone)]
pub(crate) struct ParseState {
    pub(crate) font: Option<String>,
    /// Absolute height override from a non-relative `\H`.
    pub(crate) height_abs: Option<f64>,
    /// Relative height multiplier (on the base height, or on `height_abs`).
    pub(crate) height_mul: f64,
    pub(crate) width_factor: f64,
    pub(crate) oblique_deg: f64,
    pub(crate) color: Option<TextColor>,
    pub(crate) line_align: Option<u8>,
    pub(crate) underline: bool,
    pub(crate) overline: bool,
    pub(crate) strike: bool,
}
impl ParseState {
    pub(crate) fn new() -> Self {
        ParseState {
            font: None,
            height_abs: None,
            height_mul: 1.0,
            width_factor: 1.0,
            oblique_deg: 0.0,
            color: None,
            line_align: None,
            underline: false,
            overline: false,
            strike: false,
        }
    }
}
pub(crate) struct MTextParser {
    pub(crate) chars: Vec<char>,
    pub(crate) pos: usize,
    /// Byte offset of every input character plus the input length, so a char
    /// index can be reported as a byte range in the original string.
    pub(crate) raw_offsets: Vec<usize>,
    /// Char index where the token currently being parsed starts.
    pub(crate) token_start: usize,
    /// Whether the plain-text projection is being recorded (search/replace).
    pub(crate) record: bool,
    pub(crate) projected: Vec<ProjectedChar>,
    pub(crate) base_height: f64,
    pub(crate) stack: Vec<ParseState>,
    pub(crate) current: ParseState,
    pub(crate) lines: Vec<TextLine>,
    pub(crate) runs: Vec<TextRun>,
    pub(crate) buf: String,
    pub(crate) issues: Vec<TextFormatIssue>,
}

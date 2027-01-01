//! `C:QUOTE` / `C:DELIM` template directives for `ATTEXT` CDF output
//! (Round 63).
//!
//! Official basis: Autodesk "About Setting Up an Attribute Extraction Template
//! File" (AutoCAD 2023/2026/2027 help): by default a CDF record separates its
//! fields with a comma and encloses character fields in single quotes; the two
//! template records `C:QUOTE c` (character string delimiter) and `C:DELIM c`
//! (field delimiter) override those defaults, and "the first nonblank
//! character following the C:QUOTE or C:DELIM field name becomes the
//! respective delimiter character". The quote delimiter "must not be set to a
//! character that can appear in a character field; similarly, the field
//! delimiter must not be set to a character that can appear in a numeric
//! field".
//!
//! Bounded rules in this build:
//!
//! * the directive takes exactly one non-blank, non-control character after
//!   the name (any single Unicode scalar is accepted and written verbatim);
//!   a missing argument, a blank or control character, a multi-character token
//!   and trailing text are `attext.template` (the official reader takes the
//!   first non-blank character and ignores the rest; this build refuses the
//!   trailing text instead of silently dropping it);
//! * the directive name is ASCII case-insensitive and may appear before,
//!   between or after the field lines: the effect is global, not positional;
//! * each directive may appear at most once (`attext.template`), directives
//!   neither count toward `ATTRIBUTE_EXTRACT_MAX_FIELDS`
//!   nor satisfy the "at least one attribute-tag field" rule, and an unknown
//!   `C:` directive is `attext.template`;
//! * the effective quote and delimiter characters must differ: `C:DELIM '`
//!   with the default quote (or `C:QUOTE ;` plus `C:DELIM ;`) is refused as
//!   `attext.template` because an empty character field would be ambiguous;
//! * the directives only affect CDF bytes. SDF has fixed-width fields with no
//!   separators or string delimiters and DXF writes group pairs, so both
//!   formats validate the directives and ignore them.

/// The default CDF character-field quote character (the official single
/// quote).
pub(super) const DEFAULT_CDF_QUOTE: char = '\'';
/// The default CDF field delimiter character (the official comma).
pub(super) const DEFAULT_CDF_FIELD_DELIMITER: char = ',';
/// The default CDF field separator as written: comma plus one space (the
/// Round 61 bytes; the official sample output shows `', '`).
pub(super) const DEFAULT_CDF_FIELD_SEPARATOR: &str = ", ";
/// The usage sentence used by the directive refusals.
pub(super) const DIRECTIVE_USAGE: &str = "the template directives are `C:QUOTE <char>` \
     (CDF character-field quote) and `C:DELIM <char>` (CDF field delimiter)";

/// Whether a template token starts with the reserved `C:` directive prefix
/// (ASCII case-insensitive).
pub(super) fn is_cdf_directive_prefix(token: &str) -> bool {
    token
        .get(..2)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("C:"))
}

/// Parse one `C:QUOTE <char>` / `C:DELIM <char>` directive line and store the
/// character in its slot (`quote` or `delim`).
pub(super) fn parse_cdf_directive(
    parts: &mut std::str::SplitWhitespace<'_>,
    tag: &str,
    path: &str,
    line_number: usize,
    quote: &mut Option<char>,
    delim: &mut Option<char>,
) -> Result<(), String> {
    let directive = tag.to_ascii_uppercase();
    let slot = match directive.as_str() {
        "C:QUOTE" => &mut *quote,
        "C:DELIM" => &mut *delim,
        _ => {
            return Err(format!(
                "attext.template: {path}: line {line_number}: unknown directive `{tag}`; \
                 {DIRECTIVE_USAGE}"
            ))
        }
    };
    if slot.is_some() {
        return Err(format!(
            "attext.template: {path}: line {line_number}: `{directive}` appears more than once; \
             each CDF directive may appear at most once"
        ));
    }
    let Some(argument) = parts.next() else {
        return Err(format!(
            "attext.template: {path}: line {line_number}: `{directive}` needs exactly one \
             non-blank character (`{directive} <char>`)"
        ));
    };
    if parts.next().is_some() {
        return Err(format!(
            "attext.template: {path}: line {line_number}: `{directive}` takes exactly one \
             character; found extra text after `{argument}`"
        ));
    }
    let mut chars = argument.chars();
    let Some(character) = chars.next() else {
        // `split_whitespace` never yields an empty token; kept as a refusal
        // rather than a panic in case the tokenizer changes.
        return Err(format!(
            "attext.template: {path}: line {line_number}: `{directive}` needs exactly one \
             non-blank character (`{directive} <char>`)"
        ));
    };
    if chars.next().is_some() {
        return Err(format!(
            "attext.template: {path}: line {line_number}: `{directive}` takes exactly one \
             character, found `{argument}`"
        ));
    }
    if character.is_control() || character.is_whitespace() {
        return Err(format!(
            "attext.template: {path}: line {line_number}: `{directive}` character must be a \
             printable non-blank character, found `{character:?}`"
        ));
    }
    *slot = Some(character);
    Ok(())
}

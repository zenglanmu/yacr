
/// Trim and validate one free-text paper annotation: non-empty, bounded and
/// free of control characters. The caller's `code` is the stable refusal key.
fn annotation_text<'a>(
    text: &'a str,
    max_bytes: usize,
    code: &str,
    op: &str,
    kind: &str,
) -> CadResult<&'a str> {
    let text = text.trim();
    if text.is_empty() {
        return Err(invalid(code, format!("{op} needs non-empty {kind} text")));
    }
    if text.len() > max_bytes {
        return Err(invalid(
            code,
            format!("a {kind} text is limited to {max_bytes} bytes"),
        ));
    }
    if text.chars().any(char::is_control) {
        return Err(invalid(
            code,
            format!("a {kind} text cannot contain control characters or line breaks"),
        ));
    }
    Ok(text)
}

/// One or two ASCII uppercase letters/digits, exactly as `DATUMFEATURE` spells
/// it.
pub(crate) fn is_datum_letter(letter: &str) -> bool {
    (1..=2).contains(&letter.len())
        && letter
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
}

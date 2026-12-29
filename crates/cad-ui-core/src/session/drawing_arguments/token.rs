
/// The leading whitespace-delimited token and the untouched remainder (only its
/// leading whitespace is consumed later by the text tail's `trim`).
fn first_token(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    if text.is_empty() {
        return None;
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    Some((&text[..end], &text[end..]))
}

#![allow(unused_imports, unused_macros)]
use super::*;

/// Split the top-level comma-separated argument list strictly between `open` and
/// `close`, returning trimmed spans. Nested parentheses and single-quoted
/// strings (with `''` escapes) are respected.
pub(crate) fn split_args(text: &str, open: usize, close: usize) -> Option<Vec<(usize, usize)>> {
    if close <= open + 1 {
        return None;
    }
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut start = open + 1;
    let mut index = open + 1;
    while index < close {
        let byte = bytes[index];
        if in_string {
            if byte == b'\'' {
                if index + 1 < close && bytes[index + 1] == b'\'' {
                    index += 2;
                    continue;
                }
                in_string = false;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' => in_string = true,
            b'(' => depth += 1,
            b')' => {
                depth = depth.checked_sub(1)?;
            }
            b',' if depth == 0 => {
                push_trimmed(text, start, index, &mut spans)?;
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    push_trimmed(text, start, close, &mut spans)?;
    Some(spans)
}
pub(crate) fn push_trimmed(
    text: &str,
    start: usize,
    end: usize,
    spans: &mut Vec<(usize, usize)>,
) -> Option<()> {
    let slice = &text[start..end];
    let trimmed = slice.trim_start();
    let trimmed_start = start + (slice.len() - trimmed.len());
    let trimmed = trimmed.trim_end();
    let trimmed_end = trimmed_start + trimmed.len();
    if trimmed_start >= trimmed_end {
        return None;
    }
    spans.push((trimmed_start, trimmed_end));
    Some(())
}
pub(crate) fn parse_ref(text: &str, span: (usize, usize)) -> Option<u64> {
    let value = &text[span.0..span.1];
    let digits = value.strip_prefix('#')?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()
}
pub(crate) fn parse_bool(text: &str, span: (usize, usize)) -> Option<bool> {
    match &text[span.0..span.1] {
        ".T." => Some(true),
        ".F." => Some(false),
        _ => None,
    }
}
pub(crate) fn parse_ref_list(text: &str, span: (usize, usize)) -> Option<Vec<u64>> {
    let value = &text[span.0..span.1];
    if !value.starts_with('(') || !value.ends_with(')') {
        return None;
    }
    let args = split_args(text, span.0, span.1 - 1)?;
    let mut refs = Vec::with_capacity(args.len());
    for arg in args {
        refs.push(parse_ref(text, arg)?);
    }
    Some(refs)
}
/// Parse a three-component real tuple such as `(0.,0.,1.)`.
pub(crate) fn parse_vec3(text: &str, span: (usize, usize)) -> Option<[f64; 3]> {
    let value = &text[span.0..span.1];
    if !value.starts_with('(') || !value.ends_with(')') {
        return None;
    }
    let args = split_args(text, span.0, span.1 - 1)?;
    if args.len() != 3 {
        return None;
    }
    let mut coords = [0.0f64; 3];
    for (axis, arg) in args.into_iter().enumerate() {
        let component = text[arg.0..arg.1].parse::<f64>().ok()?;
        if !component.is_finite() {
            return None;
        }
        coords[axis] = component;
    }
    Some(coords)
}

#![allow(unused_imports, unused_macros)]
use super::*;

/// The distinct entity ids of one group, truncated to ten with a count.
pub(crate) fn id_list(hits: &[FindHit]) -> String {
    let mut ids: Vec<String> = Vec::new();
    for hit in hits {
        let id = hit.entity.id.0.to_string();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let more = ids.len().saturating_sub(10);
    ids.truncate(10);
    if more > 0 {
        format!("{}, +{more} more", ids.join(", "))
    } else {
        ids.join(", ")
    }
}
pub(crate) fn report_outcome(
    hits: &[FindHit],
    blocks: &[FindHit],
    xref_sources: &[XrefSourceNote],
    needle: &str,
    case_sensitive: bool,
    include_blocks: bool,
) -> CommandOutcome {
    // One section per space, so a hit's layout is visible while the total and
    // the per-entity ids stay where they were.
    let spaces = space_groups(hits)
        .iter()
        .map(|(space, group)| {
            format!(
                "{}: {} match(es) (ids: {})",
                space.label(),
                group.len(),
                id_list(group)
            )
        })
        .collect::<Vec<_>>()
        .join(" ; ");
    let preview = hits
        .first()
        .map(|hit| preview(&hit.text, needle, case_sensitive))
        .unwrap_or_default();
    // Name the matching cells, so a table's per-cell matches are visible rather
    // than summarised as one joined string.
    let cells: Vec<String> = hits
        .iter()
        .filter_map(|hit| hit.cell)
        .take(10)
        .map(|(row, column)| format!("row {row}, column {column}"))
        .collect();
    let cells = if cells.is_empty() {
        String::new()
    } else {
        format!("; cells: {}", cells.join(", "))
    };
    // Block definitions and loaded external references are declared, not
    // hidden: they are named with their count because FIND does not edit them.
    let blocks = space_groups(blocks)
        .iter()
        .map(|(space, group)| {
            format!(
                "{}: {} match(es) (ids: {})",
                space.label(),
                group.len(),
                id_list(group)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let blocks = if blocks.is_empty() {
        String::new()
    } else {
        format!(
            "; block definitions / external references, read-only (edit with BEDIT or XREF): \
             {blocks}"
        )
    };
    // `FINDINCLUDE` OFF is a real scope decision, not an empty result: name the
    // excluded channel so `0 match(es)` is never read as "the drawing has no
    // such text".
    let excluded = if include_blocks {
        String::new()
    } else {
        "; block-definition and external-reference text excluded by FINDINCLUDE OFF".to_string()
    };
    // External references whose content was never attached cannot be searched:
    // name each one with its recorded status instead of a silent miss.
    let xrefs = if xref_sources.is_empty() {
        String::new()
    } else {
        let names = xref_sources
            .iter()
            .map(|note| format!("'{}' ({})", note.name, note.status))
            .collect::<Vec<_>>()
            .join(", ");
        format!("; external references not searched (content not attached): {names}")
    };
    // The comparison mode is part of the result: a user reading `0 match(es)`
    // must be able to tell whether case mattered.
    let mode = if case_sensitive {
        " (FINDMATCH on: case-sensitive)"
    } else {
        " (FINDMATCH off: ASCII case-insensitive)"
    };
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "find.result".into(),
            message: format!(
                "FIND: {} match(es) for '{needle}'{mode} [{spaces}] first: {preview}{cells}{blocks}\
                 {excluded}{xrefs}",
                hits.len(),
            ),
        }],
        measurement: None,
        point_report: None,
    }
}
pub(crate) fn contains(haystack: &str, needle: &str, case_sensitive: bool) -> bool {
    !occurrences(haystack, needle, case_sensitive).is_empty()
}
/// Every non-overlapping ASCII case-insensitive occurrence, as byte ranges.
pub(crate) fn occurrences(
    haystack: &str,
    needle: &str,
    case_sensitive: bool,
) -> Vec<(usize, usize)> {
    if needle.is_empty() {
        return Vec::new();
    }
    let hay = haystack.as_bytes();
    let needle = needle.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index + needle.len() <= hay.len() {
        let equal = if case_sensitive {
            &hay[index..index + needle.len()] == needle
        } else {
            hay[index..index + needle.len()].eq_ignore_ascii_case(needle)
        };
        if equal {
            found.push((index, index + needle.len()));
            index += needle.len();
        } else {
            index += 1;
        }
    }
    found
}
/// Whether the entity is a **multiline** text (`AcDbMText`) rather than a
/// single-line `AcDbText`.
///
/// Both are parsed by the same engine in the viewport, so both are searched on
/// their **drawn** text (see [`mtext_preview_text`]); the type key only decides
/// whether a replacement may store a line break (`text_policy`).
pub(crate) fn stores_mtext_markup(entity: &DbEntity) -> bool {
    entity.object.type_key.eq_ignore_ascii_case("AcDbMText")
}
/// The text a stored `Text` value draws, for the report and for matching.
///
/// The viewport parses control content for **every** `Text` geometry, not just
/// MTEXT: `crates/cad-representation/src/provider/default.rs` shapes each one
/// through `FontEngine::shape`/`shape_unstyled`, and `engine.rs` parses the same
/// `parse_mtext` for both. An `AcDbText` can therefore store `%%d`, `\~`, `\{`
/// or even `\P` and draw something other than its raw string, so it is matched
/// on the projection too.
pub(crate) fn mtext_preview_text(raw: &str) -> String {
    mtext_projection(raw).text()
}
/// The replacement as it must be **drawn**: every line-break form is one
/// paragraph break (the same CRLF-as-one-break rule as
/// [`super::super::text_policy::newlines_to_paragraph_breaks`]), everything else is
/// literal.
pub(crate) fn drawn_replacement(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            '\n' => out.push('\n'),
            other => out.push(other),
        }
    }
    out
}
/// A short, single-line clip of `text` for a diagnostic message.
pub(crate) fn clip(text: &str) -> String {
    let mut clipped: String = text.chars().take(PREVIEW_CHARS).collect();
    if clipped.chars().count() < text.chars().count() {
        clipped.push('…');
    }
    clipped.replace(['\r', '\n'], " ")
}
/// Stable name of the refusal for an edit that would cover only part of a
/// structured MTEXT code (a `\S…;` stacked fraction or a `^I` tab).
pub(crate) const PARTIAL_CODE: &str = "find.mtext_partial_code";
/// Replace every occurrence of `needle` in the text a stored value draws, and
/// splice the replacement back into the markup.
///
/// The rule: the replacement goes at the **first** matched character's byte
/// range; the other matched characters lose only their own bytes; every byte
/// between them (formatting codes, quoting braces) is copied verbatim. A hit
/// that starts inside `{\fArial|b1;Bold}` therefore keeps that `\f…;` in front
/// of the inserted text, and a hit that continues into the next run deletes the
/// matched characters there while leaving that run's own codes in place. One
/// inserted string cannot honestly carry two formats, so the match start wins;
/// no run's codes are rewritten, reordered or dropped.
///
/// Replacing **all** the characters one structured code draws (`\S1/2;`'s
/// `1/2`, `^I`'s four spaces) writes the replacement as literal text: the user
/// replaced everything that code stood for. Replacing only **part** of them is
/// refused by name.
///
/// # Errors
///
/// * `find.mtext_partial_code` ([`PARTIAL_CODE`]) — a match covers only part of
///   a `\S…;` stacked fraction or a `^I` tab. Neither grammar has a partial form
///   (`\S` needs one separator between non-empty parts and cannot carry `/`,
///   `#`, `^` or `;` inside a part; `^I` is exactly four spaces), so rebuilding
///   one would drop the structure the user did not ask about. Nothing is
///   written.
/// * `find.mtext_replacement_not_literal` — the rebuilt value would not draw the
///   replacement as typed (control content has no literal form for text such as
///   `%%d`, `^I` or a stray trailing `\`), so the drawn result would differ from
///   the request. Nothing is written.
pub(crate) fn replace_mtext_markup(
    raw: &str,
    needle: &str,
    replacement: &str,
    case_sensitive: bool,
) -> CadResult<String> {
    let projection = mtext_projection(raw);
    let text = projection.text();
    let matches = occurrences(&text, needle, case_sensitive);
    if matches.is_empty() {
        return Ok(raw.to_string());
    }
    // Byte offset of every projected character, plus the total length.
    let mut offsets = Vec::with_capacity(projection.chars.len() + 1);
    let mut at = 0;
    for projected in &projection.chars {
        offsets.push(at);
        at += projected.ch.len_utf8();
    }
    offsets.push(at);
    let char_index = |byte: usize| offsets.partition_point(|offset| *offset < byte);
    let mut matched = vec![false; projection.chars.len()];
    let mut insertion = vec![false; projection.chars.len()];
    for (start, end) in &matches {
        let first = char_index(*start);
        let last = char_index(*end);
        insertion[first] = true;
        for flag in &mut matched[first..last] {
            *flag = true;
        }
    }

    let inserted = escape_mtext_insertion(replacement);
    let mut out = String::with_capacity(raw.len());
    let mut copied = 0;
    let mut index = 0;
    while index < projection.chars.len() {
        let (start, end) = (projection.chars[index].start, projection.chars[index].end);
        // Characters a single code produced share one byte range and can only
        // be edited as a unit (`^I` draws four spaces from two bytes).
        let mut group_end = index + 1;
        while group_end < projection.chars.len()
            && projection.chars[group_end].start == start
            && projection.chars[group_end].end == end
        {
            group_end += 1;
        }
        let covered = matched[index..group_end]
            .iter()
            .filter(|flag| **flag)
            .count();
        if let Some(structure) = structure_of(projection.chars[index].origin) {
            if covered != 0 && covered != group_end - index {
                // Part of a token whose grammar has no partial form: refuse by
                // name rather than silently dropping the structure it encodes.
                return Err(CadError::Unsupported(format!(
                    "{PARTIAL_CODE}: the match covers only part of the control-content code '{}' \
                     ({structure}) at bytes {start}..{end}; rewriting it would drop that \
                     structure, so nothing was written — match all of its drawn text, or edit \
                     the value with TEXTEDIT",
                    &raw[start..end]
                )));
            }
        }
        let touched = covered > 0 || insertion[index..group_end].iter().any(|flag| *flag);
        if touched {
            out.push_str(&raw[copied..start]);
            for position in index..group_end {
                if insertion[position] {
                    out.push_str(&inserted);
                }
                if !matched[position] {
                    push_mtext_escaped(&mut out, projection.chars[position].ch);
                }
            }
            copied = end;
        }
        index = group_end;
    }
    out.push_str(&raw[copied..]);

    // The rebuilt markup must draw exactly the text that was asked for: the
    // value's grammar has no literal form for everything a replacement can
    // contain (`%%d`, `^I`, a stray `\`), and drawing something else silently
    // would be a lie about what was written.
    let mut expected = String::with_capacity(text.len());
    let mut cursor = 0;
    for (start, end) in &matches {
        expected.push_str(&text[cursor..*start]);
        expected.push_str(&drawn_replacement(replacement));
        cursor = *end;
    }
    expected.push_str(&text[cursor..]);
    let drawn = mtext_projection(&out).text();
    if drawn != expected {
        return Err(CadError::InvalidInput(format!(
            "find.mtext_replacement_not_literal: the rebuilt MTEXT markup would draw '{}' where \
             '{}' was requested; the value's grammar has no literal form for that text, so nothing \
             was written",
            clip(&drawn),
            clip(&expected)
        )));
    }
    Ok(out)
}
/// The structure a code encodes, when a partial rewrite of its drawn characters
/// cannot keep it; `None` for text that can be rewritten literally.
pub(crate) fn structure_of(origin: ProjectedOrigin) -> Option<&'static str> {
    match origin {
        ProjectedOrigin::Literal => None,
        ProjectedOrigin::Tab => Some("a stored tab, drawn as spaces"),
        ProjectedOrigin::Fraction => Some("a stacked fraction, drawn inline"),
    }
}
/// Escape typed text so it is drawn literally: backslash, grouping braces and
/// line breaks (as `\P`) cannot reach the parser as control content.
pub(crate) fn escape_mtext_insertion(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '{' => escaped.push_str("\\{"),
            '}' => escaped.push_str("\\}"),
            other => escaped.push(other),
        }
    }
    newlines_to_paragraph_breaks(&escaped)
}
/// Write a projected character back as literal markup. A paragraph break is
/// already a single `'\n'` here, so it becomes one `\P`.
pub(crate) fn push_mtext_escaped(out: &mut String, ch: char) {
    match ch {
        '\\' => out.push_str("\\\\"),
        '{' => out.push_str("\\{"),
        '}' => out.push_str("\\}"),
        '\r' | '\n' => out.push_str("\\P"),
        other => out.push(other),
    }
}

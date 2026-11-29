#![allow(unused_imports, unused_macros)]
use super::*;

/// The half-open rotation interval `(-π/2, π/2]` used by Most Readable.
///
/// A text rotated by exactly π/2 (baseline vertical, read bottom-to-top) is
/// upright and stays put; anything beyond it is folded back by π.
pub(crate) const MOST_READABLE_LIMIT: f64 = std::f64::consts::FRAC_PI_2;
/// A `torient.<code>` / `tcase.<code>` / `txt2mtxt.<code>` refusal.
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// The ASCII name a selected entity's geometry is reported under.
pub(crate) fn kind_name(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "LINE",
        SemanticGeometry::Arc { .. } => "ARC",
        SemanticGeometry::Circle { .. } => "CIRCLE",
        SemanticGeometry::Polyline { .. } => "LWPOLYLINE",
        SemanticGeometry::Ellipse { .. } => "ELLIPSE",
        SemanticGeometry::Spline { .. } => "SPLINE",
        SemanticGeometry::Point(_) => "POINT",
        SemanticGeometry::Shape { .. } => "SHAPE",
        SemanticGeometry::Insert { .. } => "INSERT",
        SemanticGeometry::Hatch(_) => "HATCH",
        SemanticGeometry::MultiLeader(_) => "MULTILEADER",
        SemanticGeometry::Text { .. } => "TEXT",
        _ => "that entity",
    }
}
/// Fold one text rotation into `(-π/2, π/2]` by 180° steps.
///
/// This is the pure Most Readable rule: it keeps the baseline within a
/// readable quadrant and never changes the insertion point. A non-finite value
/// is returned unchanged (the caller reports it as `torient.not_reset` rather
/// than inventing a rotation).
pub(crate) fn most_readable_rotation(rotation: f64) -> f64 {
    if !rotation.is_finite() {
        return rotation;
    }
    let reduced = rotation.rem_euclid(std::f64::consts::PI);
    if reduced > MOST_READABLE_LIMIT {
        reduced - std::f64::consts::PI
    } else {
        reduced
    }
}
/// Whether one MTEXT escape code takes a `;`-terminated parameter payload.
///
/// MTEXT's parameterised codes are `\f`, `\F`, `\H`, `\W`, `\Q`, `\T`, `\A`,
/// `\C`, `\c`, `\p` and `\S`; the remaining letter codes are toggles
/// (`\L`/`\l`, `\O`/`\o`, `\K`/`\k`) or fixed pairs (`\P`, `\~`), so a generic
/// "consume to the next `;`" rule would swallow visible text after a toggle.
pub(crate) fn is_parameterized_escape(code: char) -> bool {
    matches!(
        code,
        'f' | 'F' | 'H' | 'W' | 'Q' | 'T' | 'A' | 'C' | 'c' | 'p' | 'S'
    )
}
/// The one pure case transformer shared by every `TCASE` target.
///
/// Only **visible** characters change. MTEXT formatting is copied verbatim:
///
/// * `\P` (paragraph break), `\~` (non-breaking space), `\\` (literal
///   backslash), `\{`/`\}` and every other two-character escape are copied
///   as-is;
/// * parameterised codes (`\f…;`, `\H…;`, `\C…;`, …) are copied through their
///   terminating `;`;
/// * `{`/`}` grouping braces are copied and never treated as visible text.
///
/// Word rules (documented, used by Title):
///
/// * a **word** is a whitespace-separated run; punctuation is part of the run,
///   so only its first alphabetic character is upper-cased (`(hello)` →
///   `(Hello)`, `o'neill` → `O'neill`);
/// * `\P` and `\~` also start a new word (they are a line break and a space),
///   while a font/height/colour code does not.
///
/// Sentence case upper-cases the first alphabetic character of the whole
/// string and lower-cases the rest; Toggle swaps each alphabetic character's
/// case. Unicode case mappings are used, so an expansion such as `ß` → `SS`
/// in Upper mode is preserved rather than truncated to ASCII.
pub(crate) fn apply_text_case(text: &str, mode: TextCaseMode) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0;
    let mut word_start = true;
    let mut seen_alpha = false;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\\' {
            out.push('\\');
            index += 1;
            let Some(code) = chars.get(index).copied() else {
                break;
            };
            out.push(code);
            index += 1;
            if matches!(code, 'P' | '~') {
                // A paragraph break / non-breaking space separates words.
                word_start = true;
            } else if is_parameterized_escape(code) {
                if let Some(offset) = chars[index..]
                    .iter()
                    .position(|candidate| *candidate == ';')
                {
                    for candidate in &chars[index..=index + offset] {
                        out.push(*candidate);
                    }
                    index += offset + 1;
                }
            }
            continue;
        }
        if ch == '{' || ch == '}' {
            // Grouping braces are not visible text and do not change words.
            out.push(ch);
            index += 1;
            continue;
        }
        if ch.is_whitespace() {
            out.push(ch);
            word_start = true;
            index += 1;
            continue;
        }
        if ch.is_alphabetic() {
            let converted = match mode {
                TextCaseMode::Upper => ch.to_uppercase().collect::<String>(),
                TextCaseMode::Lower => ch.to_lowercase().collect::<String>(),
                TextCaseMode::Toggle => {
                    if ch.is_uppercase() {
                        ch.to_lowercase().collect()
                    } else {
                        ch.to_uppercase().collect()
                    }
                }
                TextCaseMode::Sentence => {
                    if seen_alpha {
                        ch.to_lowercase().collect()
                    } else {
                        ch.to_uppercase().collect()
                    }
                }
                TextCaseMode::Title => {
                    if word_start {
                        ch.to_uppercase().collect()
                    } else {
                        ch.to_lowercase().collect()
                    }
                }
            };
            out.push_str(&converted);
            seen_alpha = true;
            word_start = false;
            index += 1;
            continue;
        }
        out.push(ch);
        index += 1;
    }
    out
}
/// The stable name of a `TCASE` mode (used in the success diagnostic only).
pub(crate) fn case_mode_name(mode: TextCaseMode) -> &'static str {
    match mode {
        TextCaseMode::Upper => "UPPER",
        TextCaseMode::Lower => "LOWER",
        TextCaseMode::Title => "TITLE",
        TextCaseMode::Sentence => "SENTENCE",
        TextCaseMode::Toggle => "TOGGLE",
    }
}
/// The rotation rule a `TORIENT` run applies to every resolved `Text` geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TorientMode {
    /// Bare command: fold into `(-π/2, π/2]` by 180° steps.
    MostReadable,
    /// `TORIENT <angle>`: the absolute rotation, already in radians.
    Absolute(f64),
    /// `TORIENT Reverse`: add 180° (`π`) to the stored rotation, no
    /// normalisation. This is the rotation-only reverse/reading-direction flip
    /// the model can represent; a true mirror (negative scale) is not modelled.
    Reverse,
}
impl TorientMode {
    /// The locale-neutral mode name used in the success/no-op diagnostics.
    pub(crate) fn label(self) -> String {
        match self {
            Self::MostReadable => "most readable".to_string(),
            Self::Absolute(radians) => {
                format!("absolute {} degrees", radians.to_degrees())
            }
            Self::Reverse => "reverse (180 degrees)".to_string(),
        }
    }
}
/// A `torient.not_reset` / `tcase.not_reset` informational diagnostic.
pub(crate) fn not_reset(code: &str, entity: EntityId, kind: &str, reason: &str) -> Diagnostic {
    Diagnostic {
        object: None,
        code: code.into(),
        message: format!(
            "{code}: entity {} ({kind}) was left unchanged: {reason}",
            entity.0
        ),
    }
}
/// The named no-op outcome shared by TORIENT and TCASE.
pub(crate) fn unchanged(
    code: &str,
    message: String,
    diagnostics: Vec<Diagnostic>,
) -> CommandOutcome {
    let mut diagnostics = diagnostics;
    diagnostics.push(Diagnostic {
        object: None,
        code: code.into(),
        message,
    });
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}

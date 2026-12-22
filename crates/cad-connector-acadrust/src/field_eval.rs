//! On-demand field evaluation for `UPDATEFIELD`.
//!
//! Only the supported acadrust subset is evaluated:
//!
//! * `AcVar Date` (the current time from the host clock);
//! * `AcVar` document-summary properties: `Title`, `Author`, `Subject`,
//!   `Keywords`, `Comments` (and `CustomDP.<name>` from the document's custom
//!   properties).
//!
//! Everything else — `AcDiesel`, `AcExpr`, `AcObjProp`, `AcSm`, `AcCount`, the
//! file-time/plot fields, layout plot settings and any unknown evaluator — is
//! reported as [`FieldEvalOutcome::Unsupported`] so the caller keeps the cached
//! display text and emits a stable diagnostic instead of writing `####` or a
//! fabricated value. The caller supplies the clock as a Julian date; this
//! module never reads the system clock itself, so tests are deterministic.

use cad_db::DocumentMetadata;

/// The result of evaluating one field code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldEvalOutcome {
    /// The evaluated display text (unescaped; the host template escapes it for
    /// MTEXT).
    Evaluated(String),
    /// The code is outside the supported subset, with a stable reason.
    Unsupported(String),
}

/// Convert Unix seconds to the astronomical Julian date acadrust's field
/// engine uses (`2001-12-13T08:16:48Z` is JD `2452257.345`).
pub fn julian_from_unix_seconds(seconds: f64) -> f64 {
    seconds / 86_400.0 + 2_440_587.5
}

struct HostContext {
    now_julian: f64,
}

impl acadrust::fields::FieldContext for HostContext {
    fn now_julian(&self) -> f64 {
        self.now_julian
    }
}

fn normalized_code(code: &str) -> &str {
    let trimmed = code.trim();
    match trimmed
        .strip_prefix("%<")
        .and_then(|inner| inner.strip_suffix(">%"))
    {
        Some(inner) => inner.trim(),
        None => trimmed,
    }
}

/// The `AcVar` property name, parsed the same way acadrust's `eval_acvar` does
/// (the code body before `\f "..."`, trimmed).
fn acvar_name(code: &str) -> &str {
    let body = code.trim_start_matches('\\');
    let body = body
        .split_once(char::is_whitespace)
        .map_or("", |(_, rest)| rest)
        .trim();
    match body.find("\\f ") {
        Some(at) => body[..at].trim(),
        None => body,
    }
}

fn is_supported_acvar(name: &str, metadata: &DocumentMetadata) -> bool {
    match name {
        "Date" | "Title" | "Author" | "Subject" | "Keywords" | "Comments" => true,
        _ => {
            let lowered = name.to_ascii_lowercase();
            let Some(property) = lowered.strip_prefix("customdp.") else {
                return false;
            };
            metadata
                .custom
                .keys()
                .any(|key| key.eq_ignore_ascii_case(property))
        }
    }
}

/// Evaluate one field code against the document metadata and the supplied
/// Julian date.
pub fn evaluate_field_code(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
) -> FieldEvalOutcome {
    let trimmed = normalized_code(code);
    if trimmed.is_empty() {
        return FieldEvalOutcome::Unsupported("the field code is empty".into());
    }
    let evaluator = trimmed
        .trim_start_matches('\\')
        .split_whitespace()
        .next()
        .unwrap_or("");
    if !evaluator.starts_with("AcVar") {
        return FieldEvalOutcome::Unsupported(format!(
            "evaluator '{evaluator}' is not in the supported UPDATEFIELD subset (AcVar Date and \
             Document summary only)"
        ));
    }
    let name = acvar_name(trimmed);
    if !is_supported_acvar(name, metadata) {
        return FieldEvalOutcome::Unsupported(format!(
            "AcVar field '{name}' is not in the supported UPDATEFIELD subset (Date and Document \
             summary properties only)"
        ));
    }
    let mut doc = acadrust::CadDocument::new();
    let summary = &mut doc.summary_info;
    summary.title = metadata.title.clone().unwrap_or_default();
    summary.author = metadata.author.clone().unwrap_or_default();
    summary.subject = metadata.subject.clone().unwrap_or_default();
    summary.keywords = metadata.keywords.clone().unwrap_or_default();
    summary.comments = metadata.comments.clone().unwrap_or_default();
    summary.custom_properties = metadata
        .custom
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let context = HostContext { now_julian };
    match acadrust::fields::evaluate_code(&doc, trimmed, &[], None, &context) {
        Some(shown) => FieldEvalOutcome::Evaluated(shown),
        None => FieldEvalOutcome::Unsupported(format!(
            "acadrust could not evaluate the field code {trimmed:?} with the current document \
             metadata and clock"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata() -> DocumentMetadata {
        let mut metadata = DocumentMetadata::default();
        metadata.title = Some("Pump Station".into());
        metadata.author = Some("Lin".into());
        metadata.custom.insert("Project".into(), "P-42".into());
        metadata
    }

    #[test]
    fn date_uses_the_supplied_julian_clock_and_format() {
        let outcome = evaluate_field_code(
            "\\AcVar Date \\f \"yyyy-MM-dd\"",
            &metadata(),
            2_452_257.345,
        );
        assert_eq!(outcome, FieldEvalOutcome::Evaluated("2001-12-13".into()));
    }

    #[test]
    fn document_summary_and_custom_properties_evaluate() {
        assert_eq!(
            evaluate_field_code("\\AcVar Title", &metadata(), 0.0),
            FieldEvalOutcome::Evaluated("Pump Station".into())
        );
        assert_eq!(
            evaluate_field_code("\\AcVar Author", &metadata(), 0.0),
            FieldEvalOutcome::Evaluated("Lin".into())
        );
        assert_eq!(
            evaluate_field_code("\\AcVar CustomDP.Project", &metadata(), 0.0),
            FieldEvalOutcome::Evaluated("P-42".into())
        );
        let empty = DocumentMetadata::default();
        assert_eq!(
            evaluate_field_code("\\AcVar Subject", &empty, 0.0),
            FieldEvalOutcome::Evaluated("----".into())
        );
    }

    #[test]
    fn unsupported_evaluators_are_named_not_fabricated() {
        assert!(matches!(
            evaluate_field_code("\\AcDiesel $(getvar,ctab)", &metadata(), 0.0),
            FieldEvalOutcome::Unsupported(_)
        ));
        assert!(matches!(
            evaluate_field_code("\\AcVar Login", &metadata(), 0.0),
            FieldEvalOutcome::Unsupported(_)
        ));
    }

    #[test]
    fn unix_seconds_convert_to_the_julian_date() {
        // 2001-12-13T08:16:48Z = 2,452,257.345.
        let unix = (2_452_257.345 - 2_440_587.5) * 86_400.0;
        assert!((julian_from_unix_seconds(unix) - 2_452_257.345).abs() < 1e-9);
    }

    #[test]
    fn the_supported_date_pictures_and_text_case_formats_evaluate() {
        let jd = 2_452_257.345; // 2001-12-13T08:16:48Z
        for (format, expected) in [
            ("yyyy-MM-dd", "2001-12-13"),
            ("yyyy/MM/dd", "2001/12/13"),
            ("MM/dd/yyyy", "12/13/2001"),
            ("M/d/yyyy", "12/13/2001"),
            ("dd MMM yyyy", "13 Dec 2001"),
            ("dddd, MMMM d, yyyy", "Thursday, December 13, 2001"),
            ("HH:mm:ss", "08:16:48"),
            ("yyyy-MM-dd HH:mm:ss", "2001-12-13 08:16:48"),
        ] {
            let code = format!("\\AcVar Date \\f \"{format}\"");
            assert_eq!(
                evaluate_field_code(&code, &metadata(), jd),
                FieldEvalOutcome::Evaluated(expected.into()),
                "{format}"
            );
        }
        assert_eq!(
            evaluate_field_code("\\AcVar Author \\f \"%tc1\"", &metadata(), 0.0),
            FieldEvalOutcome::Evaluated("LIN".into())
        );
        assert_eq!(
            evaluate_field_code("\\AcVar Author \\f \"%tc2\"", &metadata(), 0.0),
            FieldEvalOutcome::Evaluated("lin".into())
        );
        let mut lower = metadata();
        lower.title = Some("pump station".into());
        assert_eq!(
            evaluate_field_code("\\AcVar Title \\f \"%tc3\"", &lower, 0.0),
            FieldEvalOutcome::Evaluated("Pump station".into())
        );
        assert_eq!(
            evaluate_field_code("\\AcVar Title \\f \"%tc4\"", &lower, 0.0),
            FieldEvalOutcome::Evaluated("Pump Station".into())
        );
    }
}

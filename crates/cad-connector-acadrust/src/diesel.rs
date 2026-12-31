//! Bounded `AcDiesel` field evaluation, mirroring acadrust 0.7.0's private
//! `fields::diesel_eval` / `fields::diesel_macro` / `getvar` / `edtime` /
//! `rtos` / `angtos` helpers (acadrust 0.7.0 `src/fields.rs`, the `DIESEL`
//! section around lines 2323–2456 plus the formatters). The upstream
//! functions are private, so the macro language is reimplemented here with the
//! same tokenisation, argument rules and output text; the upstream version
//! string is cited so a future bump can diff the semantics.
//!
//! # Expression
//!
//! A field with evaluator id `AcDiesel` carries `\AcDiesel <expr>`. Exactly the
//! upstream rule is used: only the literal `\AcDiesel ` prefix is stripped and
//! the rest is trimmed; a code without that prefix is evaluated as the
//! expression itself. No `\f "..."` picture is stripped or applied for
//! `AcDiesel` (upstream `eval_field` does not do so either — a `\f` tail in the
//! code is part of the expression text).
//!
//! # Macro semantics (identical to upstream 0.7.0)
//!
//! * `$(name,arg,…)`: a macro ends at the matching `)` (parentheses are
//!   nested, quotes are not special for splitting). The name is trimmed and
//!   ASCII-lowercased; every argument is trimmed; the surrounding `"` of each
//!   argument are stripped (`trim_matches('"')`) before that argument is
//!   evaluated as DIESEL text. An unclosed `$(` runs to the end of the text,
//!   exactly like upstream's scanner.
//! * Control flow evaluates lazily: `if` (condition is true for a non-zero
//!   number or any non-numeric non-empty text), `nth` (0-based argument pick;
//!   out of range is the empty string), `index` (0-based comma-separated field
//!   of its one string argument).
//! * Every other macro evaluates all its arguments first:
//!   `getvar`, `getenv`, `eval`, `substr`, `strlen`, `upper`, `strfill`, `eq`,
//!   `=` `!=` `<` `>` `<=` `>=` (numeric, non-numeric text counts as `0.0`),
//!   `and`/`or`/`xor` (bitwise on `i64`, non-numeric text counts as `0`),
//!   `+` `-` `*` `/` (floating point, `/` skips a zero divisor and keeps the
//!   running value), `fix` (truncate to `i64`), `rtos` (3rd argument is the
//!   precision, default 4), `angtos` (radians; 2nd argument mode, 3rd argument
//!   precision default 0), `edtime` (Julian date + picture), `time` (Unix
//!   seconds from the supplied clock).
//! * An unknown function name concatenates its evaluated arguments — DIESEL's
//!   own fallback, and the reason `lower`/`edate` (which upstream 0.7.0 does
//!   not define) evaluate to their argument text rather than being invented.
//! * `getenv` yields the empty string: this host exposes no environment, and
//!   the official rule for an undefined environment variable is the empty
//!   string (upstream `ctx.getenv(..).unwrap_or_default()`).
//! * Numbers are printed like upstream `num_str`: an integral value with
//!   `|x| < 1e15` prints as an integer, anything else with Rust's `f64`
//!   `Display`.
//!
//! # Resolvable `getvar` names (the product mapping)
//!
//! Upstream answers `date`, `cdate`, `loginname`, `tdcreate`, `tducreate`,
//! `tdupdate`, `tduupdate` itself and delegates every other name to
//! `FieldContext::getvar`. This connector supplies that host query from the
//! document metadata and the explicit [`FieldEvalSource`]:
//!
//! | name (case-insensitive, leading `*` ignored) | source |
//! | --- | --- |
//! | `date` | supplied Julian clock, `format!("{:.6}", now + 0.5)` (upstream) |
//! | `cdate` | supplied Julian clock, `YYYYMMDD.HHMMSS` (upstream) |
//! | `tdcreate`, `tducreate`, `tdupdate`, `tduupdate` | parsed document header dates (document entry only; the metadata entry has no header and is `NotEvaluated`) |
//! | `title`, `author`, `subject`, `keywords`, `comments` | the same-named `DocumentMetadata` summary property; a missing or blank property is `NotEvaluated` (never `----` or a blank guess) |
//! | `customdp.<name>` | `DocumentMetadata::custom` entry matched case-insensitively; missing/blank is `NotEvaluated` |
//! | `cannoscale` | `FieldEvalSource::document_annotation_scale` (document entry: `header.current_annotation_scale`); absent/blank is `NotEvaluated` |
//!
//! `loginname` has no login source here and is `NotEvaluated`. Every other
//! variable (`ctab`, `dwgname`, `clayer`, `thickness`, …) has no source in a
//! `FieldRow`/metadata context and is `NotEvaluated` by name — the value is
//! never guessed.
//!
//! # Failure mapping and product bounds
//!
//! Upstream returns `Option<String>`: `None` keeps the cached field text and
//! there is no distinction between "bad expression" and "missing source".
//! This module distinguishes them:
//!
//! * [`DieselFailure::Invalid`] (the field entry reports
//!   [`FieldEvalOutcome::Unsupported`]): malformed expressions and the product
//!   bounds below;
//! * [`DieselFailure::Unresolved`] (the field entry reports
//!   [`FieldEvalOutcome::NotEvaluated`]): a value source this context does not
//!   provide (an unmapped `getvar` name, a blank/missing metadata property, a
//!   missing header or annotation scale).
//!
//! Neither writes a fabricated value or `####`; the caller keeps the cached
//! text.
//!
//! Upstream 0.7.0 imposes no length, argument-count or nesting bound (it would
//! recurse without limit), and the official DIESEL documentation states only
//! that a function has at most 10 parameters including its name and that the
//! undocumented `$(++)` error means "output string too long — evaluation
//! truncated". This build therefore makes every bound explicit and named:
//!
//! | bound | value | behaviour beyond it |
//! | --- | --- | --- |
//! | expression length (Unicode scalar values after `\AcDiesel `) | [`MAX_DIESEL_EXPR_CHARS`] = 255 | `Invalid` |
//! | evaluated output length (Unicode scalar values) | [`MAX_DIESEL_OUTPUT_CHARS`] = 1024 | `Invalid` |
//! | `$(…)` nesting depth (arguments and `eval` included) | [`MAX_DIESEL_DEPTH`] = 16 | `Invalid` |
//! | arguments per macro (10 parameters with the name) | [`MAX_DIESEL_ARGS`] = 9 | `Invalid` |
//! | `rtos`/`angtos` precision | [`MAX_DIESEL_PRECISION`] = 16 | `Invalid` |
//! | macro invocations per expression | [`MAX_DIESEL_MACROS`] = 4096 | `Invalid` |
//! | `strfill` repetition | output ≤ [`MAX_DIESEL_OUTPUT_CHARS`] | `Invalid` |
//! | non-finite arithmetic/format input | — | `Invalid` (upstream prints `NaN`/`inf`) |
//!
//! One deliberate deviation: upstream `$(nth, w, …)` swallows a failing
//! argument (`ev(1 + w).or(Some(String::new()))`). Here an out-of-range index
//! still yields the empty string, but an argument that fails to evaluate
//! propagates its named failure instead of becoming `""`.

use cad_db::DocumentMetadata;

use super::{FieldEvalOutcome, FieldEvalSource};

/// Longest DIESEL expression this build evaluates, in Unicode scalar values
/// after the `\AcDiesel ` prefix.
pub(crate) const MAX_DIESEL_EXPR_CHARS: usize = 255;
/// Longest evaluated DIESEL text, in Unicode scalar values.
pub(crate) const MAX_DIESEL_OUTPUT_CHARS: usize = 1024;
/// Deepest `$(…)` nesting (arguments of a macro and `$(eval,…)` re-evaluation
/// each open one more level).
pub(crate) const MAX_DIESEL_DEPTH: u8 = 16;
/// Most arguments one macro may take: official DIESEL allows 10 parameters
/// including the function name.
pub(crate) const MAX_DIESEL_ARGS: usize = 9;
/// Largest `rtos`/`angtos` precision this build formats.
pub(crate) const MAX_DIESEL_PRECISION: usize = 16;
/// Total macro invocations one expression may perform.
pub(crate) const MAX_DIESEL_MACROS: usize = 4096;

/// Why an `AcDiesel` expression did not produce text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DieselFailure {
    /// Malformed expression or a value beyond the product bounds.
    Invalid(String),
    /// The expression needs a value source this context does not provide.
    Unresolved(String),
}

/// Header dates the document entry can answer for `tdcreate`/`tdupdate`/….
pub(crate) struct DieselHeaderDates {
    pub(crate) create: f64,
    pub(crate) update: f64,
    pub(crate) universal_create: f64,
    pub(crate) universal_update: f64,
}

/// Everything one `AcDiesel` evaluation may read besides the supplied clock.
pub(crate) struct DieselEnv<'a> {
    pub(crate) now_julian: f64,
    /// `None` when the caller has only metadata (no parsed header).
    pub(crate) header_dates: Option<DieselHeaderDates>,
    pub(crate) metadata: Option<&'a DocumentMetadata>,
    pub(crate) document_annotation_scale: Option<&'a str>,
}

/// Evaluate an `AcDiesel` field code against document metadata and the
/// explicit annotation-scale source (no header dates are available).
pub(crate) fn evaluate_field_diesel(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
) -> FieldEvalOutcome {
    let env = DieselEnv {
        now_julian,
        header_dates: None,
        metadata: Some(metadata),
        document_annotation_scale: source.document_annotation_scale,
    };
    finish(evaluate_ac_diesel(code, &env), code)
}

/// Evaluate an `AcDiesel` field code against a parsed acadrust document: the
/// summary properties come from `summary_info`, the header dates from
/// `header` and `cannoscale` from `header.current_annotation_scale`.
pub(crate) fn evaluate_field_diesel_in_document(
    doc: &acadrust::CadDocument,
    code: &str,
    now_julian: f64,
) -> FieldEvalOutcome {
    let metadata = super::metadata_from_document(doc);
    let env = DieselEnv {
        now_julian,
        header_dates: Some(DieselHeaderDates {
            create: doc.header.create_date_julian,
            update: doc.header.update_date_julian,
            universal_create: doc.header.universal_create_or_local(),
            universal_update: doc.header.universal_update_or_local(),
        }),
        metadata: Some(&metadata),
        document_annotation_scale: super::nonblank(Some(
            doc.header.current_annotation_scale.as_str(),
        )),
    };
    finish(evaluate_ac_diesel(code, &env), code)
}

/// Map one `AcDiesel` result onto the product outcomes: a malformed expression
/// or an explicit bound is `Unsupported`, an unavailable value source is
/// `NotEvaluated`. The caller keeps the cached display in both cases.
fn finish(result: Result<String, DieselFailure>, code: &str) -> FieldEvalOutcome {
    match result {
        Ok(shown) => FieldEvalOutcome::Evaluated(shown),
        Err(DieselFailure::Invalid(reason)) => FieldEvalOutcome::Unsupported(format!(
            "AcDiesel field code {code:?} is outside the supported DIESEL subset or invalid: \
             {reason}"
        )),
        Err(DieselFailure::Unresolved(reason)) => FieldEvalOutcome::NotEvaluated(format!(
            "AcDiesel field code {code:?} needs a value source this context does not provide: \
             {reason}"
        )),
    }
}

/// Evaluate one `AcDiesel` field code. The expression is the code after the
/// literal `\AcDiesel ` prefix (or the whole trimmed code without it),
/// trimmed, in Unicode scalar values.
pub(crate) fn evaluate_ac_diesel(code: &str, env: &DieselEnv<'_>) -> Result<String, DieselFailure> {
    let trimmed = code.trim();
    let expression = trimmed
        .strip_prefix("\\AcDiesel ")
        .unwrap_or(trimmed)
        .trim();
    let length = expression.chars().count();
    if length > MAX_DIESEL_EXPR_CHARS {
        return Err(DieselFailure::Invalid(format!(
            "the DIESEL expression is {length} characters long, beyond the \
             {MAX_DIESEL_EXPR_CHARS}-character evaluation bound"
        )));
    }
    let mut evaluator = Evaluator { env, macros: 0 };
    evaluator.eval(expression, 0)
}

struct Evaluator<'a, 'b> {
    env: &'a DieselEnv<'b>,
    macros: usize,
}

impl Evaluator<'_, '_> {
    /// The upstream `diesel_eval`: copy the text, replacing every `$(…)` with
    /// the macro's result. `depth` is the nesting level of the macros directly
    /// inside `text` (0 at the top).
    fn eval(&mut self, text: &str, depth: u8) -> Result<String, DieselFailure> {
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut out_chars = 0usize;
        let mut i = 0usize;
        while i < chars.len() {
            if chars[i] == '$' && i + 1 < chars.len() && chars[i + 1] == '(' {
                let mut parens = 0usize;
                let mut j = i + 1;
                while j < chars.len() {
                    match chars[j] {
                        '(' => parens += 1,
                        ')' => {
                            parens -= 1;
                            if parens == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                let inner: String = chars[i + 2..j].iter().collect();
                let piece = self.macro_call(&inner, depth.saturating_add(1))?;
                out_chars += piece.chars().count();
                if out_chars > MAX_DIESEL_OUTPUT_CHARS {
                    return Err(output_too_long());
                }
                out.push_str(&piece);
                i = j + 1;
            } else {
                out.push(chars[i]);
                out_chars += 1;
                if out_chars > MAX_DIESEL_OUTPUT_CHARS {
                    return Err(output_too_long());
                }
                i += 1;
            }
        }
        Ok(out)
    }

    /// Evaluate one argument of the macro at nesting level `depth`: the raw
    /// argument has its surrounding `"` stripped, then is evaluated as DIESEL
    /// text; a missing argument is `None`.
    fn arg(
        &mut self,
        raw: &[&str],
        index: usize,
        depth: u8,
    ) -> Result<Option<String>, DieselFailure> {
        match raw.get(index) {
            Some(text) => self.eval(text.trim_matches('"'), depth).map(Some),
            None => Ok(None),
        }
    }

    /// The upstream `diesel_macro`, at nesting level `depth`.
    fn macro_call(&mut self, inner: &str, depth: u8) -> Result<String, DieselFailure> {
        if depth > MAX_DIESEL_DEPTH {
            return Err(DieselFailure::Invalid(format!(
                "the DIESEL macro nesting reaches level {depth}, beyond the \
                 {MAX_DIESEL_DEPTH}-level bound"
            )));
        }
        self.macros += 1;
        if self.macros > MAX_DIESEL_MACROS {
            return Err(DieselFailure::Invalid(format!(
                "the DIESEL expression performs more than {MAX_DIESEL_MACROS} macro evaluations"
            )));
        }
        let parts = split_top_commas(inner);
        let func = parts[0].trim().to_ascii_lowercase();
        let raw: Vec<&str> = parts[1..].iter().map(|part| part.trim()).collect();
        if raw.len() > MAX_DIESEL_ARGS {
            return Err(DieselFailure::Invalid(format!(
                "DIESEL function '{func}' takes {} arguments; at most {MAX_DIESEL_ARGS} \
                 (10 parameters including the function name) are allowed",
                raw.len()
            )));
        }
        let shown = self.dispatch(&func, &raw, depth)?;
        if shown.chars().count() > MAX_DIESEL_OUTPUT_CHARS {
            return Err(output_too_long());
        }
        Ok(shown)
    }

    fn dispatch(&mut self, func: &str, raw: &[&str], depth: u8) -> Result<String, DieselFailure> {
        // Control-flow functions evaluate their branches lazily.
        match func {
            "if" => {
                let condition = self.required(func, raw, 0, depth)?;
                let take = condition
                    .trim()
                    .parse::<f64>()
                    .map(|n| n != 0.0)
                    .unwrap_or(!condition.trim().is_empty());
                if take {
                    return self.required(func, raw, 1, depth);
                }
                if raw.len() <= 2 {
                    return Ok(String::new());
                }
                return self.required(func, raw, 2, depth);
            }
            "nth" => {
                let which = self.required(func, raw, 0, depth)?;
                let index: usize = which.trim().parse().map_err(|_| {
                    DieselFailure::Invalid(format!(
                        "DIESEL function 'nth' has a non-numeric index {:?}",
                        which.trim()
                    ))
                })?;
                let Some(position) = index.checked_add(1) else {
                    return Ok(String::new());
                };
                return Ok(self.arg(raw, position, depth)?.unwrap_or_default());
            }
            "index" => {
                let which = self.required(func, raw, 0, depth)?;
                let index: usize = which.trim().parse().map_err(|_| {
                    DieselFailure::Invalid(format!(
                        "DIESEL function 'index' has a non-numeric index {:?}",
                        which.trim()
                    ))
                })?;
                let text = self.required(func, raw, 1, depth)?;
                return Ok(text.split(',').nth(index).unwrap_or("").to_string());
            }
            _ => {}
        }

        // Everything else evaluates all arguments first.
        let mut args = Vec::with_capacity(raw.len());
        for index in 0..raw.len() {
            args.push(self.arg(raw, index, depth)?.unwrap_or_default());
        }
        let a = |index: usize| args.get(index).cloned().unwrap_or_default();
        let n = |index: usize| a(index).trim().parse::<f64>().unwrap_or(0.0);
        let ni = |index: usize| a(index).trim().parse::<i64>().unwrap_or(0);

        match func {
            "getvar" => return self.getvar(&a(0)),
            // No environment is exposed; official DIESEL returns the empty
            // string for an undefined environment variable.
            "getenv" => return Ok(String::new()),
            "eval" => return self.eval(&a(0), depth),
            "substr" => {
                let chars: Vec<char> = a(0).chars().collect();
                let start = args
                    .get(1)
                    .and_then(|text| text.parse::<usize>().ok())
                    .unwrap_or(1)
                    .saturating_sub(1);
                let end = match args.get(2).and_then(|text| text.parse::<usize>().ok()) {
                    Some(length) => start.saturating_add(length).min(chars.len()),
                    None => chars.len(),
                };
                return Ok(chars
                    .get(start..end)
                    .map(|slice| slice.iter().collect::<String>())
                    .unwrap_or_default());
            }
            "strlen" => return Ok(a(0).chars().count().to_string()),
            "upper" => return Ok(a(0).to_uppercase()),
            "strfill" => {
                let count = ni(1).max(0) as usize;
                let total = a(0).chars().count().saturating_mul(count);
                if total > MAX_DIESEL_OUTPUT_CHARS {
                    return Err(DieselFailure::Invalid(format!(
                        "DIESEL function 'strfill' would produce {total} characters, beyond the \
                         {MAX_DIESEL_OUTPUT_CHARS}-character output bound"
                    )));
                }
                return Ok(a(0).repeat(count));
            }
            "eq" => return Ok(bool_str(a(0) == a(1))),
            "=" => return Ok(bool_str(n(0) == n(1))),
            "!=" => return Ok(bool_str(n(0) != n(1))),
            "<" => return Ok(bool_str(n(0) < n(1))),
            ">" => return Ok(bool_str(n(0) > n(1))),
            "<=" => return Ok(bool_str(n(0) <= n(1))),
            ">=" => return Ok(bool_str(n(0) >= n(1))),
            "and" => {
                return Ok((0..args.len())
                    .map(&ni)
                    .fold(!0i64, |acc, x| acc & x)
                    .to_string())
            }
            "or" => {
                return Ok((0..args.len())
                    .map(&ni)
                    .fold(0i64, |acc, x| acc | x)
                    .to_string())
            }
            "xor" => {
                return Ok((0..args.len())
                    .map(&ni)
                    .fold(0i64, |acc, x| acc ^ x)
                    .to_string())
            }
            "+" => return num_str((0..args.len()).map(&n).sum()),
            "*" => return num_str((0..args.len()).map(&n).product()),
            "-" => return num_str((1..args.len()).map(&n).fold(n(0), |acc, x| acc - x)),
            "/" => {
                return num_str((1..args.len()).map(&n).fold(n(0), |acc, x| {
                    if x != 0.0 {
                        acc / x
                    } else {
                        acc
                    }
                }))
            }
            "fix" => {
                let value = n(0);
                if !value.is_finite() {
                    return Err(non_finite(value));
                }
                return Ok((value.trunc() as i64).to_string());
            }
            "rtos" => {
                let precision = parse_precision(args.get(2))?;
                let value = n(0);
                if !value.is_finite() {
                    return Err(non_finite(value));
                }
                return Ok(rtos(value, precision));
            }
            "angtos" => {
                let precision = parse_precision(args.get(2))?;
                let value = n(0);
                if !value.is_finite() {
                    return Err(non_finite(value));
                }
                return Ok(angtos(value, ni(1), precision));
            }
            "edtime" => return Ok(edtime(n(0), &a(1))),
            "time" => return Ok(seconds_from_julian(self.env.now_julian).to_string()),
            // Unknown function: DIESEL concatenates the evaluated arguments.
            _ => {}
        }
        Ok(args.join(""))
    }

    /// One required argument at nesting level `depth`.
    fn required(
        &mut self,
        func: &str,
        raw: &[&str],
        index: usize,
        depth: u8,
    ) -> Result<String, DieselFailure> {
        self.arg(raw, index, depth)?.ok_or_else(|| {
            DieselFailure::Invalid(format!(
                "DIESEL function '{func}' is missing argument {}",
                index + 1
            ))
        })
    }

    /// The upstream `getvar` plus this connector's document mapping (see the
    /// module documentation for the full table). Unresolvable names are
    /// `Unresolved`, never a guessed value.
    fn getvar(&self, name: &str) -> Result<String, DieselFailure> {
        let key = name.trim().trim_start_matches('*').to_ascii_lowercase();
        match key.as_str() {
            "cdate" => {
                let (year, month, day, hour, minute, second) =
                    acadrust::fields::julian_parts(self.env.now_julian);
                Ok(format!(
                    "{year:04}{month:02}{day:02}.{hour:02}{minute:02}{second:02}"
                ))
            }
            // Upstream: DATE counts the day fraction from midnight.
            "date" => Ok(format!("{:.6}", self.env.now_julian + 0.5)),
            "tdcreate" | "tducreate" | "tdupdate" | "tduupdate" => {
                let Some(dates) = &self.env.header_dates else {
                    return Err(DieselFailure::Unresolved(format!(
                        "$(getvar,{name}) needs the parsed document header dates, which this \
                         context does not provide"
                    )));
                };
                let value = match key.as_str() {
                    "tdcreate" => dates.create,
                    "tducreate" => dates.universal_create,
                    "tdupdate" => dates.update,
                    _ => dates.universal_update,
                };
                Ok(format!("{value:.6}"))
            }
            "title" | "author" | "subject" | "keywords" | "comments" => {
                let Some(metadata) = self.env.metadata else {
                    return Err(DieselFailure::Unresolved(format!(
                        "$(getvar,{name}) needs the document metadata, which this context does \
                         not provide"
                    )));
                };
                let value = match key.as_str() {
                    "title" => metadata.title.as_deref(),
                    "author" => metadata.author.as_deref(),
                    "subject" => metadata.subject.as_deref(),
                    "keywords" => metadata.keywords.as_deref(),
                    _ => metadata.comments.as_deref(),
                };
                match value {
                    Some(value) if !value.trim().is_empty() => Ok(value.to_string()),
                    _ => Err(DieselFailure::Unresolved(format!(
                        "the document metadata has no non-blank '{key}' property for \
                         $(getvar,{name})"
                    ))),
                }
            }
            "cannoscale" => match self.env.document_annotation_scale {
                Some(scale) if !scale.trim().is_empty() => Ok(scale.to_string()),
                _ => Err(DieselFailure::Unresolved(format!(
                    "$(getvar,{name}) needs the drawing's active annotation scale (CANNOSCALE), \
                     which this context does not provide"
                ))),
            },
            "loginname" => Err(DieselFailure::Unresolved(format!(
                "$(getvar,{name}) needs a login-name source this context does not provide"
            ))),
            other => match other.strip_prefix("customdp.") {
                Some(property) => {
                    let Some(metadata) = self.env.metadata else {
                        return Err(DieselFailure::Unresolved(format!(
                            "$(getvar,{name}) needs the document's custom properties, which this \
                             context does not provide"
                        )));
                    };
                    match metadata
                        .custom
                        .iter()
                        .find(|(key, _)| key.eq_ignore_ascii_case(property))
                        .map(|(_, value)| value)
                    {
                        Some(value) if !value.trim().is_empty() => Ok(value.clone()),
                        _ => Err(DieselFailure::Unresolved(format!(
                            "the document's custom properties have no non-blank '{property}' \
                             entry for $(getvar,{name})"
                        ))),
                    }
                }
                None => Err(DieselFailure::Unresolved(format!(
                    "DIESEL getvar variable '{name}' has no value source in this context \
                     (resolvable: date, cdate, tdcreate, tducreate, tdupdate, tduupdate, title, \
                     author, subject, keywords, comments, customdp.<name>, cannoscale)"
                ))),
            },
        }
    }
}

fn output_too_long() -> DieselFailure {
    DieselFailure::Invalid(format!(
        "the evaluated DIESEL text exceeds the {MAX_DIESEL_OUTPUT_CHARS}-character output bound"
    ))
}

fn non_finite(value: f64) -> DieselFailure {
    DieselFailure::Invalid(format!(
        "DIESEL arithmetic or formatting produced a non-finite number ({value})"
    ))
}

/// The optional precision of `rtos`/`angtos` (upstream parses the evaluated
/// third argument without trimming; a non-numeric or missing value keeps the
/// formatter default).
fn parse_precision(raw: Option<&String>) -> Result<Option<usize>, DieselFailure> {
    let Some(value) = raw.and_then(|text| text.parse::<usize>().ok()) else {
        return Ok(None);
    };
    if value > MAX_DIESEL_PRECISION {
        return Err(DieselFailure::Invalid(format!(
            "DIESEL formatting precision {value} exceeds the {MAX_DIESEL_PRECISION}-digit bound"
        )));
    }
    Ok(Some(value))
}

fn split_top_commas(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut current = String::new();
    for c in text.chars() {
        match c {
            '(' => {
                depth += 1;
                current.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(c);
            }
            ',' if depth == 0 => {
                parts.push(current.clone());
                current.clear();
            }
            _ => current.push(c),
        }
    }
    parts.push(current);
    parts
}

fn bool_str(value: bool) -> String {
    if value { "1" } else { "0" }.to_string()
}

/// `num_str` of upstream: integral values with `|x| < 1e15` print as `i64`,
/// anything else with `f64` `Display`; non-finite values are refused by name.
fn num_str(value: f64) -> Result<String, DieselFailure> {
    if !value.is_finite() {
        return Err(non_finite(value));
    }
    if value.fract() == 0.0 && value.abs() < 1e15 {
        Ok(format!("{}", value as i64))
    } else {
        Ok(format!("{value}"))
    }
}

/// Unix seconds of a Julian date, rounded, as upstream `$(time)` computes it.
fn seconds_from_julian(julian: f64) -> i64 {
    ((julian - 2_440_587.5) * 86_400.0).round() as i64
}

/// No leading minus when a negative value rounds to zero (upstream `signed`).
fn signed(negative: bool, text: String) -> String {
    let rounds_to_zero = text.contains('0') && !text.contains(|c| matches!(c, '1'..='9'));
    if negative && !rounds_to_zero {
        format!("-{text}")
    } else {
        text
    }
}

/// `$(rtos,value[,mode,prec])`: decimal with `prec` fractional digits (4).
fn rtos(value: f64, precision: Option<usize>) -> String {
    signed(
        value < 0.0,
        format!("{:.*}", precision.unwrap_or(4), value.abs()),
    )
}

/// `$(angtos,value[,mode,prec])`: `value` in radians; upstream normalises one
/// turn (`rem_euclid`), so the result never carries a sign. Mode 0 decimal
/// degrees, 1 degrees/minutes/seconds, 2 grads, 3 radians (an `r` suffix),
/// 4 surveyor's bearing; any other mode is decimal degrees.
fn angtos(value: f64, mode: i64, precision: Option<usize>) -> String {
    use std::f64::consts::{PI, TAU};
    let precision = precision.unwrap_or(0);
    let a = value.rem_euclid(TAU);
    let fixed = |x: f64| format!("{x:.precision$}");
    let dms = |deg: f64| match precision {
        0 => format!("{}d", deg.round()),
        1 | 2 => {
            let minutes = (deg * 60.0).round() as i64;
            format!("{}d{}'", minutes / 60, minutes % 60)
        }
        _ => {
            let k = precision.saturating_sub(4);
            let scale = 10f64.powi(k as i32);
            let seconds = (deg * 3600.0 * scale).round() / scale;
            let whole = seconds.trunc() as i64;
            let part = seconds - (whole - whole % 60) as f64;
            format!("{}d{}'{:.k$}\"", whole / 3600, whole % 3600 / 60, part)
        }
    };
    // An angle within one turn that rounds to 360 degrees is none.
    let turned = |text: String, none: String| {
        if text.starts_with("360") {
            none
        } else {
            text
        }
    };
    match mode {
        1 => turned(dms(a.to_degrees()), dms(0.0)),
        2 => format!("{}g", fixed(a * 200.0 / PI)),
        3 => format!("{}r", fixed(a)),
        4 => {
            let deg = a.to_degrees();
            let (north_south, bearing, east_west) = if deg <= 90.0 {
                ('N', 90.0 - deg, 'E')
            } else if deg <= 180.0 {
                ('N', deg - 90.0, 'W')
            } else if deg <= 270.0 {
                ('S', 270.0 - deg, 'W')
            } else {
                ('S', deg - 270.0, 'E')
            };
            let text = dms(bearing);
            if precision > 0 && text == dms(90.0) {
                east_west.to_string()
            } else if precision > 0 && text == dms(0.0) {
                north_south.to_string()
            } else {
                format!("{north_south} {text} {east_west}")
            }
        }
        _ => turned(fixed(a.to_degrees()), fixed(0.0)),
    }
}

/// Day of week for a Julian date: 0 = Sunday … 6 = Saturday (upstream
/// `weekday`, private there).
fn weekday(julian: f64) -> u32 {
    let seconds = ((julian - 2_440_587.5) * 86_400.0).round() as i64;
    let days = seconds.div_euclid(86_400);
    ((days + 4).rem_euclid(7)) as u32
}

/// `$(edtime,time,picture)` — format the Julian `time` per a DIESEL picture
/// (case-sensitive tokens, longest match first). `MM` = minutes, `MO` = month,
/// a single `H` is the unpadded hour (upstream `edtime`).
fn edtime(julian: f64, picture: &str) -> String {
    let (year, month, day, hour, minute, second) = acadrust::fields::julian_parts(julian);
    let weekday = weekday(julian);
    let ampm = picture.contains("AM/PM")
        || picture.contains("am/pm")
        || picture.contains("A/P")
        || picture.contains("a/p");
    let hour12 = if ampm {
        let x = hour % 12;
        if x == 0 {
            12
        } else {
            x
        }
    } else {
        hour
    };
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const DAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let month_name = MONTHS[(month as usize).clamp(1, 12) - 1];
    let day_name = DAYS[(weekday as usize) % 7];
    let tokens: [(&str, String); 17] = [
        ("MONTH", month_name.to_string()),
        ("MON", month_name.chars().take(3).collect()),
        ("MO", format!("{month:02}")),
        ("DDDD", day_name.to_string()),
        ("DDD", day_name.chars().take(3).collect()),
        ("DD", format!("{day:02}")),
        ("YYYY", format!("{year:04}")),
        ("YY", format!("{:02}", (year % 100).unsigned_abs())),
        ("HH", format!("{hour12:02}")),
        ("MM", format!("{minute:02}")),
        ("SS", format!("{second:02}")),
        ("AM/PM", if hour < 12 { "AM" } else { "PM" }.to_string()),
        ("am/pm", if hour < 12 { "am" } else { "pm" }.to_string()),
        ("A/P", if hour < 12 { "A" } else { "P" }.to_string()),
        ("a/p", if hour < 12 { "a" } else { "p" }.to_string()),
        ("M", format!("{month}")),
        ("D", format!("{day}")),
    ];
    let chars: Vec<char> = picture.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    'scan: while i < chars.len() {
        for (token, value) in &tokens {
            let len = token.chars().count();
            if i + len <= chars.len() && chars[i..i + len].iter().collect::<String>() == *token {
                out.push_str(value);
                i += len;
                continue 'scan;
            }
        }
        if chars[i] == 'H' {
            out.push_str(&hour12.to_string());
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

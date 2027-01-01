//! Bounded `AcExpr` field-formula evaluation, mirroring acadrust 0.7.0's
//! `fields.rs` AcExpr parser.
//!
//! The grammar and functions are copied from upstream 0.7.0 (not invented):
//!
//! * numbers (`12`, `1.5`, `1e-3`), the constant `pi`, and the numeric
//!   operators `+ - * / ^` with unary `-`/`+` and parentheses;
//! * `abs(x)`, `sqrt(x)`, `round(x)` in every host;
//! * in a table-cell formula only: A1-style cell references (`A1`, `B2`,
//!   case-insensitive column letters), cell ranges `A1:C3` as function
//!   arguments, and the aggregate functions `sum`, `average`/`mean`, `count`,
//!   `min`, `max`, `product`;
//! * operands that are nested fields: `%<\_FldIdx N>%` reads the Nth child of
//!   the formula. When the modeled row carries the formula's own nested child
//!   fields (`AcExprContext::nested`, an `AcExpr` field's operand fields), the
//!   Nth operand is evaluated recursively (bounded to 8 levels) and its
//!   evaluated display text contributes the first number written in it; a row
//!   without modeled nested children falls back to the flat `children` slots
//!   the caller supplies. A whole inline field code `%<\AcVar …>%` is
//!   evaluated through the same shared evaluator and its display text numbers
//!   likewise.
//!
//! Upstream 0.7.0's AcExpr grammar has **no** string literals, comparison
//! operators or string concatenation; they are reported as invalid instead of
//! being invented here. `table(%<\_ObjIdx n>%).evaluate(...)` / `.A1` object
//! references ARE supported in a bounded form: `n` resolves through the
//! formula field's imported object references ([`cad_domain::FieldObjectRef`])
//! and the target `TABLE`'s cells are read through the caller's
//! `AcExprTableSource`; a raw `%<\_ObjId N>%` handle stays outside this subset.
//!
//! Product boundaries (never a fabricated value or a written `####`):
//!
//! * `\_FldIdx N` resolves the formula's modeled nested child field `N` when
//!   present (an `AcExpr` field's own operand fields, recursively), else the
//!   row's flat child slot `N` (the pre-125 shape); a missing operand is
//!   unresolved and never zero; a flat formula referencing its own index is
//!   unresolved;
//! * a result that is not finite, a division by zero, an out-of-32-bit integer
//!   result, a malformed expression and an unknown or table-only function are
//!   [`AcExprFailure::Invalid`] (the caller reports `updatefield.unsupported`
//!   and keeps the cached text) instead of upstream's `####`;
//! * a missing, self-referential or unresolvable cell/child is
//!   [`AcExprFailure::Unresolved`] (the caller reports
//!   `updatefield.not_evaluated` and keeps the cached text);
//! * an explicit `\f "…"` format picture is applied by acadrust's own
//!   formatter, but pictures that read the drawing header
//!   (`%lu6` current units, `%au5` current angle units, or a header-sourced
//!   precision when `%pr` is absent) are rejected by name because a
//!   `FieldRow` carries no `$LUNITS`/`$LUPREC`/`$AUNITS` header. For pictures
//!   with an explicit precision and format (for example `%lu2%pr2`) upstream's
//!   formatter is used verbatim.

use cad_db::DocumentMetadata;
use cad_domain::{FieldChild, FieldObjectRef};

use super::field_table_ref::AcExprTableSource;
use super::{FieldEvalOutcome, FieldEvalSource};

/// How one referenced table cell contributes to an `AcExpr` formula.
#[derive(Debug, Clone, PartialEq)]
pub enum AcExprCell {
    /// A numeric value. A formula cell contributes its full-precision result,
    /// a plain numeric cell its parsed value.
    Number(f64),
    /// An empty or non-numeric plain cell: skipped inside a range, invalid as
    /// a direct operand (upstream `CellNum::Blank`).
    Blank,
    /// A cell whose value cannot be resolved, with a stable reason (circular
    /// formula reference, a field cell that is not a single `AcExpr` formula,
    /// or a referenced formula that itself could not be evaluated).
    Unresolved(String),
}

/// The row-local and table-local inputs an `AcExpr` field reads besides the
/// document metadata, clock and annotation-scale source.
pub struct AcExprContext<'a> {
    /// The row's child fields in `%<\_FldIdx N>%` order; `Some(text)` is the
    /// child's evaluated display text, `None` marks a slot with no value.
    pub children: &'a [Option<String>],
    /// The index of the formula field inside its row, when known; a formula
    /// marker naming this index is unresolved (never recursive).
    pub self_index: Option<usize>,
    /// Whether the formula is hosted by a table cell. Cell references and the
    /// aggregate functions exist only in this context (upstream `table` flag).
    pub in_table: bool,
    /// Resolves a 0-based `(column, row)` A1 cell reference in the host table.
    pub cell: Option<&'a dyn Fn(usize, usize) -> AcExprCell>,
    /// The formula's own modeled nested child fields (an `AcExpr` field's
    /// operand fields). When this list is non-empty, `%<\_FldIdx N>%` resolves
    /// here — each operand is evaluated recursively through the shared
    /// evaluator, bounded to 8 levels — instead of the flat `children` slots.
    /// Empty for a formula whose row has no modeled nested children.
    pub nested: &'a [FieldChild],
    /// The formula field's resolved `%<\_ObjIdx N>%` object references (target
    /// `TABLE` entities for a cross-table reference); a marker without one is
    /// unresolved, never guessed.
    pub object_refs: &'a [FieldObjectRef],
    /// Resolves `table(%<\_ObjIdx n>%)` operands to the target TABLE's cells;
    /// `None` outside the database path, where `table(...)` is unresolved.
    pub tables: Option<&'a dyn AcExprTableSource>,
}

impl<'a> AcExprContext<'a> {
    /// A context with no child values, no table and no cell resolver.
    pub fn empty() -> Self {
        Self {
            children: &[],
            self_index: None,
            in_table: false,
            cell: None,
            nested: &[],
            object_refs: &[],
            tables: None,
        }
    }
}

/// Why an `AcExpr` could not be evaluated as a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcExprFailure {
    /// The expression is malformed or outside the bounded subset (upstream
    /// `ExprError::Invalid`).
    Invalid(String),
    /// The expression needs a child/table input this context does not provide
    /// (upstream `ExprError::Unresolved`).
    Unresolved(String),
}

/// A successfully evaluated `AcExpr`.
#[derive(Debug, Clone, PartialEq)]
pub struct AcExprValue {
    /// The display text, formatted like upstream (`\f` picture, plain numeric
    /// text for table formulas, integer text or six decimals otherwise).
    pub display: String,
    /// The numeric value another formula's cell reference reads (full
    /// precision, not re-parsed from the display text).
    pub number: f64,
}

/// Evaluate one `AcExpr` field code with the supplied row/table context.
pub fn evaluate_ac_expr(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    context: &AcExprContext<'_>,
) -> Result<AcExprValue, AcExprFailure> {
    evaluate_ac_expr_at(code, metadata, now_julian, source, context, 0)
}

/// The notebook's nested-inline-field recursion bound (upstream uses 8).
const MAX_INLINE_FIELD_DEPTH: u8 = 8;

pub(super) fn evaluate_ac_expr_at(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    context: &AcExprContext<'_>,
    depth: u8,
) -> Result<AcExprValue, AcExprFailure> {
    let code = code.trim();
    let code = code
        .strip_prefix("%<")
        .and_then(|inner| inner.strip_suffix(">%"))
        .map(str::trim)
        .unwrap_or(code);
    let body = code.strip_prefix("\\AcExpr").unwrap_or(code);
    // The formula's own format follows the expression; a nested field's
    // `\f "…"` sits inside its `%<…>%` and belongs to that field.
    let (expr, fmt) = match top_level_find(body, "\\f ") {
        Some(at) => (body[..at].trim(), format_of(&body[at + 3..])),
        None => (body.trim(), String::new()),
    };
    let mut parser = ExprParser {
        metadata,
        now_julian,
        source,
        ctx: context,
        s: expr.as_bytes(),
        i: 0,
        depth,
        used_cells: false,
        host_cells: context.in_table,
        table_scope: None,
    };
    let value = parser.parse_all().map_err(AcExprFailure::from)?;
    let number = value.real();
    if !number.is_finite() {
        return Err(AcExprFailure::Invalid(
            "the formula result is not a finite number".into(),
        ));
    }
    let display = if !fmt.is_empty() {
        format_picture(metadata, now_julian, number, &fmt)?
    } else if parser.used_cells {
        num_str(number)
    } else {
        match value {
            Num::Int(n) => n.to_string(),
            Num::Real(x) => six_decimals(x),
        }
    };
    Ok(AcExprValue { display, number })
}

fn format_picture(
    metadata: &DocumentMetadata,
    now_julian: f64,
    number: f64,
    picture: &str,
) -> Result<String, AcExprFailure> {
    if picture_uses_document_header(picture) {
        return Err(AcExprFailure::Invalid(format!(
            "the AcExpr format picture {picture:?} reads the drawing's \
             $LUNITS/$LUPREC/$AUNITS header (current units or a header-sourced precision), \
             which the field row model does not carry; it is outside the supported subset"
        )));
    }
    let doc = super::document_from_metadata(metadata);
    let context = super::HostContext {
        now_julian,
        annotation_scale: None,
    };
    let escaped = picture.replace('"', "\\\"");
    // Format the computed number through acadrust's own formatter so explicit
    // pictures keep upstream's rounding, separators and prefixes/suffixes.
    let code = format!("\\AcExpr ({number:?}) \\f \"{escaped}\"");
    acadrust::fields::evaluate_code(&doc, &code, &[], None, &context)
        .filter(|shown| shown != "####")
        .ok_or_else(|| {
            AcExprFailure::Invalid(format!(
                "the AcExpr format picture {picture:?} could not be applied to the formula result"
            ))
        })
}

/// Whether a `\f` picture reads the drawing header (`$LUNITS`, `$LUPREC`,
/// `$AUNITS`, `$AUPREC`) instead of carrying its own precision/format.
fn picture_uses_document_header(picture: &str) -> bool {
    let tokens = picture_tokens(picture);
    // `%bl`/`%lw` branches return before any header-sourced precision.
    if tokens.iter().any(|(key, _)| key == "bl" || key == "lw") {
        return false;
    }
    if tokens
        .iter()
        .any(|(key, n)| (key == "lu" && *n == 6) || (key == "au" && *n == 5))
    {
        return true;
    }
    // Without `%pr` the number formatter takes the precision from the header.
    !tokens.iter().any(|(key, _)| key == "pr")
}

/// The `%XX[n]` tokens of a picture, scanned the way upstream `Picture::parse`
/// consumes them (including `%.Nf` printf precision).
fn picture_tokens(picture: &str) -> Vec<(String, i64)> {
    let mut tokens = Vec::new();
    let mut rest = picture;
    while let Some(at) = rest.find('%') {
        let tail = &rest[at + 1..];
        if let Some(d) = tail.strip_prefix('.') {
            let digits: String = d.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() && d[digits.len()..].starts_with('f') {
                rest = &d[digits.len() + 1..];
                continue;
            }
        }
        let key: String = tail
            .chars()
            .take_while(|c| c.is_ascii_alphabetic())
            .take(2)
            .collect();
        if key.len() < 2 {
            rest = tail;
            continue;
        }
        let after_key = &tail[key.len()..];
        let digits: String = after_key
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let mut end = key.len() + digits.len();
        if let Some(arg) = after_key[digits.len()..]
            .strip_prefix('[')
            .and_then(|a| a.find(']').map(|e| &a[..e]))
        {
            end += arg.len() + 2;
        }
        let n: i64 = digits.parse().unwrap_or(0);
        tokens.push((key, n));
        rest = &tail[end..];
    }
    tokens
}

fn format_of(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').unwrap_or(s);
    let s = s.strip_suffix('"').unwrap_or(s);
    s.replace("\\\"", "\"")
}

/// The upstream `signed`/six-decimals formatting for an unformatted real.
fn six_decimals(v: f64) -> String {
    let text = format!("{:.6}", v.abs());
    let rounds_to_zero = text.contains('0') && !text.contains(|c| matches!(c, '1'..='9'));
    if v < 0.0 && !rounds_to_zero {
        format!("-{text}")
    } else {
        text
    }
}

/// The upstream `num_str` used for cell formulas (plain numeric text).
fn num_str(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

// ── AcExpr parser (acadrust 0.7.0 `fields.rs` grammar) ──────────────────────

#[derive(Debug, Clone, Copy)]
pub(crate) enum Num {
    Int(i64),
    Real(f64),
}

impl Num {
    fn real(self) -> f64 {
        match self {
            Num::Int(n) => n as f64,
            Num::Real(x) => x,
        }
    }
}

pub(super) enum ExprError {
    Invalid(String),
    Unresolved(String),
}

impl From<ExprError> for AcExprFailure {
    fn from(error: ExprError) -> Self {
        match error {
            ExprError::Invalid(reason) => AcExprFailure::Invalid(reason),
            ExprError::Unresolved(reason) => AcExprFailure::Unresolved(reason),
        }
    }
}

pub(super) type ExprResult = Result<Num, ExprError>;

enum CellNum {
    Num(Num),
    Blank,
    Unknown(String),
}

/// Upstream `int_checked`: an integer result must fit the 32-bit AcExpr range.
fn int_checked(n: Option<i64>) -> ExprResult {
    match n {
        Some(n) if i32::try_from(n).is_ok() => Ok(Num::Int(n)),
        _ => Err(ExprError::Invalid(
            "an integer result is outside the 32-bit AcExpr range".into(),
        )),
    }
}

/// 0-based `(column, row)` rendered as the A1 reference upstream accepts.
fn cell_label(col: usize, row: usize) -> String {
    let mut letters = Vec::new();
    let mut c = col + 1;
    while c > 0 {
        letters.push(b'A' + ((c - 1) % 26) as u8);
        c = (c - 1) / 26;
    }
    letters.reverse();
    let mut label = String::from_utf8(letters).unwrap_or_default();
    label.push_str(&(row + 1).to_string());
    label
}

/// Parse an A1-style cell reference at `*i`, returning 0-based `(col, row)`.
fn parse_cellref(s: &[u8], i: &mut usize) -> Option<(usize, usize)> {
    let start = *i;
    let mut col = 0usize;
    let mut has_col = false;
    while let Some(&b) = s.get(*i) {
        if b.is_ascii_alphabetic() {
            let Some(next) = col
                .checked_mul(26)
                .and_then(|c| c.checked_add((b.to_ascii_uppercase() - b'A' + 1) as usize))
            else {
                *i = start;
                return None;
            };
            col = next;
            *i += 1;
            has_col = true;
        } else {
            break;
        }
    }
    let mut row = 0usize;
    let mut has_row = false;
    while let Some(&b) = s.get(*i) {
        if b.is_ascii_digit() {
            let Some(next) = row
                .checked_mul(10)
                .and_then(|r| r.checked_add((b - b'0') as usize))
            else {
                *i = start;
                return None;
            };
            row = next;
            *i += 1;
            has_row = true;
        } else {
            break;
        }
    }
    if has_col && has_row && col >= 1 && row >= 1 {
        Some((col - 1, row - 1))
    } else {
        *i = start;
        None
    }
}

/// Length of the `%<…>%` marker `s` starts with, nested markers included.
fn field_marker_len(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    if !s.starts_with("%<") {
        return None;
    }
    let (mut i, mut depth) = (0usize, 0usize);
    while i + 1 < b.len() {
        if b[i] == b'%' && b[i + 1] == b'<' {
            depth += 1;
            i += 2;
        } else if b[i] == b'>' && b[i + 1] == b'%' {
            depth = depth.saturating_sub(1);
            i += 2;
            if depth == 0 {
                return Some(i);
            }
        } else {
            i += 1;
        }
    }
    None
}

/// Byte offset of the first `pat` in `s` outside any nested `%<…>%` field.
fn top_level_find(s: &str, pat: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"%<") {
            depth += 1;
            i += 2;
        } else if b[i..].starts_with(b">%") {
            depth = depth.saturating_sub(1);
            i += 2;
        } else {
            if depth == 0 && b[i..].starts_with(pat.as_bytes()) {
                return Some(i);
            }
            i += 1;
        }
    }
    None
}

/// The number upstream's nested-field operand reads: the first number written
/// in a field's display text (`+1.25`, `-3`, `1,234.50`, `12,5`), ignoring
/// MTEXT codes and any prefix or suffix around it.
fn number_in_text(text: &str) -> Option<f64> {
    let plain = mtext_plain(text);
    let s = plain.trim();
    let start = s.find(|c: char| c.is_ascii_digit() || c == '.')?;
    let negative = s[..start].trim_end().ends_with('-');
    let run: String = s[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    let run = run.trim_end_matches(['.', ',']);
    // The last separator is the decimal one when both occur; a lone comma is
    // decimal unless it groups exactly three digits.
    let normalized = match (run.rfind('.'), run.rfind(',')) {
        (Some(d), Some(c)) if c > d => run.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => run.replace(',', ""),
        (None, Some(c)) if run.matches(',').count() > 1 || run.len() - c - 1 == 3 => {
            run.replace(',', "")
        }
        (None, Some(_)) => run.replace(',', "."),
        _ => run.to_string(),
    };
    let v: f64 = normalized.parse().ok()?;
    Some(if negative { -v } else { v })
}

/// MTEXT contents without formatting codes (`{\H2;12.5}` → `12.5`).
fn mtext_plain(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' | '}' => {}
            '\\' => match chars.next() {
                Some('P') | Some('~') => out.push(' '),
                Some(c @ ('\\' | '{' | '}')) => out.push(c),
                // Codes with an argument run to the next `;`.
                Some('A' | 'C' | 'c' | 'F' | 'f' | 'H' | 'Q' | 'T' | 'W' | 'p' | 'S') => {
                    for c in chars.by_ref() {
                        if c == ';' {
                            break;
                        }
                    }
                }
                _ => {}
            },
            _ => out.push(c),
        }
    }
    out
}

pub(super) struct ExprParser<'a, 's> {
    metadata: &'a DocumentMetadata,
    now_julian: f64,
    source: &'a FieldEvalSource<'s>,
    pub(super) ctx: &'a AcExprContext<'a>,
    pub(super) s: &'a [u8],
    pub(super) i: usize,
    depth: u8,
    pub(super) used_cells: bool,
    pub(super) host_cells: bool,
    /// `Some(n)` inside `table(%<\_ObjIdx n>%).…`: A1 cell references read the
    /// table named by object-reference `n` instead of the host table.
    pub(super) table_scope: Option<usize>,
}

impl ExprParser<'_, '_> {
    fn parse_all(&mut self) -> ExprResult {
        let v = self.parse_expr()?;
        self.skip_ws();
        if self.i == self.s.len() {
            Ok(v)
        } else {
            Err(ExprError::Invalid(format!(
                "unexpected trailing text at offset {} of the AcExpr formula",
                self.i
            )))
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    pub(super) fn skip_ws(&mut self) {
        while self.peek() == Some(b' ') {
            self.i += 1;
        }
    }

    pub(super) fn eat(&mut self, c: u8) -> bool {
        self.skip_ws();
        let hit = self.peek() == Some(c);
        if hit {
            self.i += 1;
        }
        hit
    }

    pub(super) fn parse_expr(&mut self) -> ExprResult {
        let mut v = self.parse_term()?;
        loop {
            if self.eat(b'+') {
                let rhs = self.parse_term()?;
                v = match (v, rhs) {
                    (Num::Int(a), Num::Int(b)) => int_checked(a.checked_add(b))?,
                    (a, b) => Num::Real(a.real() + b.real()),
                };
            } else if self.eat(b'-') {
                let rhs = self.parse_term()?;
                v = match (v, rhs) {
                    (Num::Int(a), Num::Int(b)) => int_checked(a.checked_sub(b))?,
                    (a, b) => Num::Real(a.real() - b.real()),
                };
            } else {
                return Ok(v);
            }
        }
    }

    fn parse_term(&mut self) -> ExprResult {
        let mut v = self.parse_power()?;
        loop {
            if self.eat(b'*') {
                let rhs = self.parse_power()?;
                v = match (v, rhs) {
                    (Num::Int(a), Num::Int(b)) => int_checked(a.checked_mul(b))?,
                    (a, b) => Num::Real(a.real() * b.real()),
                };
            } else if self.eat(b'/') {
                let d = self.parse_power()?.real();
                if d == 0.0 {
                    return Err(ExprError::Invalid("division by zero".into()));
                }
                v = Num::Real(v.real() / d);
            } else {
                return Ok(v);
            }
        }
    }

    fn parse_power(&mut self) -> ExprResult {
        let mut v = self.parse_unary()?;
        while self.eat(b'^') {
            let e = self.parse_unary()?;
            v = Num::Real(v.real().powf(e.real()));
        }
        Ok(v)
    }

    fn parse_unary(&mut self) -> ExprResult {
        if self.eat(b'-') {
            return Ok(match self.parse_primary()? {
                Num::Int(n) => Num::Int(-n),
                Num::Real(x) => Num::Real(-x),
            });
        }
        self.eat(b'+');
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> ExprResult {
        self.skip_ws();
        match self.peek() {
            None => Err(ExprError::Invalid(
                "the AcExpr formula ends unexpectedly".into(),
            )),
            Some(b'(') => {
                self.i += 1;
                let v = self.parse_expr()?;
                if !self.eat(b')') {
                    return Err(ExprError::Invalid(
                        "unclosed '(' in the AcExpr formula".into(),
                    ));
                }
                Ok(v)
            }
            Some(c) if c.is_ascii_digit() || c == b'.' => self.parse_number(),
            Some(c) if c.is_ascii_alphabetic() => self.parse_name(),
            Some(b'%') => self.parse_nested_field(),
            Some(other) => Err(ExprError::Invalid(format!(
                "unexpected character {:?} where a number, name, '(' or field marker is expected \
                 (string literals, comparisons and concatenation are not part of AcExpr)",
                other as char
            ))),
        }
    }

    fn parse_number(&mut self) -> ExprResult {
        let start = self.i;
        let mut real = false;
        while let Some(b) = self.peek() {
            match b {
                b'0'..=b'9' => {}
                b'.' => real = true,
                b'e' | b'E' => {
                    real = true;
                    if matches!(self.s.get(self.i + 1), Some(b'+') | Some(b'-')) {
                        self.i += 1;
                    }
                }
                _ => break,
            }
            self.i += 1;
        }
        let text = std::str::from_utf8(&self.s[start..self.i])
            .map_err(|_| ExprError::Invalid("a number is not valid UTF-8".into()))?;
        if real {
            text.parse::<f64>()
                .map(Num::Real)
                .map_err(|_| ExprError::Invalid(format!("malformed number {text:?}")))
        } else {
            match text.parse::<i64>() {
                Ok(n) => int_checked(Some(n)),
                Err(_) => Err(ExprError::Invalid(format!("malformed integer {text:?}"))),
            }
        }
    }

    pub(super) fn parse_name(&mut self) -> ExprResult {
        let start = self.i;
        while matches!(self.peek(), Some(b) if b.is_ascii_alphabetic()) {
            self.i += 1;
        }
        let name = std::str::from_utf8(&self.s[start..self.i])
            .map_err(|_| ExprError::Invalid("a name is not valid UTF-8".into()))?
            .to_ascii_lowercase();
        if self.peek() == Some(b'(') {
            self.i += 1;
            if name == "table" {
                return self.parse_table_ref();
            }
            let vals = self.parse_args()?;
            if !self.eat(b')') {
                return Err(ExprError::Invalid(format!(
                    "function '{name}' is missing its closing ')'"
                )));
            }
            return apply_func(
                &name,
                &vals,
                self.ctx.in_table || self.table_scope.is_some(),
            );
        }
        if name == "pi" {
            return Ok(Num::Real(std::f64::consts::PI));
        }
        self.i = start;
        let Some((col, row)) = parse_cellref(self.s, &mut self.i) else {
            return Err(ExprError::Invalid(format!(
                "unknown name '{name}' is not a supported AcExpr function, constant or cell \
                 reference"
            )));
        };
        match self.cell(col, row)? {
            CellNum::Num(v) => Ok(v),
            CellNum::Blank => Err(ExprError::Invalid(format!(
                "cell {} is blank or not numeric",
                cell_label(col, row)
            ))),
            CellNum::Unknown(reason) => Err(ExprError::Unresolved(format!(
                "cell {} has no resolvable numeric value: {reason}",
                cell_label(col, row)
            ))),
        }
    }

    fn cell(&mut self, col: usize, row: usize) -> Result<CellNum, ExprError> {
        if let Some(object_index) = self.table_scope {
            let Some(tables) = self.ctx.tables else {
                return Err(ExprError::Unresolved(format!(
                    "cell reference {} needs a table object-reference resolver for \
                     %<\\_ObjIdx {object_index}>%, and this context provides none",
                    cell_label(col, row)
                )));
            };
            return match tables.table_cell(self.ctx.object_refs, object_index, col, row) {
                Ok(AcExprCell::Number(v)) => Ok(CellNum::Num(Num::Real(v))),
                Ok(AcExprCell::Blank) => Ok(CellNum::Blank),
                Ok(AcExprCell::Unresolved(reason)) => Ok(CellNum::Unknown(reason)),
                Err(reason) => Err(ExprError::Unresolved(reason)),
            };
        }
        if !self.ctx.in_table {
            return Err(ExprError::Unresolved(format!(
                "cell reference {} needs a host table; this formula is not in a table cell",
                cell_label(col, row)
            )));
        }
        let Some(resolve) = self.ctx.cell else {
            return Err(ExprError::Unresolved(format!(
                "cell reference {} has no host table cell resolver in this context",
                cell_label(col, row)
            )));
        };
        if self.host_cells {
            self.used_cells = true;
        }
        Ok(match resolve(col, row) {
            AcExprCell::Number(v) => CellNum::Num(Num::Real(v)),
            AcExprCell::Blank => CellNum::Blank,
            AcExprCell::Unresolved(reason) => CellNum::Unknown(reason),
        })
    }

    fn parse_args(&mut self) -> Result<Vec<Num>, ExprError> {
        let mut vals = Vec::new();
        loop {
            self.skip_ws();
            let save = self.i;
            match parse_cellref(self.s, &mut self.i) {
                Some((first_col, first_row)) if self.eat(b':') => {
                    self.skip_ws();
                    let Some((last_col, last_row)) = parse_cellref(self.s, &mut self.i) else {
                        return Err(ExprError::Invalid(
                            "a cell range needs a second cell reference after ':'".into(),
                        ));
                    };
                    for row in first_row.min(last_row)..=first_row.max(last_row) {
                        for col in first_col.min(last_col)..=first_col.max(last_col) {
                            match self.cell(col, row)? {
                                CellNum::Num(v) => vals.push(v),
                                CellNum::Blank => {}
                                CellNum::Unknown(reason) => {
                                    return Err(ExprError::Unresolved(format!(
                                        "cell {} has no resolvable numeric value: {reason}",
                                        cell_label(col, row)
                                    )));
                                }
                            }
                        }
                    }
                }
                _ => {
                    self.i = save;
                    vals.push(self.parse_expr()?);
                }
            }
            if !self.eat(b',') {
                return Ok(vals);
            }
        }
    }

    fn parse_nested_field(&mut self) -> ExprResult {
        let rest = std::str::from_utf8(&self.s[self.i..])
            .map_err(|_| ExprError::Invalid("a field marker is not valid UTF-8".into()))?;
        let Some(len) = field_marker_len(rest) else {
            return Err(ExprError::Invalid(
                "a field marker is missing its closing '%>'".into(),
            ));
        };
        let inner = rest[2..len - 2].trim();
        self.i += len;
        if let Some(n) = inner.strip_prefix("\\_FldIdx ") {
            let n: usize = n.trim().parse().map_err(|_| {
                ExprError::Invalid(format!(
                    "field marker has a non-numeric child index {:?}",
                    n.trim()
                ))
            })?;
            if !self.ctx.nested.is_empty() {
                let Some(child) = self.ctx.nested.get(n) else {
                    return Err(ExprError::Unresolved(format!(
                        "nested child field index {n} is not present in this AcExpr field's \
                         modeled child fields"
                    )));
                };
                let (_, outcome) = super::evaluate_field_child_tree(
                    child,
                    self.metadata,
                    self.now_julian,
                    self.source,
                    self.ctx.in_table,
                    self.ctx.cell,
                    self.ctx.tables,
                    self.depth + 1,
                );
                return match outcome {
                    FieldEvalOutcome::Evaluated(text) => {
                        number_in_text(&text).map(Num::Real).ok_or_else(|| {
                            ExprError::Invalid(format!(
                                "nested child field {n}'s value {text:?} contains no number"
                            ))
                        })
                    }
                    FieldEvalOutcome::Unsupported(reason)
                    | FieldEvalOutcome::NotEvaluated(reason) => Err(ExprError::Unresolved(
                        format!("the nested child field {n} could not be evaluated: {reason}"),
                    )),
                };
            }
            if self.ctx.self_index == Some(n) {
                return Err(ExprError::Unresolved(format!(
                    "the formula references its own field at %<\\_FldIdx {n}>%"
                )));
            }
            let Some(value) = self.ctx.children.get(n) else {
                return Err(ExprError::Unresolved(format!(
                    "child field index {n} is not present in this field row"
                )));
            };
            let Some(text) = value else {
                return Err(ExprError::Unresolved(format!(
                    "child field {n} has no evaluated value"
                )));
            };
            return number_in_text(text).map(Num::Real).ok_or_else(|| {
                ExprError::Invalid(format!(
                    "child field {n}'s value {text:?} contains no number"
                ))
            });
        }
        if !inner.starts_with('\\') {
            return Err(ExprError::Invalid(format!(
                "the field marker content {inner:?} is not a field code starting with '\\'"
            )));
        }
        if self.depth >= MAX_INLINE_FIELD_DEPTH {
            return Err(ExprError::Invalid(
                "inline fields are nested more than 8 levels deep in this AcExpr formula".into(),
            ));
        }
        let nested = AcExprContext {
            children: &[],
            self_index: None,
            in_table: self.ctx.in_table,
            cell: self.ctx.cell,
            nested: &[],
            object_refs: self.ctx.object_refs,
            tables: self.ctx.tables,
        };
        match super::evaluate_field_code_inner(
            inner,
            self.metadata,
            self.now_julian,
            self.source,
            &nested,
            self.depth + 1,
        ) {
            FieldEvalOutcome::Evaluated(text) => {
                number_in_text(&text).map(Num::Real).ok_or_else(|| {
                    ExprError::Invalid(format!(
                        "the inline field value {text:?} contains no number"
                    ))
                })
            }
            FieldEvalOutcome::Unsupported(reason) | FieldEvalOutcome::NotEvaluated(reason) => {
                Err(ExprError::Unresolved(format!(
                    "the inline field {inner:?} could not be evaluated: {reason}"
                )))
            }
        }
    }
}

fn apply_func(name: &str, vals: &[Num], table: bool) -> ExprResult {
    let xs: Vec<f64> = vals.iter().map(|v| v.real()).collect();
    let one = || -> Result<f64, ExprError> {
        match xs.as_slice() {
            [x] => Ok(*x),
            _ => Err(ExprError::Invalid(format!(
                "function '{name}' expects exactly one argument, got {}",
                xs.len()
            ))),
        }
    };
    let r = match name {
        "sum" if table => {
            if vals.iter().all(|v| matches!(v, Num::Int(_))) {
                let total = vals.iter().map(|v| v.real() as i64).sum();
                return int_checked(Some(total));
            }
            xs.iter().sum()
        }
        "average" | "mean" if table && !xs.is_empty() => xs.iter().sum::<f64>() / xs.len() as f64,
        "count" if table => return Ok(Num::Int(xs.len() as i64)),
        "min" if table => xs
            .iter()
            .copied()
            .reduce(f64::min)
            .ok_or_else(|| ExprError::Invalid("function 'min' needs a value".into()))?,
        "max" if table => xs
            .iter()
            .copied()
            .reduce(f64::max)
            .ok_or_else(|| ExprError::Invalid("function 'max' needs a value".into()))?,
        "product" if table => xs.iter().product(),
        "abs" => one()?.abs(),
        "sqrt" => {
            let x = one()?;
            if x < 0.0 {
                return Err(ExprError::Invalid(
                    "function 'sqrt' needs a non-negative argument".into(),
                ));
            }
            x.sqrt()
        }
        "round" => {
            let x = one()?;
            return int_checked(Some(x.round() as i64));
        }
        "sum" | "average" | "mean" | "count" | "min" | "max" | "product" => {
            return Err(ExprError::Invalid(format!(
                "function '{name}' is only available in a table-cell AcExpr formula; this \
                 formula has no host table"
            )));
        }
        _ => {
            return Err(ExprError::Invalid(format!(
                "function '{name}' is not in the supported AcExpr subset (abs, sqrt, round; \
                 sum, average, mean, count, min, max, product in a table cell)"
            )));
        }
    };
    Ok(Num::Real(r))
}

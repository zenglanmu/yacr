//! On-demand field evaluation for `UPDATEFIELD`.
//!
//! Only the supported acadrust subset is evaluated:
//!
//! * `AcVar Date` (the current time from the host clock);
//! * `AcVar` document-summary properties: `Title`, `Author`, `Subject`,
//!   `Keywords`, `Comments` (and `CustomDP.<name>` from the document's custom
//!   properties);
//! * `AcVar AnnotationScale` — the annotation-scale name of the hosting
//!   viewport, else the drawing's active annotation scale (`CANNOSCALE`);
//! * `\AcObjProp Object(...).AnnotationScale` — acadrust 0.7.0's object
//!   property of a layout viewport: the name of the `AcDbScale` object the
//!   viewport's `ASDK_XREC_ANNOTATION_SCALE_INFO` XRecord names (see
//!   [`evaluate_field_code_in_document`] for the parsed-document path).
//! * `AcExpr` — acadrust 0.7.0's numeric field formula, through the bounded
//!   subset of the `field_expr` helper: numbers, `pi`, `+ - * / ^` with
//!   unary signs and parentheses, `abs`/`sqrt`/`round`, nested
//!   `%<\_FldIdx N>%`/inline field operands (a formula's modeled nested child
//!   fields — its own operand fields — are evaluated recursively through the
//!   same path, bounded to 8 levels; a flat row falls back to the supplied
//!   child slots), and — in a table-cell formula
//!   only — A1-style cell references/ranges with `sum`, `average`/`mean`,
//!   `count`, `min`, `max` and `product`. The caller supplies the row's
//!   evaluated child values and an optional table cell resolver through
//!   [`AcExprContext`]; without them a cell reference is `NotEvaluated` and a
//!   table-only function is `Unsupported`. A `table(%<\_ObjIdx n>%)` operand
//!   resolves through `AcExprContext::object_refs` and the supplied
//!   `AcExprTableSource` (the target TABLE's cells, recursively); without
//!   them it is a named unresolved source. The upstream grammar has no string
//!   literals, comparisons or concatenation, so none are invented here.
//! * `AcDiesel` — acadrust 0.7.0's private DIESEL macro language, reimplemented
//!   in the `diesel` module with the same tokenisation, macro set and output
//!   rules (arithmetic/comparison/logic, `if`/`nth`/`index`, `getvar`,
//!   `getenv`, `eval`, string helpers, `fix`/`rtos`/`angtos`/`edtime`/`time`,
//!   nested `$(...)`, unknown-function argument concatenation). `getvar` is
//!   mapped onto the document metadata (`Title`/`Author`/`Subject`/`Keywords`/
//!   `Comments`/`CustomDP.<name>`), the supplied clock (`date`/`cdate`), the
//!   document annotation scale (`cannoscale`) and — in the parsed-document
//!   entry — the header dates (`tdcreate`/`tducreate`/`tdupdate`/`tduupdate`);
//!   any other variable is `NotEvaluated` by name. Explicit length, output,
//!   nesting-depth, argument-count, precision and macro-budget bounds are
//!   `Unsupported`; malformed expressions and non-finite arithmetic are
//!   `Unsupported` too. See `diesel` for the full table and the one deliberate
//!   deviation from upstream (`$(nth, …)` propagates a failing argument).
//!
//! Everything else — `AcSm`, `AcCount`, other `AcObjProp`
//! properties, the file-time/plot fields, layout plot settings and any other
//! `AcVar` name — is reported as [`FieldEvalOutcome::Unsupported`] so the
//! caller keeps the cached display text and emits a stable diagnostic instead
//! of writing `####` or a fabricated value. A supported field whose source is
//! absent from the caller's context (`AnnotationScale` without a viewport or
//! document scale, an `AcExpr` cell reference without a host table, a missing
//! child field) is [`FieldEvalOutcome::NotEvaluated`], never a guessed value.
//! The caller supplies the clock as a Julian date; this module never reads the
//! system clock itself, so tests are deterministic.
//!
//! The inline `%<\_FldIdx N>%` markers of a `_text` container template are
//! resolved against the FIELD object's child list order (not handle order),
//! matching acadrust 0.7.0's `child_fields`/`fill_template`; see
//! [`fill_field_template`].

use cad_db::DocumentMetadata;
use cad_domain::FieldChild;

#[path = "diesel.rs"]
mod diesel;
#[path = "field_expr.rs"]
mod field_expr;
#[path = "field_table_ref.rs"]
mod field_table_ref;

pub use field_expr::{evaluate_ac_expr, AcExprCell, AcExprContext, AcExprFailure, AcExprValue};
pub(crate) use field_table_ref::PendingFieldObjectRefs;
pub use field_table_ref::{
    apply_object_refs, is_formula_cell_row, object_index_markers, object_ref_target,
    table_object_indices, AcExprTableSource, FieldTableEngine,
};

/// The result of evaluating one field code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldEvalOutcome {
    /// The evaluated display text (unescaped; the host template escapes it for
    /// MTEXT).
    Evaluated(String),
    /// The code is outside the supported subset, with a stable reason.
    Unsupported(String),
    /// The code is inside the supported subset, but the source it reads is not
    /// available in this context (for example an `AnnotationScale` field with
    /// no viewport or document annotation scale). The caller keeps the cached
    /// display text; no value is guessed.
    NotEvaluated(String),
}

/// The out-of-document source an `AnnotationScale` field reads.
///
/// acadrust 0.7.0 evaluates `AnnotationScale` as the `AcObjProp` property of a
/// layout viewport: the name of the `Scale` object the viewport's
/// `ASDK_XREC_ANNOTATION_SCALE_INFO` XRecord points at. This connector keeps
/// the source explicit instead of inventing one:
///
/// * [`Self::viewport_annotation_scale`] is the scale attached to the viewport
///   the field names — the upstream object-property value;
/// * [`Self::document_annotation_scale`] is the drawing's active annotation
///   scale (`CANNOSCALE`), the source of the document-level
///   `\AcVar AnnotationScale` product form.
///
/// `None` (or a blank name) means "no source", which yields
/// [`FieldEvalOutcome::NotEvaluated`] for a supported `AnnotationScale` field.
#[derive(Debug, Clone, Copy, Default)]
pub struct FieldEvalSource<'a> {
    /// The layout viewport's annotation scale name, when the caller knows it.
    pub viewport_annotation_scale: Option<&'a str>,
    /// The drawing's active annotation scale (`CANNOSCALE`) name, when set.
    pub document_annotation_scale: Option<&'a str>,
}

/// Convert Unix seconds to the astronomical Julian date acadrust's field
/// engine uses (`2001-12-13T08:16:48Z` is JD `2452257.345`).
pub fn julian_from_unix_seconds(seconds: f64) -> f64 {
    seconds / 86_400.0 + 2_440_587.5
}

struct HostContext<'a> {
    now_julian: f64,
    /// Answer to the upstream `AcVar` fallback's host query for the
    /// `AnnotationScale` name (the product gate opens that name only).
    annotation_scale: Option<&'a str>,
}

impl acadrust::fields::FieldContext for HostContext<'_> {
    fn now_julian(&self) -> f64 {
        self.now_julian
    }

    fn getvar(&self, name: &str) -> Option<String> {
        if name.eq_ignore_ascii_case("AnnotationScale") {
            self.annotation_scale.map(str::to_string)
        } else {
            None
        }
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

fn evaluator_of(code: &str) -> &str {
    code.trim_start_matches('\\')
        .split_whitespace()
        .next()
        .unwrap_or("")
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

/// The property name of an `AcObjProp` code, parsed the way acadrust's
/// `objprop_parts` does (the word after `).`, before a space or `\f`).
fn objprop_name(code: &str) -> Option<&str> {
    code.split(").")
        .nth(1)?
        .split([' ', '\\'])
        .next()
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// The `\f "..."` tail of a field code, so the rewritten evaluation keeps the
/// field's own format.
fn format_suffix(code: &str) -> String {
    code.split_once("\\f ")
        .map(|(_, rest)| format!(" \\f {rest}"))
        .unwrap_or_default()
}

fn is_supported_acvar(name: &str, metadata: &DocumentMetadata) -> bool {
    match name {
        "Date" | "Title" | "Author" | "Subject" | "Keywords" | "Comments" | "AnnotationScale" => {
            true
        }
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

/// The upstream evaluator's result, mapped onto the product outcomes.
fn finish(result: Option<String>, code: &str) -> FieldEvalOutcome {
    match result {
        Some(shown) => FieldEvalOutcome::Evaluated(shown),
        None => FieldEvalOutcome::Unsupported(format!(
            "acadrust could not evaluate the field code {code:?} in the supported subset with \
             the supplied document metadata, annotation scale and clock"
        )),
    }
}

fn document_from_metadata(metadata: &DocumentMetadata) -> acadrust::CadDocument {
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
    doc
}

fn nonblank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

/// Map a bounded `AcExpr` result onto the product outcomes: a malformed
/// expression or unsupported operator/function/format is `Unsupported`, an
/// input this context cannot resolve (cell without a host table, missing or
/// self-referential child) is `NotEvaluated`. Neither writes a fabricated
/// value; the caller keeps the cached display text.
fn finish_ac_expr(result: Result<AcExprValue, AcExprFailure>, code: &str) -> FieldEvalOutcome {
    match result {
        Ok(value) => FieldEvalOutcome::Evaluated(value.display),
        Err(AcExprFailure::Invalid(reason)) => FieldEvalOutcome::Unsupported(format!(
            "AcExpr field code {code:?} is outside the supported UPDATEFIELD subset or invalid: \
             {reason}"
        )),
        Err(AcExprFailure::Unresolved(reason)) => FieldEvalOutcome::NotEvaluated(format!(
            "AcExpr field code {code:?} needs a value source this context does not provide: \
             {reason}"
        )),
    }
}

/// The deepest nested child-field recursion `UPDATEFIELD` evaluates below one
/// `AcExpr` formula (an operand field, its own operand, …). Import stores up to
/// `cad_domain::MAX_FIELD_NESTING_DEPTH` levels, but evaluation is bounded
/// more tightly; a deeper tree is refused by name instead of recursing.
const MAX_NESTED_FIELD_EVAL_DEPTH: u8 = 8;

/// Evaluate one nested child field tree — an `AcExpr` formula's operand field
/// and its own nested children — through the same shared evaluator, bounded to
/// [`MAX_NESTED_FIELD_EVAL_DEPTH`] levels.
///
/// The returned child carries refreshed cached displays where an evaluation
/// succeeded; a failed child keeps its imported cache. An `AcExpr` child is
/// evaluated with its own nested children's evaluated displays as its
/// `%<\_FldIdx N>%` slots; any other evaluator runs through the ordinary
/// supported subset. `in_table` and `cell` are forwarded so a nested operand
/// of a table-cell formula still reads the host table's cells. The caller
/// keeps the old cached text for any non-`Evaluated` outcome.
pub fn evaluate_field_child_tree(
    child: &FieldChild,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    in_table: bool,
    cell: Option<&dyn Fn(usize, usize) -> AcExprCell>,
    tables: Option<&dyn AcExprTableSource>,
    level: u8,
) -> (FieldChild, FieldEvalOutcome) {
    if level > MAX_NESTED_FIELD_EVAL_DEPTH {
        return (
            child.clone(),
            FieldEvalOutcome::NotEvaluated(format!(
                "nested child field recursion reached level {level}, beyond the \
                 {MAX_NESTED_FIELD_EVAL_DEPTH}-level evaluation bound (evaluator '{}')",
                child.evaluator
            )),
        );
    }
    let mut updated = child.clone();
    let mut updated_children = Vec::with_capacity(child.children.len());
    let mut values: Vec<Option<String>> = Vec::with_capacity(child.children.len());
    let mut first_failure: Option<String> = None;
    for grand in &child.children {
        let (grand_updated, outcome) = evaluate_field_child_tree(
            grand,
            metadata,
            now_julian,
            source,
            in_table,
            cell,
            tables,
            level + 1,
        );
        match &outcome {
            FieldEvalOutcome::Evaluated(text) => values.push(Some(text.clone())),
            FieldEvalOutcome::Unsupported(reason) | FieldEvalOutcome::NotEvaluated(reason) => {
                if first_failure.is_none() {
                    first_failure = Some(format!(
                        "nested child field '{}' could not be evaluated: {reason}",
                        grand.evaluator
                    ));
                }
                values.push(None);
            }
        }
        updated_children.push(grand_updated);
    }
    updated.children = updated_children;
    let outcome = if child.evaluator == "AcExpr" {
        let context = AcExprContext {
            children: &values,
            self_index: None,
            in_table,
            cell,
            nested: &[],
            object_refs: &child.object_refs,
            tables,
        };
        evaluate_field_code_inner(&child.code, metadata, now_julian, source, &context, level)
    } else {
        evaluate_field_code_inner(
            &child.code,
            metadata,
            now_julian,
            source,
            &AcExprContext::empty(),
            level,
        )
    };
    let outcome = match outcome {
        FieldEvalOutcome::NotEvaluated(reason) => match first_failure {
            Some(failure) => FieldEvalOutcome::NotEvaluated(format!("{reason}; {failure}")),
            None => FieldEvalOutcome::NotEvaluated(reason),
        },
        other => other,
    };
    if let FieldEvalOutcome::Evaluated(text) = &outcome {
        updated.display = text.clone();
    }
    (updated, outcome)
}

/// The document metadata view of a parsed acadrust document, so an `AcExpr`
/// inline nested `\AcVar` operand reads the same summary properties.
fn metadata_from_document(doc: &acadrust::CadDocument) -> DocumentMetadata {
    let summary = &doc.summary_info;
    let mut metadata = DocumentMetadata::default();
    metadata.title = Some(summary.title.clone());
    metadata.author = Some(summary.author.clone());
    metadata.subject = Some(summary.subject.clone());
    metadata.keywords = Some(summary.keywords.clone());
    metadata.comments = Some(summary.comments.clone());
    metadata.custom = summary.custom_properties.iter().cloned().collect();
    metadata
}

/// `\AcObjProp Object(...).AnnotationScale` needs the viewport's own scale.
/// Upstream reads it from the viewport's XRecord → `Scale` object; without the
/// parsed document the connector can only use an explicitly supplied viewport
/// scale, never the document's `CANNOSCALE` (an object property is not the
/// document variable).
fn evaluate_annotation_object_property(
    trimmed: &str,
    source: &FieldEvalSource<'_>,
    now_julian: f64,
) -> FieldEvalOutcome {
    let Some(property) = objprop_name(trimmed) else {
        return FieldEvalOutcome::Unsupported(
            "object property field has no parsable property name; only a viewport's \
             AnnotationScale is supported"
                .into(),
        );
    };
    if property != "AnnotationScale" {
        return FieldEvalOutcome::Unsupported(format!(
            "object property field '{property}' is outside the supported UPDATEFIELD subset \
             (only a viewport's AnnotationScale is supported)"
        ));
    }
    let Some(name) = nonblank(source.viewport_annotation_scale) else {
        return FieldEvalOutcome::NotEvaluated(
            "AnnotationScale is a layout-viewport property and no viewport annotation scale \
             source is available in this context (the document's CANNOSCALE is not a viewport \
             property)"
                .into(),
        );
    };
    // Build the smallest upstream shape that holds one viewport with `name`
    // attached as its scale, and let acadrust read the property itself.
    let mut doc = acadrust::CadDocument::new();
    let viewport = match doc.add_entity(acadrust::EntityType::Viewport(Box::new(
        acadrust::entities::Viewport::new(),
    ))) {
        Ok(handle) => handle,
        Err(_) => {
            return FieldEvalOutcome::Unsupported(
                "could not build the synthetic viewport for the AnnotationScale property".into(),
            )
        }
    };
    let scale_handle = doc.allocate_handle();
    let mut record = acadrust::objects::Scale::new(name, 1.0, 100.0);
    record.handle = scale_handle;
    doc.objects
        .insert(scale_handle, acadrust::objects::ObjectType::Scale(record));
    doc.set_viewport_annotation_scale(viewport, scale_handle);
    let code = format!(
        "\\AcObjProp Object(%<\\_ObjIdx 0>%).AnnotationScale{}",
        format_suffix(trimmed)
    );
    let context = HostContext {
        now_julian,
        annotation_scale: None,
    };
    finish(
        acadrust::fields::evaluate_code(&doc, &code, &[viewport], None, &context),
        trimmed,
    )
}

/// Evaluate one field code against the document metadata, the supplied Julian
/// date, the annotation-scale source and the row/table inputs of an `AcExpr`
/// formula.
pub fn evaluate_field_code_with_context(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    expr: &AcExprContext<'_>,
) -> FieldEvalOutcome {
    evaluate_field_code_inner(code, metadata, now_julian, source, expr, 0)
}

/// The recursive entry point: `nested_depth` bounds `AcExpr` inline nested
/// field codes (upstream's bound is 8) and every public entry starts at 0.
pub(super) fn evaluate_field_code_inner(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    expr: &AcExprContext<'_>,
    nested_depth: u8,
) -> FieldEvalOutcome {
    let trimmed = normalized_code(code);
    if trimmed.is_empty() {
        return FieldEvalOutcome::Unsupported("the field code is empty".into());
    }
    let evaluator = evaluator_of(trimmed);
    if evaluator.starts_with("AcObjProp") {
        return evaluate_annotation_object_property(trimmed, source, now_julian);
    }
    if evaluator == "AcExpr" {
        return finish_ac_expr(
            field_expr::evaluate_ac_expr_at(
                trimmed,
                metadata,
                now_julian,
                source,
                expr,
                nested_depth,
            ),
            trimmed,
        );
    }
    if evaluator == "AcDiesel" {
        return diesel::evaluate_field_diesel(trimmed, metadata, now_julian, source);
    }
    if !evaluator.starts_with("AcVar") {
        return FieldEvalOutcome::Unsupported(format!(
            "evaluator '{evaluator}' is not in the supported UPDATEFIELD subset (AcVar Date, \
             Document summary, AnnotationScale, viewport AnnotationScale, the bounded AcExpr \
             numeric formula subset and the bounded AcDiesel macro subset only)"
        ));
    }
    let name = acvar_name(trimmed);
    if !is_supported_acvar(name, metadata) {
        return FieldEvalOutcome::Unsupported(format!(
            "AcVar field '{name}' is not in the supported UPDATEFIELD subset (Date, Document \
             summary and AnnotationScale only)"
        ));
    }
    if name == "AnnotationScale" {
        let Some(scale) = nonblank(source.viewport_annotation_scale)
            .or_else(|| nonblank(source.document_annotation_scale))
        else {
            return FieldEvalOutcome::NotEvaluated(
                "AcVar AnnotationScale has no layout-viewport or document (CANNOSCALE) \
                 annotation scale source in this context"
                    .into(),
            );
        };
        // Upstream's generic AcVar fallback asks the host context for an
        // unknown variable name; the fresh document carries no custom property
        // that could shadow the scale name.
        let mut doc = acadrust::CadDocument::new();
        doc.summary_info.custom_properties.clear();
        let context = HostContext {
            now_julian,
            annotation_scale: Some(scale),
        };
        return finish(
            acadrust::fields::evaluate_code(&doc, trimmed, &[], None, &context),
            trimmed,
        );
    }
    let doc = document_from_metadata(metadata);
    let context = HostContext {
        now_julian,
        annotation_scale: None,
    };
    finish(
        acadrust::fields::evaluate_code(&doc, trimmed, &[], None, &context),
        trimmed,
    )
}

/// Evaluate one field code against the document metadata, the supplied Julian
/// date and the explicitly supplied annotation-scale source. An `AcExpr` code
/// is evaluated without row or table inputs: its arithmetic/functions work, a
/// nested `%<\_FldIdx N>%` or cell reference is `NotEvaluated`.
pub fn evaluate_field_code_with_source(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
) -> FieldEvalOutcome {
    evaluate_field_code_with_context(code, metadata, now_julian, source, &AcExprContext::empty())
}

/// Evaluate one field code against the supplied metadata and clock, with no
/// annotation-scale source (an `AnnotationScale` field is `NotEvaluated`).
pub fn evaluate_field_code(
    code: &str,
    metadata: &DocumentMetadata,
    now_julian: f64,
) -> FieldEvalOutcome {
    evaluate_field_code_with_source(code, metadata, now_julian, &FieldEvalSource::default())
}

/// Evaluate one field code against a parsed acadrust document.
///
/// This is the path that can resolve the real upstream viewport
/// `AnnotationScale` property: the code names a viewport through
/// `%<\_ObjIdx k>%` (with `objects` holding the field's referenced object
/// handles) or `%<\_ObjId n>%`, and acadrust reads the viewport's
/// `ASDK_XREC_ANNOTATION_SCALE_INFO` XRecord → `Scale` object, returning the
/// scale's name. A viewport with no scale attached, a referenced object that is
/// not a viewport, or a missing scale object yields
/// [`FieldEvalOutcome::NotEvaluated`]. `\AcVar AnnotationScale` reads the
/// document's active annotation scale (`header.current_annotation_scale`).
/// An `AcExpr` code is evaluated by the same bounded numeric subset with the
/// document's summary metadata; this entry point carries no row children and
/// no table cell resolver, so a `%<\_FldIdx N>%` operand or an A1 cell
/// reference is `NotEvaluated` here (the `UPDATEFIELD` path supplies both
/// through [`AcExprContext`]). An `AcDiesel` code is evaluated by the bounded
/// DIESEL subset against `summary_info` and this document's header dates;
/// `cannoscale` reads `header.current_annotation_scale`.
///
/// The gate is the same product subset as [`evaluate_field_code_with_source`]:
/// other `AcObjProp` properties and other evaluators stay `Unsupported`.
pub fn evaluate_field_code_in_document(
    doc: &acadrust::CadDocument,
    code: &str,
    objects: &[acadrust::Handle],
    now_julian: f64,
) -> FieldEvalOutcome {
    let trimmed = normalized_code(code);
    if trimmed.is_empty() {
        return FieldEvalOutcome::Unsupported("the field code is empty".into());
    }
    let evaluator = evaluator_of(trimmed);
    if evaluator.starts_with("AcObjProp") {
        if objprop_name(trimmed) != Some("AnnotationScale") {
            return FieldEvalOutcome::Unsupported(format!(
                "object property field '{}' is outside the supported UPDATEFIELD subset (only \
                 a viewport's AnnotationScale is supported)",
                objprop_name(trimmed).unwrap_or("<none>")
            ));
        }
        let context = HostContext {
            now_julian,
            annotation_scale: None,
        };
        return match acadrust::fields::evaluate_code(doc, trimmed, objects, None, &context) {
            Some(shown) => FieldEvalOutcome::Evaluated(shown),
            None => FieldEvalOutcome::NotEvaluated(
                "acadrust resolved no AnnotationScale for the referenced object (not a \
                 layout viewport, no scale attached, or the scale object is missing)"
                    .into(),
            ),
        };
    }
    if evaluator == "AcExpr" {
        let metadata = metadata_from_document(doc);
        let source = FieldEvalSource::default();
        let expr = AcExprContext::empty();
        return finish_ac_expr(
            field_expr::evaluate_ac_expr_at(trimmed, &metadata, now_julian, &source, &expr, 0),
            trimmed,
        );
    }
    if evaluator == "AcDiesel" {
        return diesel::evaluate_field_diesel_in_document(doc, trimmed, now_julian);
    }
    if !evaluator.starts_with("AcVar") {
        return FieldEvalOutcome::Unsupported(format!(
            "evaluator '{evaluator}' is not in the supported UPDATEFIELD subset (AcVar Date, \
             Document summary, AnnotationScale, viewport AnnotationScale, the bounded AcExpr \
             numeric formula subset and the bounded AcDiesel macro subset only)"
        ));
    }
    let name = acvar_name(trimmed);
    let custom: Vec<&str> = doc
        .summary_info
        .custom_properties
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    let supported = match name {
        "Date" | "Title" | "Author" | "Subject" | "Keywords" | "Comments" | "AnnotationScale" => {
            true
        }
        _ => {
            let lowered = name.to_ascii_lowercase();
            lowered
                .strip_prefix("customdp.")
                .is_some_and(|property| custom.iter().any(|key| key.eq_ignore_ascii_case(property)))
        }
    };
    if !supported {
        return FieldEvalOutcome::Unsupported(format!(
            "AcVar field '{name}' is not in the supported UPDATEFIELD subset (Date, Document \
             summary and AnnotationScale only)"
        ));
    }
    let scale = nonblank(Some(doc.header.current_annotation_scale.as_str()));
    let context = HostContext {
        now_julian,
        annotation_scale: scale,
    };
    if name == "AnnotationScale" {
        let Some(scale) = scale else {
            return FieldEvalOutcome::NotEvaluated(
                "AcVar AnnotationScale has no document (CANNOSCALE) annotation scale in this \
                 document header"
                    .into(),
            );
        };
        // A custom property named AnnotationScale must not shadow CANNOSCALE.
        let mut fresh = acadrust::CadDocument::new();
        fresh.summary_info.custom_properties.clear();
        let context = HostContext {
            now_julian,
            annotation_scale: Some(scale),
        };
        return finish(
            acadrust::fields::evaluate_code(&fresh, trimmed, objects, None, &context),
            trimmed,
        );
    }
    finish(
        acadrust::fields::evaluate_code(doc, trimmed, objects, None, &context),
        trimmed,
    )
}

/// Substitute each `%<\_FldIdx N>%` marker of a field code/template with the
/// Nth child's output, exactly as acadrust 0.7.0's `fill_template` does.
///
/// The child order is the FIELD object's child list order (index `N`), not the
/// children's handle order; a template may repeat a marker and MTEXT hosts
/// escape backslashes in the substituted text. `None` means the template is
/// malformed for this child list (a truncated marker, a non-numeric or
/// out-of-range index, or a missing child) — nothing is guessed.
pub fn fill_field_template(template: &str, children: &[String], mtext: bool) -> Option<String> {
    let mut out = String::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once("%<\\_FldIdx ") {
        out.push_str(before);
        let (index, next) = after.split_once(">%")?;
        let index: usize = index.trim().parse().ok()?;
        let value = children.get(index)?;
        if mtext {
            out.push_str(&value.replace('\\', "\\\\"));
        } else {
            out.push_str(value);
        }
        rest = next;
    }
    out.push_str(rest);
    Some(out)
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
        // AcDiesel is evaluated now; `ctab` has no layout source in a metadata
        // context, so the named outcome is NotEvaluated (never a guessed tab).
        assert!(matches!(
            evaluate_field_code("\\AcDiesel $(getvar,ctab)", &metadata(), 0.0),
            FieldEvalOutcome::NotEvaluated(reason) if reason.contains("ctab")
        ));
        assert!(matches!(
            evaluate_field_code("\\AcVar Login", &metadata(), 0.0),
            FieldEvalOutcome::Unsupported(_)
        ));
        assert!(matches!(
            evaluate_field_code("\\AcObjProp Object(%<\\_ObjIdx 0>%).Area", &metadata(), 0.0),
            FieldEvalOutcome::Unsupported(_)
        ));
    }

    #[test]
    fn annotation_scale_acvar_reads_the_supplied_viewport_or_document_scale() {
        let metadata = metadata();
        let viewport_and_document = FieldEvalSource {
            viewport_annotation_scale: Some("1:100"),
            document_annotation_scale: Some("1:50"),
        };
        assert_eq!(
            evaluate_field_code_with_source(
                "\\AcVar AnnotationScale",
                &metadata,
                0.0,
                &viewport_and_document
            ),
            FieldEvalOutcome::Evaluated("1:100".into()),
            "the layout viewport's scale wins over the document CANNOSCALE"
        );
        let document_only = FieldEvalSource {
            viewport_annotation_scale: None,
            document_annotation_scale: Some("1:50"),
        };
        assert_eq!(
            evaluate_field_code_with_source(
                "\\AcVar AnnotationScale",
                &metadata,
                0.0,
                &document_only
            ),
            FieldEvalOutcome::Evaluated("1:50".into())
        );
        assert_eq!(
            evaluate_field_code_with_source(
                "\\AcVar.16.2 AnnotationScale \\f \"%tc1\"",
                &metadata,
                0.0,
                &document_only
            ),
            FieldEvalOutcome::Evaluated("1:50".into()),
            "the versioned evaluator and its format suffix are accepted"
        );
        assert!(matches!(
            evaluate_field_code("\\AcVar AnnotationScale", &metadata, 0.0),
            FieldEvalOutcome::NotEvaluated(reason) if reason.contains("no layout-viewport or document")
        ));
        // A blank name is not a source either.
        let blank = FieldEvalSource {
            viewport_annotation_scale: Some("   "),
            document_annotation_scale: Some(""),
        };
        assert!(matches!(
            evaluate_field_code_with_source("\\AcVar AnnotationScale", &metadata, 0.0, &blank),
            FieldEvalOutcome::NotEvaluated(_)
        ));
    }

    #[test]
    fn annotation_scale_object_property_needs_a_viewport_source() {
        let metadata = metadata();
        let code = "\\AcObjProp Object(%<\\_ObjIdx 0>%).AnnotationScale";
        let viewport = FieldEvalSource {
            viewport_annotation_scale: Some("1:200"),
            document_annotation_scale: Some("1:50"),
        };
        assert_eq!(
            evaluate_field_code_with_source(code, &metadata, 0.0, &viewport),
            FieldEvalOutcome::Evaluated("1:200".into())
        );
        // The document CANNOSCALE is not a viewport property.
        let document_only = FieldEvalSource {
            viewport_annotation_scale: None,
            document_annotation_scale: Some("1:50"),
        };
        assert!(matches!(
            evaluate_field_code_with_source(code, &metadata, 0.0, &document_only),
            FieldEvalOutcome::NotEvaluated(reason) if reason.contains("layout-viewport property")
        ));
        assert!(matches!(
            evaluate_field_code(code, &metadata, 0.0),
            FieldEvalOutcome::NotEvaluated(_)
        ));
    }

    #[test]
    fn document_aware_annotation_scale_reads_the_viewports_scale_object() {
        let mut doc = acadrust::CadDocument::new();
        let viewport = doc
            .add_entity(acadrust::EntityType::Viewport(Box::new(
                acadrust::entities::Viewport::new(),
            )))
            .expect("add a synthetic viewport");
        let code = "\\AcObjProp Object(%<\\_ObjIdx 0>%).AnnotationScale";

        // No scale attached to the viewport: nothing to show, no guess.
        assert!(matches!(
            evaluate_field_code_in_document(&doc, code, &[viewport], 0.0),
            FieldEvalOutcome::NotEvaluated(reason) if reason.contains("resolved no AnnotationScale")
        ));

        let scale = doc.allocate_handle();
        let mut record = acadrust::objects::Scale::new("1:100", 1.0, 100.0);
        record.handle = scale;
        doc.objects
            .insert(scale, acadrust::objects::ObjectType::Scale(record));
        doc.set_viewport_annotation_scale(viewport, scale);
        assert_eq!(
            evaluate_field_code_in_document(&doc, code, &[viewport], 0.0),
            FieldEvalOutcome::Evaluated("1:100".into()),
            "the viewport's XRecord points at the 1:100 Scale object"
        );

        // The referenced handle must be a viewport, not any entity.
        let text = doc
            .add_entity(acadrust::EntityType::Text(acadrust::entities::Text::new()))
            .expect("add a synthetic text");
        assert!(matches!(
            evaluate_field_code_in_document(&doc, code, &[text], 0.0),
            FieldEvalOutcome::NotEvaluated(_)
        ));

        // A document-level `\AcVar AnnotationScale` reads the header CANNOSCALE.
        doc.header.current_annotation_scale = "1:75".into();
        assert_eq!(
            evaluate_field_code_in_document(&doc, "\\AcVar AnnotationScale", &[], 0.0),
            FieldEvalOutcome::Evaluated("1:75".into())
        );
        doc.header.current_annotation_scale.clear();
        assert!(matches!(
            evaluate_field_code_in_document(&doc, "\\AcVar AnnotationScale", &[], 0.0),
            FieldEvalOutcome::NotEvaluated(_)
        ));
    }

    #[test]
    fn inline_fldidx_markers_substitute_children_in_list_order() {
        let template = "%<\\_FldIdx 0>% / DRAWN: %<\\_FldIdx 1>%";
        let children = vec!["1:100".to_string(), "Pump Station".to_string()];
        assert_eq!(
            fill_field_template(template, &children, false).as_deref(),
            Some("1:100 / DRAWN: Pump Station")
        );
        // A child may be repeated; marker order is the template's, index is
        // the FIELD child list's.
        assert_eq!(
            fill_field_template("%<\\_FldIdx 1>% - %<\\_FldIdx 1>%", &children, false).as_deref(),
            Some("Pump Station - Pump Station")
        );
        // MTEXT hosts escape backslashes in the substituted text.
        let path = vec!["C:\\tmp".to_string()];
        assert_eq!(
            fill_field_template("%<\\_FldIdx 0>%", &path, true).as_deref(),
            Some("C:\\\\tmp")
        );
        // Malformed markers are refused, never partially guessed.
        assert_eq!(
            fill_field_template("%<\\_FldIdx 2>%", &children, false),
            None
        );
        assert_eq!(
            fill_field_template("%<\\_FldIdx x>%", &children, false),
            None
        );
        assert_eq!(fill_field_template("%<\\_FldIdx 0", &children, false), None);
        assert_eq!(fill_field_template("%<\\_FldIdx 0>%", &[], false), None);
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
            ("HH:mm:ss", "20:16:48"),
            ("yyyy-MM-dd HH:mm:ss", "2001-12-13 20:16:48"),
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

//! `AcDiesel` field evaluation contract (Round 60).
//!
//! The expectations are hand-written from acadrust 0.7.0's private
//! `fields::diesel_eval` / `diesel_macro` / `getvar` / `rtos` / `angtos` /
//! `edtime` implementation (see the connector's `diesel` module), not copied
//! from AutoCAD. The clock is a fixed Julian date, `2_452_257.345` =
//! `2001-12-13T08:16:48Z` (Thursday).

use super::*;
use crate::field_eval::{
    evaluate_field_child_tree, evaluate_field_code, evaluate_field_code_in_document,
    evaluate_field_code_with_context, evaluate_field_code_with_source, AcExprContext,
    FieldEvalOutcome, FieldEvalSource,
};
use cad_db::DocumentMetadata;
use cad_domain::FieldChild;

const JD: f64 = 2_452_257.345;

fn metadata() -> DocumentMetadata {
    let mut metadata = DocumentMetadata::default();
    metadata.title = Some("Pump Station".into());
    metadata.author = Some("Lin".into());
    metadata.subject = Some("Drainage".into());
    metadata.keywords = Some("pump,station".into());
    metadata.comments = Some("Rev A".into());
    metadata.custom.insert("Project".into(), "P-42".into());
    metadata
}

fn outcome(code: &str) -> FieldEvalOutcome {
    evaluate_field_code(code, &metadata(), JD)
}

fn evaluated(code: &str) -> String {
    match outcome(code) {
        FieldEvalOutcome::Evaluated(text) => text,
        other => panic!("expected Evaluated for {code:?}, got {other:?}"),
    }
}

fn diesel(expression: &str) -> String {
    evaluated(&format!("\\AcDiesel {expression}"))
}

fn unsupported(code: &str) -> String {
    match outcome(code) {
        FieldEvalOutcome::Unsupported(reason) => reason,
        other => panic!("expected Unsupported for {code:?}, got {other:?}"),
    }
}

fn not_evaluated(code: &str) -> String {
    match outcome(code) {
        FieldEvalOutcome::NotEvaluated(reason) => reason,
        other => panic!("expected NotEvaluated for {code:?}, got {other:?}"),
    }
}

#[test]
fn diesel_arithmetic_comparison_and_logic_match_upstream() {
    // `$(+,…)`/`$(*,…)` fold all arguments; `$(-,…)`/`$(/,…)` start from the
    // first; a zero divisor is skipped (upstream keeps the running value).
    for (expression, expected) in [
        ("$(+, 1, 2, 3)", "6"),
        ("$(-, 10, 3, 2)", "5"),
        ("$(*, 2, 3, 4)", "24"),
        ("$(/, 7, 2)", "3.5"),
        ("$(/, 10, 0)", "10"),
        ("$(/, 10, 2, 0)", "5"),
        ("$(+, 0.1, 0.2)", "0.30000000000000004"),
        ("$(/, 1, 3)", "0.3333333333333333"),
        ("$(+, nonnumeric, 2)", "2"),
        ("$(=, 1, 1)", "1"),
        ("$(=, 1, 1.0)", "1"),
        ("$(!=, 1, 2)", "1"),
        ("$(<, 1, 2)", "1"),
        ("$(>, 1, 2)", "0"),
        ("$(<=, 2, 2)", "1"),
        ("$(>=, 1, 2)", "0"),
        ("$(=, abc, abc)", "1"),
        ("$(eq, abc, abc)", "1"),
        ("$(eq, 1, 1.0)", "0"),
        ("$(and, 3, 6)", "2"),
        ("$(or, 1, 2)", "3"),
        ("$(xor, 3, 5)", "6"),
        ("$(and, 1, 0)", "0"),
        ("$(fix, 3.9)", "3"),
        ("$(fix, -3.9)", "-3"),
        ("$(fix, abc)", "0"),
    ] {
        assert_eq!(diesel(expression), expected, "{expression}");
    }
}

#[test]
fn diesel_rtos_angtos_and_edtime_follow_the_upstream_formatters() {
    for (expression, expected) in [
        ("$(rtos, 3.14159, 2, 2)", "3.14"),
        ("$(rtos, 2.5)", "2.5000"),
        ("$(rtos, -2.5, 2, 2)", "-2.50"),
        // A negative value that rounds to zero has no minus sign.
        ("$(rtos, -0.00001, 2, 2)", "0.00"),
        ("$(angtos, 0, 0, 2)", "0.00"),
        ("$(angtos, 0, 1, 0)", "0d"),
        ("$(angtos, 0, 2, 0)", "0g"),
        ("$(angtos, 0, 3, 4)", "0.0000r"),
        ("$(angtos, 0, 4, 0)", "N 90d E"),
        ("$(angtos, 1.5707963267948966, 0, 0)", "90"),
        // One turn minus epsilon rounds to 360 and normalises to 0 degrees.
        ("$(angtos, 6.2831853, 0, 0)", "0"),
        // edtime: MM is minutes, MO is the month, a single H is unpadded.
        ("$(edtime, 2452257.345, YYYY-MO-DD)", "2001-12-13"),
        // A top-level comma always splits macro arguments (upstream), so the
        // picture is only `MON D` here and `YYYY` is ignored as a third argument.
        ("$(edtime, 2452257.345, MON D, YYYY)", "Dec 13"),
        ("$(edtime, 2452257.345, DDDD MON D)", "Thursday Dec 13"),
        ("$(edtime, 2452257.345, DDDD HH:MM:SS)", "Thursday 20:16:48"),
        ("$(edtime, 2452257.345, H:MM)", "20:16"),
        ("$(edtime, 2452257.345, YYYYMMDD)", "20011613"),
        ("$(time)", "1008274608"),
    ] {
        assert_eq!(diesel(expression), expected, "{expression}");
    }
}

#[test]
fn diesel_string_helpers_if_nth_and_index_follow_upstream() {
    for (expression, expected) in [
        ("$(strlen, hello)", "5"),
        ("$(strlen, \"a b\")", "3"),
        ("$(substr, abcdef, 2, 3)", "bcd"),
        ("$(substr, abcdef, 2)", "bcdef"),
        ("$(substr, abc, 0)", "abc"),
        ("$(substr, abc, 5)", ""),
        ("$(substr, abcdef, 2, 100)", "bcdef"),
        ("$(upper, Pump)", "PUMP"),
        ("$(strfill, ab, 3)", "ababab"),
        ("$(strfill, ab, 0)", ""),
        ("$(strfill, ab, -1)", ""),
        ("$(if, 1, yes, no)", "yes"),
        ("$(if, 0, yes, no)", "no"),
        ("$(if, 0, yes)", ""),
        // A non-numeric, non-empty condition is true (upstream rule).
        ("$(if, abc, yes, no)", "yes"),
        ("$(nth, 1, first, second, third)", "second"),
        ("$(nth, 5, only)", ""),
        // Upstream splits macro arguments on every top-level comma, so a
        // comma-separated string cannot be one argument: index 0 is the whole
        // argument, a later index is empty.
        ("$(index, 0, abc)", "abc"),
        ("$(index, 1, abc)", ""),
        // Unknown functions concatenate their evaluated arguments (DIESEL's
        // fallback); upstream 0.7.0 does not define `lower` or `edate`.
        ("$(lower, ABC)", "ABC"),
        ("$(edate, 2452257.345, x)", "2452257.345x"),
        ("$(concat, a, b, c)", "abc"),
    ] {
        assert_eq!(diesel(expression), expected, "{expression}");
    }
}

#[test]
fn diesel_if_and_nth_do_not_evaluate_the_untaken_branch() {
    // `ctab` has no source here; taking the other branch must not touch it.
    assert_eq!(diesel("$(if, 1, taken, $(getvar,ctab))"), "taken");
    assert_eq!(diesel("$(if, 0, $(getvar,ctab), fallback)"), "fallback");
    assert_eq!(diesel("$(nth, 1, first, second, $(getvar,ctab))"), "second");
    // The selected failing argument still propagates its named failure
    // (deliberate deviation from upstream's silent empty string).
    let reason = not_evaluated("\\AcDiesel $(nth, 1, ok, $(getvar,ctab))");
    assert!(reason.contains("ctab"), "{reason}");
}

#[test]
fn diesel_getvar_reads_the_document_metadata_clock_and_annotation_scale() {
    for (expression, expected) in [
        ("$(getvar,title)", "Pump Station"),
        ("$(getvar,Title)", "Pump Station"),
        ("$(getvar, \"author\")", "Lin"),
        ("$(getvar,subject)", "Drainage"),
        ("$(getvar,keywords)", "pump,station"),
        ("$(getvar,comments)", "Rev A"),
        ("$(getvar,customdp.Project)", "P-42"),
        ("$(getvar,CUSTOMDP.project)", "P-42"),
        ("$(getvar,*title)", "Pump Station"),
        ("$(getvar,date)", "2452257.845000"),
        ("$(getvar,cdate)", "20011213.201648"),
        // No environment is exposed: an undefined variable is "" (official).
        ("$(getenv,FOO)", ""),
    ] {
        assert_eq!(diesel(expression), expected, "{expression}");
    }
    let source = FieldEvalSource {
        viewport_annotation_scale: Some("1:100"),
        document_annotation_scale: Some("1:50"),
    };
    assert_eq!(
        evaluate_field_code_with_source(
            "\\AcDiesel $(getvar,cannoscale)",
            &metadata(),
            JD,
            &source
        ),
        FieldEvalOutcome::Evaluated("1:50".into()),
        "DIESEL getvar,cannoscale reads the document CANNOSCALE, not the viewport scale"
    );
    assert!(matches!(
        outcome("\\AcDiesel $(getvar,cannoscale)"),
        FieldEvalOutcome::NotEvaluated(reason) if reason.contains("CANNOSCALE")
    ));
}

#[test]
fn diesel_getvar_names_without_a_source_are_not_evaluated_never_guessed() {
    for (code, needle) in [
        ("\\AcDiesel $(getvar,ctab)", "ctab"),
        ("\\AcDiesel $(getvar,loginname)", "loginname"),
        ("\\AcDiesel $(getvar,thickness)", "thickness"),
        ("\\AcDiesel $(getvar,tdcreate)", "header dates"),
        ("\\AcDiesel $(getvar)", "no value source"),
        ("\\AcDiesel $(getvar,author)", "author"),
    ] {
        let mut only_title = DocumentMetadata::default();
        only_title.title = Some("Only Title".into());
        let result = evaluate_field_code(code, &only_title, JD);
        match result {
            FieldEvalOutcome::NotEvaluated(reason) => {
                assert!(reason.contains(needle), "{code}: {reason}");
            }
            other => panic!("expected NotEvaluated for {code:?}, got {other:?}"),
        }
    }
    // A blank property is no source either (never an empty or "----" guess).
    let mut blank = metadata();
    blank.subject = Some("   ".into());
    assert!(matches!(
        evaluate_field_code("\\AcDiesel $(getvar,subject)", &blank, JD),
        FieldEvalOutcome::NotEvaluated(_)
    ));
    let mut blank_custom = metadata();
    blank_custom.custom.insert("Project".into(), "  ".into());
    assert!(matches!(
        evaluate_field_code("\\AcDiesel $(getvar,customdp.Project)", &blank_custom, JD),
        FieldEvalOutcome::NotEvaluated(_)
    ));
}

#[test]
fn diesel_eval_re_evaluates_its_evaluated_argument_text() {
    // A title that itself looks like DIESEL text is printed literally by
    // getvar; `$(eval, …)` sends the already-evaluated argument through the
    // interpreter again (upstream `eval` rule).
    let mut metadata = metadata();
    metadata.title = Some("$(upper,x)".into());
    assert_eq!(
        evaluate_field_code("\\AcDiesel $(getvar,title)", &metadata, JD),
        FieldEvalOutcome::Evaluated("$(upper,x)".into())
    );
    assert_eq!(
        evaluate_field_code("\\AcDiesel $(eval,$(getvar,title))", &metadata, JD),
        FieldEvalOutcome::Evaluated("X".into())
    );
}

#[test]
fn diesel_nested_macros_evaluate_and_depth_is_bounded() {
    assert_eq!(diesel("$(upper,$(substr,$(getvar,title),1,4))"), "PUMP");
    assert_eq!(
        diesel("$(if,$(eq,$(substr,$(getvar,title),1,4),Pump),yes,no)"),
        "yes"
    );
    // 16 nested macros are accepted; each strlen narrows "abc" → "3" → "1".
    let sixteen = format!("{}abc{}", "$(strlen,".repeat(16), ")".repeat(16));
    assert_eq!(evaluated(&format!("\\AcDiesel {sixteen}")), "1");
    let seventeen = format!("{}abc{}", "$(strlen,".repeat(17), ")".repeat(17));
    let reason = unsupported(&format!("\\AcDiesel {seventeen}"));
    assert!(reason.contains("16-level bound"), "{reason}");
}

#[test]
fn diesel_expression_output_and_argument_bounds_are_named() {
    // Expression length is counted in characters after the `\AcDiesel ` prefix.
    let longest = "x".repeat(255);
    assert_eq!(evaluated(&format!("\\AcDiesel {longest}")), longest);
    let too_long = "x".repeat(256);
    let reason = unsupported(&format!("\\AcDiesel {too_long}"));
    assert!(reason.contains("255-character"), "{reason}");

    // At most 9 arguments (10 parameters with the function name).
    assert_eq!(diesel("$(+,1,2,3,4,5,6,7,8,9)"), "45");
    let reason = unsupported("\\AcDiesel $(+,1,2,3,4,5,6,7,8,9,10)");
    assert!(reason.contains("at most 9"), "{reason}");

    // Output cap.
    assert_eq!(diesel("$(strfill, x, 1024)").len(), 1024);
    let reason = unsupported("\\AcDiesel $(strfill, x, 1025)");
    assert!(reason.contains("1024-character output bound"), "{reason}");

    // Precision cap.
    let reason = unsupported("\\AcDiesel $(rtos, 1, 2, 17)");
    assert!(reason.contains("16-digit bound"), "{reason}");

    // Non-finite arithmetic and formats are refused by name.
    let reason = unsupported("\\AcDiesel $(+, 1e308, 1e308)");
    assert!(reason.contains("non-finite"), "{reason}");
    let reason = unsupported("\\AcDiesel $(rtos, 1e999)");
    assert!(reason.contains("non-finite"), "{reason}");

    // Malformed control-flow arguments.
    let reason = unsupported("\\AcDiesel $(nth, x, a)");
    assert!(reason.contains("non-numeric index"), "{reason}");
    let reason = unsupported("\\AcDiesel $(index, x, a)");
    assert!(reason.contains("non-numeric index"), "{reason}");
    let reason = unsupported("\\AcDiesel $(if)");
    assert!(reason.contains("missing argument"), "{reason}");
}

#[test]
fn diesel_code_prefix_literal_text_quotes_and_unclosed_paren_follow_upstream() {
    // Only the exact `\AcDiesel ` prefix is stripped; the rest of the code is
    // the expression, surrounding double quotes of an argument are stripped.
    assert_eq!(evaluated("\\AcDiesel $(+, 1, 2)"), "3");
    assert_eq!(evaluated("\\AcDiesel  $(+,1,2)"), "3");
    assert_eq!(evaluated("%<\\AcDiesel $(+,1,2)>%"), "3");
    assert_eq!(
        evaluated("\\AcDiesel Station: $(getvar,title)"),
        "Station: Pump Station"
    );
    assert_eq!(evaluated("\\AcDiesel cost $5 (USD)"), "cost $5 (USD)");
    assert_eq!(
        diesel("$(eq, \"a b\", \"a b\")"),
        "1",
        "surrounding quotes are stripped before evaluating an argument"
    );
    // Without the exact prefix the whole code is the expression (upstream
    // `strip_prefix("\\AcDiesel ").unwrap_or(&code)`); the field entry trims
    // the code first, so a bare `\AcDiesel ` never reaches the empty-expression
    // case. An unclosed `$(` runs to the end of the text (upstream scanner).
    assert_eq!(evaluated("\\AcDiesel"), "\\AcDiesel");
    assert_eq!(evaluated("\\AcDiesel $(upper,abc"), "ABC");
}

#[test]
fn document_entry_reads_header_dates_and_the_active_annotation_scale() {
    let mut doc = acadrust::CadDocument::new();
    doc.summary_info.title = "Pump Station".into();
    doc.header.create_date_julian = 2_452_257.0;
    doc.header.update_date_julian = 2_452_258.25;
    doc.header.current_annotation_scale = "1:75".into();
    for (code, expected) in [
        ("\\AcDiesel $(getvar,tdcreate)", "2452257.000000"),
        // tducreate falls back to the local create date when the universal one
        // is zero (upstream `universal_create_or_local`).
        ("\\AcDiesel $(getvar,tducreate)", "2452257.000000"),
        ("\\AcDiesel $(getvar,tdupdate)", "2452258.250000"),
        ("\\AcDiesel $(getvar,tduupdate)", "2452258.250000"),
        ("\\AcDiesel $(getvar,cannoscale)", "1:75"),
        ("\\AcDiesel $(getvar,title)", "Pump Station"),
    ] {
        assert_eq!(
            evaluate_field_code_in_document(&doc, code, &[], JD),
            FieldEvalOutcome::Evaluated(expected.into()),
            "{code}"
        );
    }
    // An empty summary property is no source; an empty CANNOSCALE is none too.
    doc.summary_info.author.clear();
    assert!(matches!(
        evaluate_field_code_in_document(&doc, "\\AcDiesel $(getvar,author)", &[], JD),
        FieldEvalOutcome::NotEvaluated(_)
    ));
    doc.header.current_annotation_scale.clear();
    assert!(matches!(
        evaluate_field_code_in_document(&doc, "\\AcDiesel $(getvar,cannoscale)", &[], JD),
        FieldEvalOutcome::NotEvaluated(_)
    ));
}

fn child(evaluator: &str, code: &str, display: &str) -> FieldChild {
    FieldChild {
        evaluator: evaluator.into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: display.into(),
        children: Vec::new(),
        object_refs: Vec::new(),
    }
}

#[test]
fn nested_diesel_child_fields_evaluate_through_the_shared_path() {
    let nested = vec![child("AcDiesel", "\\AcDiesel $(+, 20, 1)", "old child")];
    let context = AcExprContext {
        children: &[],
        self_index: None,
        in_table: false,
        cell: None,
        nested: &nested,
        object_refs: &[],
        tables: None,
    };
    let outcome = evaluate_field_code_with_context(
        "\\AcExpr (%<\\_FldIdx 0>%+1)",
        &metadata(),
        JD,
        &FieldEvalSource::default(),
        &context,
    );
    assert_eq!(outcome, FieldEvalOutcome::Evaluated("22.000000".into()));
    let (updated, outcome) = evaluate_field_child_tree(
        &nested[0],
        &metadata(),
        JD,
        &FieldEvalSource::default(),
        false,
        None,
        None,
        1,
    );
    assert_eq!(outcome, FieldEvalOutcome::Evaluated("21".into()));
    assert_eq!(updated.display, "21");
}

/// A `FieldContext` mirroring this connector's `getvar` mapping for the
/// differential test: upstream `evaluate_code` delegates `getvar` names it does
/// not answer itself to this host query.
struct UpstreamContext {
    metadata: DocumentMetadata,
    now_julian: f64,
}

impl acadrust::fields::FieldContext for UpstreamContext {
    fn now_julian(&self) -> f64 {
        self.now_julian
    }

    fn getvar(&self, name: &str) -> Option<String> {
        let key = name.trim().trim_start_matches('*').to_ascii_lowercase();
        match key.as_str() {
            "title" => self.metadata.title.clone(),
            "author" => self.metadata.author.clone(),
            "subject" => self.metadata.subject.clone(),
            "keywords" => self.metadata.keywords.clone(),
            "comments" => self.metadata.comments.clone(),
            "cannoscale" => None,
            other => other.strip_prefix("customdp.").and_then(|property| {
                self.metadata
                    .custom
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(property))
                    .map(|(_, value)| value.clone())
            }),
        }
    }
}

/// The shared expression set is evaluated by our bounded evaluator AND by
/// acadrust 0.7.0's public `fields::evaluate_code` (its private `diesel_eval`
/// behind the `AcDiesel` evaluator branch). Equal text on every entry is the
/// differential evidence that the reimplementation matches upstream for the
/// macros/bounds it claims; expectations in the other tests are hand-written
/// from the same upstream source.
#[test]
fn diesel_results_match_upstream_evaluate_code_on_the_shared_expression_set() {
    let doc = acadrust::CadDocument::new();
    let context = UpstreamContext {
        metadata: metadata(),
        now_julian: JD,
    };
    let expressions = [
        "",
        "$(+, 1, 2, 3)",
        "$(-, 10, 3, 2)",
        "$(*, 2, 3, 4)",
        "$(/, 7, 2)",
        "$(/, 10, 0)",
        "$(+, 0.1, 0.2)",
        "$(/, 1, 3)",
        "$(+, nonnumeric, 2)",
        "$(=, 1, 1)",
        "$(=, 1, 1.0)",
        "$(!=, 1, 2)",
        "$(<, 1, 2)",
        "$(>, 1, 2)",
        "$(<=, 2, 2)",
        "$(>=, 1, 2)",
        "$(=, abc, abc)",
        "$(eq, abc, abc)",
        "$(eq, 1, 1.0)",
        "$(eq, \"a b\", \"a b\")",
        "$(and, 3, 6)",
        "$(or, 1, 2)",
        "$(xor, 3, 5)",
        "$(and, 1, 0)",
        "$(fix, 3.9)",
        "$(fix, -3.9)",
        "$(rtos, 3.14159, 2, 2)",
        "$(rtos, 2.5)",
        "$(rtos, -0.00001, 2, 2)",
        "$(angtos, 0, 0, 2)",
        "$(angtos, 0, 1, 0)",
        "$(angtos, 0, 2, 0)",
        "$(angtos, 0, 3, 4)",
        "$(angtos, 0, 4, 0)",
        "$(angtos, 1.5707963267948966, 0, 0)",
        "$(angtos, 6.2831853, 0, 0)",
        "$(edtime, 2452257.345, YYYY-MO-DD)",
        "$(edtime, 2452257.345, MON D, YYYY)",
        "$(edtime, 2452257.345, DDDD HH:MM:SS)",
        "$(edtime, 2452257.345, YYYYMMDD)",
        "$(time)",
        "$(strlen, hello)",
        "$(substr, abcdef, 2, 3)",
        "$(substr, abc, 0)",
        "$(substr, abc, 5)",
        "$(upper, Pump)",
        "$(strfill, ab, 3)",
        "$(strfill, ab, -1)",
        "$(if, 1, yes, no)",
        "$(if, 0, yes, no)",
        "$(if, 0, yes)",
        "$(if, abc, yes, no)",
        "$(if, 1, taken, $(getvar,ctab))",
        "$(nth, 1, first, second, third)",
        "$(nth, 5, only)",
        "$(index, 0, abc)",
        "$(index, 1, abc)",
        "$(lower, ABC)",
        "$(edate, 2452257.345, x)",
        "$(getvar,title)",
        "$(getvar,Title)",
        "$(getvar,*title)",
        "$(getvar,author)",
        "$(getvar,subject)",
        "$(getvar,keywords)",
        "$(getvar,comments)",
        "$(getvar,customdp.Project)",
        "$(getvar,date)",
        "$(getvar,cdate)",
        "$(getenv,FOO)",
        "$(upper,$(substr,$(getvar,title),1,4))",
        "$(if,$(eq,$(substr,$(getvar,title),1,4),Pump),yes,no)",
        "Station: $(getvar,title)",
        "cost $5 (USD)",
        "$(upper,abc",
        "$(eq, \"a b\", \"a b\")",
    ];
    for expression in expressions {
        let code = format!("\\AcDiesel {expression}");
        let upstream = acadrust::fields::evaluate_code(&doc, &code, &[], None, &context)
            .unwrap_or_else(|| panic!("upstream evaluates {expression:?}"));
        assert_eq!(upstream, evaluated(&code), "{expression}");
    }
    // `eval` re-evaluates its already-evaluated argument text; compare with a
    // title that looks like DIESEL text.
    let mut metadata = metadata();
    metadata.title = Some("$(upper,x)".into());
    let context = UpstreamContext {
        metadata,
        now_julian: JD,
    };
    let mut metadata = self::metadata();
    metadata.title = Some("$(upper,x)".into());
    for expression in ["$(getvar,title)", "$(eval,$(getvar,title))"] {
        let code = format!("\\AcDiesel {expression}");
        let upstream = acadrust::fields::evaluate_code(&doc, &code, &[], None, &context)
            .unwrap_or_else(|| panic!("upstream evaluates {expression:?}"));
        let ours = match evaluate_field_code(&code, &metadata, JD) {
            FieldEvalOutcome::Evaluated(text) => text,
            other => panic!("expected Evaluated for {expression:?}, got {other:?}"),
        };
        assert_eq!(upstream, ours, "{expression}");
    }
}

fn export_with(
    database: &cad_db::DrawingDatabase,
    format: crate::export::ExportFormat,
) -> (Vec<u8>, crate::export::ExportReport) {
    crate::export::export(&crate::export::ExportRequest {
        database,
        document_id: cad_domain::DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: match format {
            crate::export::ExportFormat::DxfText => crate::export::DxfTarget::default(),
            crate::export::ExportFormat::Dwg => crate::export::DxfTarget::R2018,
        },
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the diesel field drawing exports")
}

#[test]
fn diesel_field_rows_export_and_roundtrip_on_dxf_and_dwg() {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.insertion_point = acadrust::types::Vector3::new(1.0, 2.0, 0.0);
    text.height = 2.5;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    doc.set_text_field(
        host,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcDiesel $(getvar,title)",
            "Pump Station",
        )],
    )
    .expect("attach the AcDiesel field");
    let dxf = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("the synthetic DIESEL field DXF writes");
    let imported = AcadrustImporter::default()
        .import(&request(dxf), &|| false)
        .expect("the DIESEL field drawing imports");
    let text_id = imported
        .database
        .entities()
        .find_map(|entity| match entity.geometry {
            SemanticGeometry::Text { .. } => Some(entity.id),
            _ => None,
        })
        .expect("the TEXT host is imported");
    let before = imported
        .database
        .field_row(text_id)
        .cloned()
        .expect("the AcDiesel field row is modeled on import");
    assert_eq!(before.fields.len(), 1);
    assert_eq!(before.fields[0].evaluator, "AcDiesel");
    assert_eq!(before.fields[0].code, "\\AcDiesel $(getvar,title)");
    assert_eq!(before.fields[0].display, "Pump Station");
    let diagnostic_codes: Vec<&str> = imported
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(diagnostic_codes.contains(&"import.field_modeled"));
    assert!(!diagnostic_codes.iter().any(|code| {
        *code == "import.field_static"
            || *code == "import.field_unknown"
            || *code == "import.field_malformed"
    }));

    for format in [
        crate::export::ExportFormat::DxfText,
        crate::export::ExportFormat::Dwg,
    ] {
        let (bytes, report) = export_with(&imported.database, format);
        assert!(
            report
                .notes
                .iter()
                .any(|note| note.code == "export.note.fields_written"),
            "{format:?}: {:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code.starts_with("export.field_")),
            "{format:?}: {:?}",
            report.notes
        );
        let written: acadrust::CadDocument = match format {
            crate::export::ExportFormat::DxfText => {
                acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
                    .expect("the written DXF parses")
                    .read()
                    .expect("the written DXF reads")
            }
            crate::export::ExportFormat::Dwg => {
                acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes.clone()))
                    .read()
                    .expect("acadrust reads back its own DWG output")
            }
        };
        let diesel_fields: Vec<_> = written
            .objects
            .values()
            .filter_map(|object| match object {
                acadrust::objects::ObjectType::Field(field) => Some(field),
                _ => None,
            })
            .filter(|field| field.evaluator_id == "AcDiesel")
            .collect();
        assert_eq!(diesel_fields.len(), 1, "{format:?}");
        assert_eq!(
            diesel_fields[0].code, "\\AcDiesel $(getvar,title)",
            "{format:?}"
        );
        assert_eq!(diesel_fields[0].value.display(), "Pump Station");

        let round = AcadrustImporter::default()
            .import(&request(bytes), &|| false)
            .expect("the exported DIESEL field drawing re-imports");
        let round_id = round
            .database
            .entities()
            .find_map(|entity| match entity.geometry {
                SemanticGeometry::Text { .. } => Some(entity.id),
                _ => None,
            })
            .expect("the TEXT host is re-imported");
        let after = round
            .database
            .field_row(round_id)
            .cloned()
            .expect("the AcDiesel field row survives the round trip");
        assert_eq!(after.fields.len(), 1, "{format:?}");
        assert_eq!(after.fields[0].evaluator, "AcDiesel", "{format:?}");
        assert_eq!(after.fields[0].code, before.fields[0].code, "{format:?}");
        assert_eq!(
            after.fields[0].display, before.fields[0].display,
            "{format:?}"
        );
        assert!(
            !round
                .report
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.field_static"
                    || diagnostic.code == "import.field_malformed"),
            "{format:?}: {:?}",
            round.report.diagnostics
        );
    }
}

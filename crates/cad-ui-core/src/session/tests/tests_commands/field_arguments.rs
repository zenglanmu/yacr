//! Typed `FIELD` grammar, selector admission and dispatch through a session.
//!
//! The pure parser pins the line shape; the session tests prove a typed line
//! reaches `CommandId::Extended(ExtendedCommandId::Field)` and writes the
//! supported AcVar subset on the demo drawing. The semantic refusals belong to
//! `cad-app` and are pinned there (`field_create.rs`).

use super::super::super::*;
use super::super::test_support::*;

use crate::session::commands::{
    invalid_field_argument_reason, parse_field_argument, typed_command_argument, FIELD_SELECTOR,
};
use cad_app::{CommandId, ExtendedCommandId, FieldCreate};
use cad_domain::Point3;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn drawing(session: &CadSession) -> std::sync::Arc<cad_db::DrawingDatabase> {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
}

#[test]
fn the_typed_field_line_parses_every_documented_form() {
    assert_eq!(
        parse_field_argument("DATE Date FORMAT \"yyyy-MM-dd\" AT 10 20 HEIGHT 3.5"),
        Some(FieldCreate {
            category: "DATE".into(),
            name: "Date".into(),
            format: "yyyy-MM-dd".into(),
            position: Some(Point3 {
                x: 10.0,
                y: 20.0,
                z: 0.0
            }),
            height: Some(3.5),
        })
    );
    assert_eq!(
        parse_field_argument("document author FORMAT uppercase at -1.5 2"),
        Some(FieldCreate {
            category: "DOCUMENT".into(),
            name: "author".into(),
            format: "uppercase".into(),
            position: Some(Point3 {
                x: -1.5,
                y: 2.0,
                z: 0.0
            }),
            height: None,
        })
    );
    // Options are order-free after the two positional tokens; a quoted format
    // with spaces stays one token, and an omitted FORMAT is empty.
    assert_eq!(
        parse_field_argument("DATE Date HEIGHT 2 AT 1 2 FORMAT \"dd MMM yyyy\""),
        Some(FieldCreate {
            category: "DATE".into(),
            name: "Date".into(),
            format: "dd MMM yyyy".into(),
            position: Some(Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0
            }),
            height: Some(2.0),
        })
    );
    assert_eq!(
        parse_field_argument("DATE Date"),
        Some(FieldCreate {
            category: "DATE".into(),
            name: "Date".into(),
            format: String::new(),
            position: None,
            height: None,
        })
    );
}

#[test]
fn malformed_field_lines_are_rejected_before_dispatch() {
    for refused in [
        "",
        "DATE",
        "DATE Date FORMAT",
        "DATE Date FORMAT a FORMAT b AT 0 0",
        "DATE Date AT 1",
        "DATE Date AT 1 x",
        "DATE Date HEIGHT NaN",
        "DATE Date UNKNOWN 1",
        "DATE Date AT 0 0 TRAILING",
        "DATE Date FORMAT \"unterminated",
    ] {
        assert_eq!(parse_field_argument(refused), None, "{refused:?}");
    }
    assert!(invalid_field_argument_reason("FIELD DATE").contains("field.invalid_argument"));
    assert!(invalid_field_argument_reason("FIELD DATE").contains("FIELD <DATE|DOCUMENT>"));
}

#[test]
fn field_is_an_admitted_argument_form_and_the_bare_word_keeps_the_dialog_path() {
    assert!(ARGUMENT_SELECTORS.contains(&FIELD_SELECTOR));
    assert_eq!(
        typed_command_argument("FIELD DATE Date FORMAT \"yyyy-MM-dd\" AT 10 20"),
        Some(("FIELD", "DATE Date FORMAT \"yyyy-MM-dd\" AT 10 20"))
    );
    assert_eq!(
        typed_command_argument("  field\tDATE Date AT 0 0 "),
        Some(("FIELD", "DATE Date AT 0 0"))
    );
    assert_eq!(typed_command_argument("FIELD"), None);
    assert_eq!(
        normalize_command("FIELD"),
        Some(CommandId::Extended(ExtendedCommandId::Field))
    );
    assert_eq!(canonical_command_name("field"), Some("FIELD"));
}

#[test]
fn a_typed_field_line_creates_a_host_and_row_through_the_session() {
    let session = fresh_session();
    session
        .command("FIELD DATE Date FORMAT \"yyyy-MM-dd\" AT 10 20 HEIGHT 3")
        .expect("the date field line writes one host");
    {
        let drawing = drawing(&session);
        assert_eq!(drawing.fields().len(), 1, "one field row");
        let fields = drawing.fields();
        let row = fields.values().next().expect("the row");
        assert_eq!(row.fields[0].code, "\\AcVar Date \\f \"yyyy-MM-dd\"");
        assert_eq!(row.fields[0].format, "yyyy-MM-dd");
        assert_eq!(row.fields[0].evaluation_option, 32);
        assert_eq!(row.fields[0].display.len(), 10);
        let entity = drawing.entity(row.entity).expect("the host exists");
        assert_eq!(entity.object.type_key, "AcDbMText");
        let SemanticGeometry::Text { text, height, .. } = &entity.geometry else {
            panic!("the host must be text");
        };
        assert_eq!(text, &row.fields[0].display);
        assert_eq!(*height, 3.0);
    }
    session
        .command("FIELD DOCUMENT Author FORMAT UPPERCASE AT 1 2")
        .expect("the document property line writes one host");
    let drawing = drawing(&session);
    assert_eq!(drawing.fields().len(), 2, "two field rows");
    assert!(drawing
        .fields()
        .values()
        .any(|row| row.fields[0].code == "\\AcVar Author \\f \"%tc1\""));
}

#[test]
fn the_host_owns_the_named_refusals_for_unsupported_lines() {
    let session = fresh_session();
    let before = drawing(&session).fields().len();
    for (line, marker) in [
        ("FIELD OBJECTS Title AT 0 0", "field.unsupported_category:"),
        (
            "FIELD DOCUMENT Login AT 0 0",
            "field.unsupported_evaluator:",
        ),
        (
            "FIELD DATE Date FORMAT bogus AT 0 0",
            "field.unsupported_format:",
        ),
        ("FIELD DATE Date", "field.needs_point:"),
        (
            "FIELD DATE Date FORMAT yyyy-MM-dd AT 0 0 HEIGHT 0",
            "field.invalid_height:",
        ),
        ("FIELD DATE", "field.invalid_argument:"),
    ] {
        let error = session.command(line).expect_err("the line must be refused");
        assert!(error.contains(marker), "{line}: {error}");
    }
    assert_eq!(drawing(&session).fields().len(), before, "zero writes");
}

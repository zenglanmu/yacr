//! Wave 5 named-refusal contracts after the block-attribute command family and
//! the typed attribute-file lanes graduated (ADR-0055 M3): the direct-caller
//! fallbacks (`ATTIN`, `ATTOUT`, `ATTEXT`, `EATTEXT`, `-EATTEXT`), the
//! command-line refusal `-ATTEXT`, plus `XDATA`, `XBIND`, `-XBIND`, `XATTACH`,
//! `ATTACH`, `-ATTACH` and `XOPEN`.
//!
//! The in-drawing definition/value commands (`ATTDEF`, `-ATTDEF`, `ATTEDIT`,
//! `-ATTEDIT`, `ATTIPEDIT`, `EATTEDIT`, `ATTREDEF`, `ATTSYNC`, `GATTE` and
//! `BURST`) are real commands now; their contracts live in
//! [`crate::tests::attribute_commands`]. The typed file lanes
//! (`ATTOUT <path.csv>`, `ATTIN <path.csv>`, `ATTEXT <path> [CDF|SDF|DXF]
//! [TEMPLATE <path>]`, `EATTEXT ...`, `-EATTEXT ...`) live in
//! `cad-ui-core`'s session, so this suite pins only the stable **bare**
//! fallback reason each direct API caller still sees.

use super::*;

const REFUSALS: [(ExtendedCommandId, &str); 10] = [
    (
        ExtendedCommandId::AttIn,
        "attin.unsupported: importing attributes from an external file is not implemented",
    ),
    (
        ExtendedCommandId::AttOut,
        "attout.unsupported: exporting attributes to an external file is not implemented",
    ),
    (
        ExtendedCommandId::DashAttExt,
        "-attext.unsupported: attribute extraction to a template/file is not implemented",
    ),
    (
        ExtendedCommandId::XData,
        "xdata.unsupported: this database does not retain entity XDATA",
    ),
    (
        ExtendedCommandId::XBind,
        "xbind.unsupported: this build has no xref bind/insert model",
    ),
    (
        ExtendedCommandId::DashXBind,
        "-xbind.unsupported: this build has no xref bind/insert model",
    ),
    (
        ExtendedCommandId::XAttach,
        "xattach.unsupported: this build does not attach external drawings as xrefs",
    ),
    (
        ExtendedCommandId::Attach,
        "attach.unsupported: this build does not attach external references or underlays",
    ),
    (
        ExtendedCommandId::DashAttach,
        "-attach.unsupported: this build does not attach external references or underlays",
    ),
    (
        ExtendedCommandId::XOpen,
        "xopen.unsupported: this build has no xref editing session",
    ),
];

/// The bare direct-caller fallbacks of the graduated typed extraction lanes.
/// The typed `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]` forms are real
/// in `cad-ui-core`; a payload-free invocation still names the missing path.
const GRADUATED_EXTRACTION_BARE: [(ExtendedCommandId, &str); 3] = [
    (
        ExtendedCommandId::AttExt,
        "attext.needs_path: ATTEXT is a typed command-line extraction (`ATTEXT <path> \
         [CDF|SDF|DXF] [TEMPLATE <path>]`); an invocation without a destination path writes \
         nothing",
    ),
    (
        ExtendedCommandId::EAttExt,
        "eatttext.needs_path: EATTEXT is a typed command-line extraction (`EATTEXT <path> \
         [CDF|SDF|DXF] [TEMPLATE <path>]`); an invocation without a destination path writes \
         nothing",
    ),
    (
        ExtendedCommandId::DashEAttExt,
        "-eatttext.needs_path: -EATTEXT is a typed command-line extraction (`-EATTEXT <path> \
         [CDF|SDF|DXF] [TEMPLATE <path>]`); an invocation without a destination path writes \
         nothing",
    ),
];

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

#[test]
fn every_wave5_refusal_answers_with_its_exact_stable_reason() {
    for (ext, expected) in REFUSALS {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("a Wave 5 refusal never succeeds");
        assert_eq!(
            error,
            CadError::Unsupported(expected.to_string()),
            "{}",
            ext.selector()
        );
        assert_eq!(revision(&app), before, "{} writes nothing", ext.selector());
        assert!(
            !app.can_undo(&DocumentId(1)),
            "{} records no history",
            ext.selector()
        );
        assert!(
            !ext.requires_work_mode(),
            "{} stays Viewer-legal",
            ext.selector()
        );
    }
}

#[test]
fn wave5_refusals_are_also_available_in_viewer_mode() {
    let (mut app, mut session) = application_with_document();
    session.switch_mode(AppMode::Viewer).unwrap();
    for (ext, expected) in REFUSALS {
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("a Wave 5 refusal never succeeds");
        assert_eq!(
            error,
            CadError::Unsupported(expected.to_string()),
            "{}",
            ext.selector()
        );
    }
}

#[test]
fn the_graduated_extraction_bare_forms_answer_needs_path_not_the_old_refusal() {
    for (ext, expected) in GRADUATED_EXTRACTION_BARE {
        for viewer in [false, true] {
            let (mut app, mut session) = application_with_document();
            if viewer {
                session.switch_mode(AppMode::Viewer).unwrap();
            }
            let before = revision(&app);
            let error = app
                .execute(
                    &mut session,
                    command(CommandId::Extended(ext), CommandPayload::None),
                )
                .expect_err("a bare extraction carries no destination path");
            assert_eq!(
                error,
                CadError::Unsupported(expected.to_string()),
                "{}",
                ext.selector()
            );
            assert_eq!(revision(&app), before, "{} writes nothing", ext.selector());
            assert!(
                !app.can_undo(&DocumentId(1)),
                "{} records no history",
                ext.selector()
            );
            assert!(
                !ext.requires_work_mode(),
                "{} stays Viewer-legal",
                ext.selector()
            );
        }
    }
}

#[test]
fn a_caller_payload_is_refused_before_the_feature_reason() {
    let (mut app, mut session) = application_with_document();
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::AttIn),
                CommandPayload::Mode(AppMode::Work),
            ),
        )
        .expect_err("a payload is refused");
    assert!(matches!(error, CadError::InvalidInput(_)));
    assert!(error.to_string().contains("ATTIN needs no payload"));
}

//! Contract for the data-driven named refusals: 197 + 91 Wave 27 + 39 Wave 28
//! minus the four graduated in-place block-edit names, minus `XCLIP` (now a real
//! display clip), minus `XEDGES` (now a real display-edge extraction), minus
//! `PARAMETERS`/`-PARAMETERS`/`PARAMETERSCLOSE` (now the Parameter Manager), minus
//! the seven ADR-0056 action-recorder names, minus `MATERIALS` (now the real
//! material report), minus `POINTCLOUDATTACH`/`-POINTCLOUDATTACH` (now the real
//! attach command), minus `DATAEXTRACTION` (now the typed
//! `DATAEXTRACTION <path.csv>` export; `-DATAEXTRACTION` stays a named refusal),
//! minus `MATBROWSEROPEN`/`MATEDITOROPEN` (now the read-only material report
//! commands), minus `GEOGRAPHICLOCATION` (now the bounded stored-record
//! report/SET/RESET command) and VIEWBASE/VIEWPROJ/VIEWUPDATE (the bounded
//! model-document source views) and VIEWDETAIL/VIEWSECTION (the recorded
//! model-document detail/section views), minus `FLATSHOT` (now the bounded
//! selected-3D flattening command) and `CONVTOMESH` (now the real bounded
//! body-to-mesh conversion in `app_convtomesh`) = 294.
//!
//! Every selector in [`RefusalId::ALL`] must reach its stable
//! `<selector>.unsupported: ...` reason, write nothing, bump no revision,
//! record no undo entry and stay Viewer-legal. One test covers the whole
//! registry so adding a name can never silently become a no-op or a write.

use super::*;

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

#[test]
fn every_wave17_refusal_refuses_with_its_stable_reason() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    assert_eq!(
        RefusalId::ALL.len(),
        294,
        "197 existing + 91 Wave 27 + 39 Wave 28 - 4 in-place refedit - 3 Parameter Manager - \
         XCLIP - XEDGES - CAMERA - SECTIONPLANE - 7 action-recorder - MATERIALS - \
         POINTCLOUDATTACH - -POINTCLOUDATTACH - DATAEXTRACTION - MATBROWSEROPEN - \
         MATEDITOROPEN - INTERFERE - GEOGRAPHICLOCATION - VIEWBASE - VIEWPROJ - \
         VIEWUPDATE - VIEWDETAIL - VIEWSECTION - FLATSHOT - CONVTOMESH = 294 named \
         refusals"
    );
    for &name in RefusalId::ALL {
        let ext = ExtendedCommandId::Refusal(name);
        let selector = name.selector();
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .unwrap_err();
        match error {
            CadError::Unsupported(reason) => {
                assert_eq!(reason, name.reason(), "{selector}");
                let prefix = format!("{}.unsupported: ", selector.to_ascii_lowercase());
                assert!(reason.starts_with(&prefix), "{selector}: {reason}");
            }
            other => panic!("{selector} must be Unsupported, got {other:?}"),
        }
        assert_eq!(revision(&app), before, "{selector} must not write");
        assert!(!app.can_undo(&DocumentId(1)), "{selector} must not undo");
        assert!(!ext.requires_work_mode(), "{selector} stays Viewer-legal");
    }
}

#[test]
fn wave17_refusals_are_viewer_legal() {
    let (mut app, mut session) = application_with_document();
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    for &name in RefusalId::ALL {
        let error = app
            .execute(
                &mut session,
                command(
                    CommandId::Extended(ExtendedCommandId::Refusal(name)),
                    CommandPayload::None,
                ),
            )
            .unwrap_err();
        assert!(
            matches!(error, CadError::Unsupported(_)),
            "{}",
            name.selector()
        );
    }
}

#[test]
fn a_refusal_rejects_a_payload_before_the_feature_reason() {
    let (mut app, mut session) = application_with_document();
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Refusal(RefusalId::Actbasepoint)),
                CommandPayload::Points(vec![Point3::default()]),
            ),
        )
        .unwrap_err();
    let text = error.to_string();
    assert!(text.contains("ACTBASEPOINT"), "{text}");
    assert!(!text.contains(".unsupported:"), "{text}");
}

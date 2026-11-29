#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn audit_fix_yes_reports_an_invalid_header_variable() {
    let (mut app, mut session) = app_with_builder(|b| {
        // `$PDSIZE` is stored raw; a non-finite value is reported, not repaired.
        b.set_point_display_size(f64::NAN);
        b.insert_entity(line(1, point(0.0, 0.0), point(1.0, 0.0)))
            .unwrap();
    });
    let outcome = audit_with(
        &mut app,
        &mut session,
        AuditRequest {
            fix: true,
            auditctl_log: false,
        },
    )
    .unwrap();
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(codes.contains(&"audit.invalid_header"), "{codes:?}");
    let total = outcome.diagnostics.last().expect("total diagnostic");
    assert_eq!(total.message, "Total errors found 1 fixed 0");
}
#[test]
pub(crate) fn audit_fix_yes_is_refused_in_viewer_mode() {
    let (mut app, mut session) = app_with(vec![line(2, point(3.0, 3.0), point(3.0, 3.0))]);
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    let before = revision(&app);
    let error = audit_with(
        &mut app,
        &mut viewer,
        AuditRequest {
            fix: true,
            auditctl_log: false,
        },
    )
    .unwrap_err();
    assert_eq!(error, CadError::PermissionDenied);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let _ = &mut session;
}
#[test]
pub(crate) fn audit_auditctl_log_is_a_named_refusal() {
    let (mut app, mut session) = app_with(vec![line(1, point(0.0, 0.0), point(1.0, 0.0))]);
    for fix in [false, true] {
        let error = audit_with(
            &mut app,
            &mut session,
            AuditRequest {
                fix,
                auditctl_log: true,
            },
        )
        .unwrap_err();
        assert!(
            matches!(error, CadError::Unsupported(ref reason) if reason.starts_with("audit.auditctl_log")),
            "expected the AUDITCTL refusal, got {error:?}"
        );
    }
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn audit_fix_no_payload_is_byte_compatible_with_the_bare_command() {
    let build = || {
        app_with(vec![
            line(1, point(0.0, 0.0), point(10.0, 0.0)),
            line(2, point(3.0, 3.0), point(3.0, 3.0)),
        ])
    };
    let (mut app, mut session) = build();
    let bare = audit(&mut app, &mut session).unwrap();
    let (mut app, mut session) = build();
    let typed = audit_with(
        &mut app,
        &mut session,
        AuditRequest {
            fix: false,
            auditctl_log: false,
        },
    )
    .unwrap();
    assert_eq!(bare.diagnostics.len(), typed.diagnostics.len());
    for (a, b) in bare.diagnostics.iter().zip(&typed.diagnostics) {
        assert_eq!((&a.code, &a.message), (&b.code, &b.message));
    }
}

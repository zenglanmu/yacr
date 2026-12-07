//! The document application-domain write path (ADR-0053 D2).
//!
//! A chrome switch is a document edit: one revision, a dirty `document.json`, and
//! a value that the next snapshot carries. An unknown token is a named refusal,
//! and re-setting the current value is a no-op (no revision, no dirty scope).

use cad_domain::ApplicationDomain;

use super::*;

fn blank() -> HostController {
    HostController::with_blank_document([800.0, 600.0]).expect("a blank document opens")
}

#[test]
fn setting_the_domain_rewrites_the_header_and_marks_it_dirty() {
    let mut controller = blank();
    assert_eq!(controller.application_domain(), None);
    assert_eq!(
        controller.effective_application_domain(),
        Some(ApplicationDomain::Cad2d),
        "an unnamed blank drawing renders as drafting"
    );

    let revision = controller.snapshot_document().expect("snapshot").revision;
    let drawing_before = controller.drawing().expect("drawing");
    let identity = drawing_before.scene_identity();
    assert_eq!(
        controller.set_application_domain("bim").expect("accepted"),
        ApplicationDomain::Bim
    );
    // A header-only write lives on the document slot: the drawing Arc and its
    // revision are untouched, while the document revision advances by one.
    let drawing_after = controller.drawing().expect("drawing");
    assert!(
        std::sync::Arc::ptr_eq(&drawing_before, &drawing_after),
        "the domain write must not copy or replace the drawing"
    );
    assert_eq!(
        drawing_after.scene_identity(),
        identity,
        "the drawing identity must be unchanged"
    );
    let document_revision = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .revision();
    assert_eq!(document_revision.0, revision.0 + 1);
    assert!(
        controller.is_dirty(),
        "the document revision offset must make the header write dirty"
    );
    assert_eq!(
        controller.application_domain(),
        Some(ApplicationDomain::Bim)
    );
    assert!(
        controller.dirty_scope().header,
        "the domain is a `document.json` scalar"
    );
    assert!(
        controller.dirty_scope().shards.is_empty()
            && controller.dirty_scope().prev_shards.is_empty()
            && controller.dirty_scope().tables.is_empty(),
        "no element shard or table row changes: {:?}",
        controller.dirty_scope()
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot.header.application_domain,
        Some(ApplicationDomain::Bim)
    );
    assert!(
        snapshot.revision.0 > revision.0,
        "the write is one document revision"
    );

    // Re-setting the current value is a no-op, not a second revision.
    let revision = snapshot.revision;
    controller
        .set_application_domain("bim")
        .expect("unchanged is accepted");
    assert_eq!(
        controller.snapshot_document().expect("snapshot").revision,
        revision
    );
}

#[test]
fn a_domain_off_the_document_slot_survives_a_snapshot_round_trip() {
    let mut controller = blank();
    controller
        .set_application_domain("concept")
        .expect("domain write");
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot.header.application_domain,
        Some(ApplicationDomain::Concept)
    );

    let mut reopened =
        HostController::with_blank_document([800.0, 600.0]).expect("a blank document opens");
    let mut persistence = crate::PersistenceState::untitled();
    persistence.saved_revision = snapshot.revision;
    reopened
        .install_snapshot(&snapshot, persistence, None)
        .expect("the snapshot installs");
    assert_eq!(
        reopened.application_domain(),
        Some(ApplicationDomain::Concept),
        "install_snapshot must seed the live document slot from the header"
    );
}

#[test]
fn an_unknown_domain_token_is_refused_by_name_and_writes_nothing() {
    let mut controller = blank();
    let error = controller
        .set_application_domain("revit")
        .expect_err("an unknown token is refused");
    let text = format!("{error:?}");
    assert!(text.contains("domain.unknown"), "{text}");
    assert_eq!(controller.application_domain(), None);
    assert!(!controller.dirty_scope().header);

    // Mechanical design is one domain: the part/assembly/drawing surfaces are
    // tabs inside it, so these tokens are no longer domains.
    for token in ["assembly", "drawing"] {
        let error = controller
            .set_application_domain(token)
            .expect_err("a former sub-surface token is refused");
        assert!(format!("{error:?}").contains("domain.unknown"), "{token}");
    }
}

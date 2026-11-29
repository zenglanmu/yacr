#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn base_append_admission_requires_the_exact_resident_predecessor() {
    let predecessor = ResidentScene::from_prefix(Arc::new(delta(1)));
    let other = ResidentScene::from_prefix(Arc::new(delta(1)));
    let append = |predecessor: &ResidentScene, keep: usize| BaseAppend {
        predecessor: predecessor.clone(),
        keep_batches: keep,
    };
    let valid = append(&predecessor, 2);
    // The only accepted shape: ready device, a base change, the exact retained
    // predecessor allocation, the matching resident batch count, and at least
    // one newly appended base batch.
    assert_eq!(
        admit_base_append(true, Some(4), 5, Some(&predecessor), Some(&valid), 2, 5,),
        Some(BaseUploadPlan::Append { keep_prefix: 2 })
    );
    // Every guard falls back to a full replacement, never a partial append.
    assert_eq!(
        admit_base_append(false, Some(4), 5, Some(&predecessor), Some(&valid), 2, 5),
        None,
        "a detached device cannot append"
    );
    assert_eq!(
        admit_base_append(true, None, 5, None, Some(&valid), 2, 5),
        None,
        "no resident base means a full rebuild"
    );
    assert_eq!(
        admit_base_append(true, Some(5), 5, Some(&predecessor), Some(&valid), 2, 5),
        None,
        "the same base revision is not a base change"
    );
    assert_eq!(
        admit_base_append(true, Some(4), 5, Some(&other), Some(&valid), 2, 5),
        None,
        "a different predecessor allocation must never be trusted"
    );
    assert_eq!(
        admit_base_append(true, Some(4), 5, Some(&predecessor), Some(&valid), 3, 5),
        None,
        "the resident batch count must equal keep_batches"
    );
    assert_eq!(
        admit_base_append(true, Some(4), 5, Some(&predecessor), Some(&valid), 2, 2),
        None,
        "an equal-length append would be an overlay-only suffix, not a base change"
    );
    assert_eq!(
        admit_base_append(true, Some(4), 5, Some(&predecessor), None, 2, 5),
        None,
        "no append proof means a full upload"
    );
}
#[test]
pub(crate) fn base_append_plan_drives_prefix_and_classification() {
    assert_eq!(BaseUploadPlan::Full.keep_prefix(), 0);
    assert!(!BaseUploadPlan::Full.is_append());
    let append = BaseUploadPlan::Append { keep_prefix: 7 };
    assert_eq!(append.keep_prefix(), 7);
    assert!(append.is_append());
}
#[test]
pub(crate) fn overwrite_admission_only_applies_to_a_resident_unchanged_base() {
    // No overwrites: the ordinary path is untouched.
    assert_eq!(
        overwrite_admission(false, false, false, Some(4)),
        OverwriteAdmission::NotApplicable
    );
    // The one admitted shape: resident scene, no base change, no in-flight upload.
    assert_eq!(
        overwrite_admission(true, false, false, Some(4)),
        OverwriteAdmission::Apply
    );
    // Every unavailable case forces a full base re-stage instead of keeping the
    // old geometry.
    assert_eq!(
        overwrite_admission(true, true, false, Some(4)),
        OverwriteAdmission::FullRestage,
        "a base change must re-stage (there is no resident slot to overwrite)"
    );
    assert_eq!(
        overwrite_admission(true, false, true, Some(4)),
        OverwriteAdmission::FullRestage,
        "an in-flight upload makes the resident batch set ambiguous"
    );
    assert_eq!(
        overwrite_admission(true, false, false, None),
        OverwriteAdmission::FullRestage,
        "nothing committed means nothing to overwrite"
    );
}
#[test]
pub(crate) fn a_forced_restage_plan_is_a_full_replacement_never_an_append() {
    // A restage keeps the published base revision, so the append admission sees
    // `applied_base == ready_base` and refuses: the plan is `Full` (keep_prefix 0).
    let predecessor = ResidentScene::from_prefix(Arc::new(delta(1)));
    let append = BaseAppend {
        predecessor: predecessor.clone(),
        keep_batches: 2,
    };
    assert_eq!(
        admit_base_append(true, Some(9), 9, Some(&predecessor), Some(&append), 2, 5),
        None,
        "an unchanged base revision can never be an append: the forced restage is full"
    );
}
#[test]
pub(crate) fn flags_delta_applies_only_over_a_committed_scene() {
    let scene = prepared_scene(7, 3, 5);
    assert!(flags_delta_applies(Some(7), Some(4), false, &scene));
    assert!(
        !flags_delta_applies(Some(7), Some(5), false, &scene),
        "the same flags revision is a no-op"
    );
    assert!(
        !flags_delta_applies(Some(6), Some(4), false, &scene),
        "a new scene revision must take the upload path (F4)"
    );
    assert!(
        !flags_delta_applies(Some(7), Some(4), true, &scene),
        "a pending upload keeps the upload path"
    );
    assert!(
        !flags_delta_applies(None, Some(4), false, &scene),
        "no committed scene means no flags delta (a gate-stale scene uses the \
         flags catch-up instead, never this path)"
    );
    assert!(!flags_delta_applies(None, None, false, &scene));
}
/// A worker publication that lands after a synchronous flags refresh must not
/// regress the flags to the hover captured at submission time: the publication
/// boundary re-resolves them from the CURRENT overlay inputs, and because the
/// geometry allocations are unchanged it keeps the published scene revision
/// (never a fresh un-applied revision that would re-enter the base-only path).
#[test]
pub(crate) fn publication_recomputes_flags_from_the_latest_overlay_inputs() {
    use crate::render::publish_controller;

    let drawing = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(drawing.clone()));
    session.prepare().unwrap();

    let published = session.current_prepared_scene().expect("published scene");
    let base_batches = published.base.resident_batches().expect("resident payload");
    let mut whole_entities = base_batches
        .iter()
        .flat_map(|batch| batch.sources.iter())
        .filter(|reference| reference.sub_element.is_none())
        .cloned();
    let older = whole_entities.next().expect("a resident whole-entity ref");
    let latest = whole_entities
        .find(|reference| reference.entity != older.entity)
        .expect("a second resident whole-entity ref");

    let mut state = session.0.borrow_mut();
    // An in-flight preparation token. `advance_content` models a submission
    // whose inputs produced the same geometry as the published scene.
    state.advance_content();
    let token = state.content_revision;
    let document = state.view.document;
    let mut candidate = state.controller.clone();
    let overlays_older = OverlayInputs {
        hovered: SelectionSet::from_refs([older.clone()]),
        ..OverlayInputs::default()
    };
    candidate
        .prepare_shared_with_overlays_and_images(
            Some(drawing.clone()),
            document,
            state.fonts.clone(),
            &state.layers.clone(),
            state.view.space,
            &overlays_older,
            state.images.clone(),
        )
        .unwrap();

    // The hover moves after submission: applied synchronously to the state
    // controller, while the candidate still carries the older hover.
    let overlays_latest = OverlayInputs {
        hovered: SelectionSet::from_refs([latest.clone()]),
        ..OverlayInputs::default()
    };
    state.overlays = overlays_latest;
    state.refresh_flags_only();
    let scene_revision_before = state.controller.ready.as_ref().unwrap().revision;

    publish_controller(&mut state, candidate, token);

    let ready = state.controller.ready.as_ref().expect("published scene");
    assert_eq!(
        ready.revision, scene_revision_before,
        "a same-geometry publication must keep the published scene revision"
    );
    assert!(
        ready
            .entity_flags
            .iter()
            .any(|(flagged, _)| flagged.entity == latest.entity),
        "the published flags must reflect the latest hover"
    );
    assert!(
        !ready
            .entity_flags
            .iter()
            .any(|(flagged, _)| flagged.entity == older.entity),
        "the stale submitted hover must never be published"
    );
    assert_eq!(ready.flags_revision, state.flags_publication_revision);
}

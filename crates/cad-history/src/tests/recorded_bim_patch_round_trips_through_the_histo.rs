#![allow(unused_imports, unused_macros)]
use super::*;

/// The patch rides beside the record exactly like the linetype row: a BIM-only
/// edit is one real undo step, and the exact before/after survive undo and redo.
#[test]
pub(crate) fn recorded_bim_patch_round_trips_through_the_history_step() {
    let mut history = History::default();
    let patch = bim_patch(3, "Wall A", "Wall A (edited)");

    history
        .record_drawing_with_bim(
            bim_only_record(11, "edit bim property"),
            vec![patch.clone()],
        )
        .unwrap();
    assert_eq!(history.undo_depth(), 1);
    assert!(
        history.used_bytes() > 0,
        "the element rows are accounted for"
    );

    let back = history.begin_drawing_undo().unwrap();
    assert_eq!(back.bim_patches, vec![patch.clone()]);
    assert_eq!(back.bim_patches[0].id, EntityId(3));
    assert_eq!(
        back.bim_patches[0].before.as_ref().unwrap().name.as_deref(),
        Some("Wall A")
    );
    assert_eq!(
        back.bim_patches[0].after.as_ref().unwrap().name.as_deref(),
        Some("Wall A (edited)")
    );
    assert!(back.record.is_empty());
    assert!(back.linetype_patches.is_empty());
    assert_eq!(back.record.label, "edit bim property");
    history.finish_drawing().unwrap();
    assert!(history.can_redo());

    let forward = history.begin_drawing_redo().unwrap();
    assert_eq!(forward.bim_patches, vec![patch]);
    history.finish_drawing().unwrap();
    assert_eq!(history.undo_depth(), 1);
}
/// A BIM batch is applied by its own database path, so it cannot share a step
/// with the record's batches or a linetype row (one undo would span two
/// revisions). An empty step is still refused, and malformed steps leave the
/// retained history untouched.
#[test]
pub(crate) fn a_step_with_bim_patches_and_other_batches_is_refused() {
    let mut history = History::default();
    let patch = bim_patch(3, "Wall A", "Wall A (edited)");

    assert!(matches!(
        history.record_drawing_with_bim(bim_only_record(20, "noop"), Vec::new()),
        Err(CadError::InvalidInput(_))
    ));

    assert!(matches!(
        history.record_drawing_with_bim(drawing_record(21), vec![patch.clone()]),
        Err(CadError::InvalidInput(_))
    ));

    // The same rule covers a linetype row: the public recorders cannot stage
    // both batches, so pin the step contract directly.
    let mixed = DrawingHistoryStep {
        record: bim_only_record(22, "mixed"),
        linetype_patches: vec![cad_db::LinetypePatch {
            id: LinetypeId(1),
            before: Some(linetype_row(1, "A")),
            after: Some(linetype_row(1, "B")),
        }],
        bim_patches: vec![patch.clone()],
        param_patches: Vec::new(),
        param_binding_patches: Vec::new(),
        group_patches: Vec::new(),
        view_patches: Vec::new(),
        material_patches: Vec::new(),
        scene_patches: Vec::new(),
        display_patches: Vec::new(),
        guide_patches: Vec::new(),
        section_patches: Vec::new(),
        georeference_patches: Vec::new(),
        xref_patches: Vec::new(),
        bim_definition_patches: Vec::new(),
    };
    assert!(matches!(mixed.validate(), Err(CadError::InvalidInput(_))));

    assert!(!history.can_undo());

    // A duplicate element id is refused too.
    assert!(matches!(
        history.record_drawing_with_bim(
            bim_only_record(23, "duplicate"),
            vec![patch.clone(), patch.clone()],
        ),
        Err(CadError::InvalidInput(_))
    ));

    // A merge key cannot coalesce a BIM patch.
    let mut merged = bim_only_record(24, "merge");
    merged.merge_key = Some("drag".into());
    assert!(matches!(
        history.record_drawing_with_bim(merged, vec![patch]),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());
}
/// The strings of a `bim` block dominate its size; a large pset must count
/// toward the history budget instead of reporting a few hundred fixed bytes.
#[test]
pub(crate) fn a_large_bim_patch_counts_towards_the_history_budget() {
    let text = "x".repeat(4096);
    let mut element = bim_element("Wall");
    element.psets = (0..4)
        .map(|set| cad_db::BimPropertySet {
            name: format!("Pset_{set}"),
            properties: (0..8)
                .map(|property| cad_db::BimProperty {
                    name: format!("P{property}"),
                    value: cad_db::BimValue::Text(text.clone()),
                })
                .collect(),
        })
        .collect();
    let payload = 4 * 8 * 4096;
    let patch = cad_db::BimPatch {
        id: EntityId(4),
        before: Some(element.clone()),
        after: Some(element),
    };

    let step = DrawingHistoryStep {
        record: bim_only_record(30, "large pset"),
        linetype_patches: Vec::new(),
        bim_patches: vec![patch.clone()],
        param_patches: Vec::new(),
        param_binding_patches: Vec::new(),
        group_patches: Vec::new(),
        view_patches: Vec::new(),
        material_patches: Vec::new(),
        scene_patches: Vec::new(),
        display_patches: Vec::new(),
        guide_patches: Vec::new(),
        section_patches: Vec::new(),
        georeference_patches: Vec::new(),
        xref_patches: Vec::new(),
        bim_definition_patches: Vec::new(),
    };
    // Both sides are retained, so both are counted.
    assert!(
        step.approx_bytes() >= 2 * payload,
        "before and after must both be budgeted: {} < {}",
        step.approx_bytes(),
        2 * payload
    );

    // And that estimate really drives eviction: a small budget cannot keep the
    // older step beside the large one.
    let mut history = History::new(16 * 1024);
    history.record_drawing(drawing_record(1)).unwrap();
    history
        .record_drawing_with_bim(bim_only_record(31, "large pset"), vec![patch])
        .unwrap();
    assert!(history.used_bytes() > 16 * 1024);
    assert_eq!(history.undo_depth(), 1, "the older step was evicted");
}

/// A command that creates an entity **and** its `bim` block records one step:
/// the mixed shape is legal exactly when every BIM patch pairs with the entity
/// row it belongs to and both sides agree.
#[test]
pub(crate) fn a_paired_entity_and_bim_create_is_one_history_step() {
    let mut history = History::default();
    let mut create = bim_patch(21, "Wall A", "Wall A");
    create.before = None;

    history
        .record_drawing_with_bim(drawing_record(21), vec![create.clone()])
        .expect("a paired create is one step");
    assert_eq!(history.undo_depth(), 1);

    let step = history.begin_drawing_undo().unwrap();
    assert_eq!(step.record.patches[0].id, EntityId(21));
    assert_eq!(step.bim_patches, vec![create]);
    history.finish_drawing().unwrap();
    assert!(history.can_redo());

    // A create whose BIM side claims no row after the step contradicts the
    // entity side and is refused before anything is retained.
    let mut mismatch = bim_patch(22, "Wall B", "Wall B");
    mismatch.before = None;
    mismatch.after = None;
    assert!(matches!(
        history.record_drawing_with_bim(drawing_record(22), vec![mismatch]),
        Err(CadError::InvalidInput(_))
    ));
}

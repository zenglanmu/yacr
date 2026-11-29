#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn apply_layout_changes_round_trips_the_plot_row_exactly() {
    let mut db = layout_db();
    let original = row_of(&db, LayoutId(1));
    assert_eq!(original.plot.as_ref().unwrap().paper_size_name, "ISO_A4");

    // Remove the plot row through a patch that stages no page setup.
    db.apply_layout_changes(
        "drop plot",
        TransactionId(1),
        &[(LayoutId(1), Some(row(1, "Layout1", None)))],
    )
    .unwrap();
    assert_eq!(db.plot_settings(LayoutId(1)), None);

    // Restore the recorded row: the plot settings come back byte-for-byte.
    db.apply_layout_changes(
        "restore plot",
        TransactionId(2),
        &[(LayoutId(1), Some(original.clone()))],
    )
    .unwrap();
    assert_eq!(row_of(&db, LayoutId(1)), original);
    assert_eq!(db.plot_settings(LayoutId(1)).cloned(), original.plot);

    // A mismatched plot key is a caller bug and is refused.
    let mismatch = PlotSettingsRecord {
        layout: LayoutId(2),
        ..plot_record(2, "Other")
    };
    let error = db
        .apply_layout_changes(
            "mismatched plot",
            TransactionId(3),
            &[(LayoutId(1), Some(row(1, "Layout1", Some(mismatch))))],
        )
        .expect_err("plot.layout must equal the change key");
    assert!(error.to_string().contains("layout.plot_mismatch"));
}
#[test]
pub(crate) fn apply_layout_changes_may_update_but_never_creates_layout_zero() {
    let mut db = layout_db();
    let start = db.revision();

    let error = db
        .apply_layout_changes(
            "create model row",
            TransactionId(1),
            &[(LayoutId(0), Some(row(0, "Model Space", None)))],
        )
        .expect_err("a patch cannot create LayoutId(0)");
    assert!(error.to_string().contains("layout.model_undeletable"));
    assert_eq!(db.revision(), start);

    let mut with_model = DrawingDatabaseBuilder::new(DatabaseId(2));
    with_model
        .insert_layout(Layout {
            id: LayoutId(0),
            name: "Model Space".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut with_model = with_model.finish().unwrap();
    let model_start = with_model.revision();

    with_model
        .apply_layout_changes(
            "update model row",
            TransactionId(1),
            &[(LayoutId(0), Some(row(0, "Model Space", None)))],
        )
        .expect("updating the existing synthetic model row is allowed");
    assert_eq!(with_model.revision(), Revision(model_start.0 + 1));
}
#[test]
pub(crate) fn set_plot_settings_upserts_one_revision_and_round_trips_through_layout_changes() {
    let mut db = layout_db();
    let start = db.revision();
    let mut record = plot_record(2, "  ISO_A3  ");
    record.provenance = PlotProvenance::Authored;
    record.rotation = PlotRotation::Degrees90;

    let changes = db
        .set_plot_settings(LayoutId(2), record.clone(), TransactionId(9), "pagesetup")
        .expect("a valid authored page setup is stored");
    assert_eq!(db.revision(), Revision(start.0 + 1), "one revision bump");
    assert_eq!(changes.before, start);
    assert_eq!(changes.after, db.revision());
    assert!(
        changes.changes.is_empty(),
        "a layout edit changes no entities"
    );
    let stored = db
        .plot_settings(LayoutId(2))
        .expect("layout 2 now has a stored page setup")
        .clone();
    assert_eq!(
        stored.paper_size_name, "ISO_A3",
        "the name is stored trimmed"
    );
    assert_eq!(stored.provenance, PlotProvenance::Authored);
    assert_eq!(stored.rotation, PlotRotation::Degrees90);

    // The authored row round-trips through the undo/redo apply entry: removing
    // it restores "no stored page setup", re-adding it restores the same record.
    let with_plot = row_of(&db, LayoutId(2));
    db.apply_layout_changes(
        "undo pagesetup",
        TransactionId(10),
        &[(LayoutId(2), Some(row(2, "Layout2", None)))],
    )
    .expect("removing the plot row is a legal layout batch");
    assert!(db.plot_settings(LayoutId(2)).is_none());
    db.apply_layout_changes(
        "redo pagesetup",
        TransactionId(11),
        &[(LayoutId(2), Some(with_plot))],
    )
    .expect("restoring the authored plot row is a legal layout batch");
    assert_eq!(db.plot_settings(LayoutId(2)), Some(&stored));
}
#[test]
pub(crate) fn set_plot_settings_refuses_unknown_layout_bad_paper_and_bad_scale() {
    let mut db = layout_db();
    let start = db.revision();

    let unknown = db
        .set_plot_settings(
            LayoutId(99),
            plot_record(99, "A4"),
            TransactionId(1),
            "pagesetup",
        )
        .expect_err("an unknown layout is refused");
    assert!(
        unknown.to_string().contains("layout.unknown_id"),
        "{unknown}"
    );

    let mismatched = db
        .set_plot_settings(
            LayoutId(2),
            plot_record(1, "A4"),
            TransactionId(1),
            "pagesetup",
        )
        .expect_err("the record key must match the layout");
    assert!(
        mismatched.to_string().contains("layout.plot_mismatch"),
        "{mismatched}"
    );

    let empty_paper = db
        .set_plot_settings(
            LayoutId(2),
            plot_record(2, "   "),
            TransactionId(1),
            "pagesetup",
        )
        .expect_err("a blank paper name is refused");
    assert!(
        empty_paper.to_string().contains("layout.invalid_paper"),
        "{empty_paper}"
    );

    let mut zero_width = plot_record(2, "A4");
    zero_width.paper_width = 0.0;
    let zero_width = db
        .set_plot_settings(LayoutId(2), zero_width, TransactionId(1), "pagesetup")
        .expect_err("zero paper width is refused");
    assert!(
        zero_width.to_string().contains("layout.invalid_paper"),
        "{zero_width}"
    );

    let mut zero_scale = plot_record(2, "A4");
    zero_scale.scale_denominator = 0.0;
    let zero_scale = db
        .set_plot_settings(LayoutId(2), zero_scale, TransactionId(1), "pagesetup")
        .expect_err("a zero scale denominator is refused");
    assert!(
        zero_scale.to_string().contains("layout.invalid_scale"),
        "{zero_scale}"
    );

    assert_eq!(
        db.revision(),
        start,
        "every refusal leaves the revision alone"
    );
    assert!(db.plot_settings(LayoutId(2)).is_none());
}
#[test]
pub(crate) fn paper_viewport_starts_with_no_layer_overrides() {
    let viewport = finite_viewport();
    assert!(
        viewport.layer_overrides.is_empty(),
        "an absent override means the global layer state"
    );
}
#[test]
pub(crate) fn layout_patch_round_trips_viewport_layer_overrides_exactly() {
    let mut db = layout_db();
    let mut viewport = finite_viewport();
    viewport.layer_overrides.insert(LayerId(0), true);
    viewport.layer_overrides.insert(LayerId(1), false);
    db.set_layout_viewports(
        LayoutId(1),
        vec![viewport.clone()],
        TransactionId(1),
        "layvpi",
    )
    .unwrap();
    let frozen = row_of(&db, LayoutId(1));
    assert_eq!(
        frozen.layout.viewports[0].layer_overrides.get(&LayerId(0)),
        Some(&true)
    );

    // Drop the viewports through a layout patch, then restore the recorded row:
    // the override map must come back byte-for-byte, including an explicit
    // `false` entry that is not the same as an absent key.
    let mut without = frozen.clone();
    without.layout.viewports[0].layer_overrides.clear();
    db.apply_layout_changes(
        "undo layvpi",
        TransactionId(2),
        &[(LayoutId(1), Some(without.clone()))],
    )
    .unwrap();
    assert!(db.layout(LayoutId(1)).unwrap().viewports[0]
        .layer_overrides
        .is_empty());

    db.apply_layout_changes(
        "redo layvpi",
        TransactionId(3),
        &[(LayoutId(1), Some(frozen.clone()))],
    )
    .unwrap();
    assert_eq!(row_of(&db, LayoutId(1)), frozen);
    assert_eq!(
        db.layout(LayoutId(1)).unwrap().viewports[0].layer_overrides,
        viewport.layer_overrides
    );
}

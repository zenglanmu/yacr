#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn approx_bytes_counts_block_rows_members_and_metadata() {
    let plain = drawing_record(1);
    let mut with_block = drawing_record(1);
    with_block.block_patches = vec![block_patch(3, None, Some(block_row(3, "B1", &[1])))];
    assert!(
        with_block.approx_bytes() > plain.approx_bytes(),
        "a retained block row must be accounted for"
    );

    let mut more_members = with_block.clone();
    more_members.block_patches[0]
        .after
        .as_mut()
        .unwrap()
        .definition
        .entities
        .extend([EntityId(2), EntityId(3)]);
    assert!(more_members.approx_bytes() > with_block.approx_bytes());

    let mut longer_name = with_block.clone();
    longer_name.block_patches[0]
        .after
        .as_mut()
        .unwrap()
        .metadata
        .as_mut()
        .unwrap()
        .name = "B".repeat(128);
    assert!(longer_name.approx_bytes() > with_block.approx_bytes());
}
pub(crate) fn layer_row(id: u128, name: &str, frozen: bool) -> cad_db::LayerRow {
    cad_db::LayerRow {
        layer: cad_db::Layer {
            id: LayerId(id),
            name: name.into(),
            visible: !frozen,
        },
        attributes: cad_db::LayerAttributes {
            frozen,
            ..Default::default()
        },
    }
}
/// A layer-only record is a complete undo step: the row plus its attributes is
/// the whole edit, so no entity patch is required.
#[test]
pub(crate) fn layer_only_record_is_accepted_and_round_trips() {
    let mut history = History::default();
    let record = DrawingUndoRecord {
        transaction: TransactionId(12),
        label: "freeze layer".into(),
        patches: Vec::new(),
        block_patches: Vec::new(),
        layer_patches: vec![layer_patch(
            LayerId(3),
            Some(layer_row(3, "WALLS", false)),
            Some(layer_row(3, "WALLS", true)),
        )],
        style_patches: Vec::new(),
        dim_style_patches: Vec::new(),
        mleader_style_patches: Vec::new(),
        layout_patches: Vec::new(),
        merge_key: None,
    };
    history.record_drawing(record.clone()).unwrap();
    assert_eq!(history.undo_depth(), 1);
    assert!(
        history.used_bytes() > std::mem::size_of::<DrawingUndoRecord>(),
        "the retained layer rows are accounted for"
    );

    let back = history.begin_drawing_undo().unwrap();
    assert_eq!(back.record, record, "the layer patch is retained verbatim");
    history.finish_drawing().unwrap();
    let forward = history.begin_drawing_redo().unwrap();
    assert_eq!(forward.record, record);
    history.finish_drawing().unwrap();
    assert_eq!(history.undo_depth(), 1);
}
#[test]
pub(crate) fn layer_patch_without_a_before_or_after_state_is_rejected() {
    let mut history = History::default();
    let mut record = drawing_record(1);
    record.layer_patches = vec![layer_patch(LayerId(3), None, None)];
    assert!(matches!(
        history.record_drawing(record),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());
}
#[test]
pub(crate) fn duplicate_layer_ids_are_rejected() {
    let mut history = History::default();
    let mut record = drawing_record(1);
    record.layer_patches = vec![
        layer_patch(LayerId(3), None, Some(layer_row(3, "A", false))),
        layer_patch(LayerId(3), None, Some(layer_row(3, "B", false))),
    ];
    assert!(matches!(
        history.record_drawing(record),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());
}
/// Layer rows are never coalesced: merging an attribute write into an earlier
/// record could silently drop or reorder it, so a merge key is refused outright
/// and the existing history stays byte-for-byte unchanged.
#[test]
pub(crate) fn merge_key_with_layer_patches_is_refused_without_touching_history() {
    let mut history = History::default();
    history.record_drawing(drawing_record(1)).unwrap();
    let bytes = history.used_bytes();

    let mut merged = drawing_record(2);
    merged.merge_key = Some("drag".into());
    merged.layer_patches = vec![layer_patch(
        LayerId(3),
        Some(layer_row(3, "WALLS", false)),
        Some(layer_row(3, "WALLS", true)),
    )];

    assert!(matches!(
        history.record_drawing(merged),
        Err(CadError::InvalidInput(_))
    ));
    assert_eq!(history.undo_depth(), 1, "no record was merged or added");
    assert_eq!(history.used_bytes(), bytes);
    assert!(!history.can_redo());
}
/// A layout row carrying one plot settings record, keyed to the row id.
pub(crate) fn layout_table_row(id: u128, name: &str, paper: &str) -> cad_db::LayoutRow {
    cad_db::LayoutRow {
        layout: cad_db::Layout {
            id: LayoutId(id),
            name: name.into(),
            viewports: Vec::new(),
        },
        plot: Some(cad_db::PlotSettingsRecord {
            layout: LayoutId(id),
            paper_size_name: paper.into(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins: cad_db::PlotMargins::uniform(5.0),
            rotation: cad_db::PlotRotation::None,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: cad_db::PlotType::Layout,
            paper_units: cad_db::PlotPaperUnits::Millimeters,
            device_name: None,
            plot_style_sheet: None,
            page_setup_name: None,
            provenance: cad_db::PlotProvenance::Imported,
        }),
    }
}
/// A layout-only record is a complete undo step: the row plus its plot settings
/// is the whole edit, so no entity patch is required, and its bytes are counted.
#[test]
pub(crate) fn layout_only_record_is_accepted_and_round_trips() {
    let mut history = History::default();
    let record = DrawingUndoRecord {
        transaction: TransactionId(30),
        label: "create layout".into(),
        patches: Vec::new(),
        block_patches: Vec::new(),
        layer_patches: Vec::new(),
        style_patches: Vec::new(),
        dim_style_patches: Vec::new(),
        mleader_style_patches: Vec::new(),
        layout_patches: vec![layout_patch(
            LayoutId(7),
            None,
            Some(layout_table_row(7, "SheetLayout", "ISO_A4")),
        )],
        merge_key: None,
    };
    assert!(
        record.approx_bytes()
            > std::mem::size_of::<DrawingUndoRecord>()
                + std::mem::size_of::<cad_db::LayoutRow>()
                + "SheetLayout".len()
                + "ISO_A4".len(),
        "the layout name and paper size are accounted for"
    );
    history.record_drawing(record.clone()).unwrap();
    assert_eq!(history.undo_depth(), 1);
    assert_eq!(history.used_bytes(), record.approx_bytes());

    let back = history.begin_drawing_undo().unwrap();
    assert_eq!(back.record, record, "the layout patch is retained verbatim");
    history.finish_drawing().unwrap();
    let forward = history.begin_drawing_redo().unwrap();
    assert_eq!(forward.record, record);
    history.finish_drawing().unwrap();
    assert_eq!(history.undo_depth(), 1);
}
#[test]
pub(crate) fn layout_patch_without_a_before_or_after_state_is_rejected() {
    let mut history = History::default();
    let mut record = drawing_record(1);
    record.layout_patches = vec![layout_patch(LayoutId(7), None, None)];
    assert!(matches!(
        history.record_drawing(record),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());
}
#[test]
pub(crate) fn duplicate_layout_ids_are_rejected() {
    let mut history = History::default();
    let mut record = drawing_record(1);
    record.layout_patches = vec![
        layout_patch(LayoutId(7), None, Some(layout_table_row(7, "A", "ISO_A4"))),
        layout_patch(LayoutId(7), None, Some(layout_table_row(7, "B", "ISO_A3"))),
    ];
    assert!(matches!(
        history.record_drawing(record),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());
}
/// Layout rows are never coalesced: merging a layout write into an earlier
/// record could silently drop or reorder it, so a merge key is refused outright
/// and the existing history stays byte-for-byte unchanged.
#[test]
pub(crate) fn merge_key_with_layout_patches_is_refused_without_touching_history() {
    let mut history = History::default();
    history.record_drawing(drawing_record(1)).unwrap();
    let bytes = history.used_bytes();

    let mut merged = drawing_record(2);
    merged.merge_key = Some("drag".into());
    merged.layout_patches = vec![layout_patch(
        LayoutId(7),
        Some(layout_table_row(7, "Sheet", "ISO_A4")),
        Some(layout_table_row(7, "Sheet A", "ISO_A4")),
    )];

    assert!(matches!(
        history.record_drawing(merged),
        Err(CadError::InvalidInput(_))
    ));
    assert_eq!(history.undo_depth(), 1, "no record was merged or added");
    assert_eq!(history.used_bytes(), bytes);
    assert!(!history.can_redo());
}

// ---------------------------------------------------------------------------
// Linetype-table steps
// ---------------------------------------------------------------------------
pub(crate) fn linetype_row(id: u128, name: &str) -> cad_db::LineType {
    cad_db::LineType {
        id: LinetypeId(id),
        name: name.into(),
        pattern: cad_db::LinetypePattern::from_elements([0.5, -0.25]),
        complex: false,
    }
}
/// The linetype row rides beside the record: a step with no entity/table rows is
/// still one real undo step, and undo/redo move the row with it.
#[test]
pub(crate) fn a_linetype_only_step_is_one_undo_step() {
    let mut history = History::default();
    let patch = cad_db::LinetypePatch {
        id: LinetypeId(1),
        before: Some(linetype_row(1, "DASHED")),
        after: Some(linetype_row(1, "DASHED-X")),
    };
    history
        .record_drawing_with_linetypes(
            DrawingUndoRecord::entity_only(TransactionId(9), "rename linetype", Vec::new()),
            vec![patch.clone()],
        )
        .unwrap();
    assert_eq!(history.undo_depth(), 1);
    assert!(history.used_bytes() > 0, "the row is accounted for");

    let back = history.begin_drawing_undo().unwrap();
    assert_eq!(back.linetype_patches, vec![patch.clone()]);
    assert_eq!(back.record.label, "rename linetype");
    history.finish_drawing().unwrap();
    assert!(history.can_redo());

    let forward = history.begin_drawing_redo().unwrap();
    assert_eq!(forward.linetype_patches, vec![patch]);
    history.finish_drawing().unwrap();
    assert_eq!(history.undo_depth(), 1);
}
/// An empty record plus a linetype row is a step; an empty record plus no row is
/// still rejected, exactly like an empty record before this batch existed.
#[test]
pub(crate) fn an_empty_record_needs_a_linetype_row_to_be_a_step() {
    let mut history = History::default();
    assert!(matches!(
        history.record_drawing_with_linetypes(
            DrawingUndoRecord::entity_only(TransactionId(1), "noop", Vec::new()),
            Vec::new(),
        ),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());

    history
        .record_drawing_with_linetypes(
            DrawingUndoRecord::entity_only(TransactionId(1), "rename linetype", Vec::new()),
            vec![cad_db::LinetypePatch {
                id: LinetypeId(1),
                before: None,
                after: Some(linetype_row(1, "DASHED")),
            }],
        )
        .unwrap();
    assert_eq!(history.undo_depth(), 1);
}
/// A linetype patch with no side, a duplicate id, or a merge key is refused and
/// the retained history is untouched.
#[test]
pub(crate) fn malformed_linetype_steps_are_refused() {
    let mut history = History::default();
    let empty = || DrawingUndoRecord::entity_only(TransactionId(2), "rename linetype", Vec::new());

    assert!(matches!(
        history.record_drawing_with_linetypes(
            empty(),
            vec![cad_db::LinetypePatch {
                id: LinetypeId(1),
                before: None,
                after: None,
            }],
        ),
        Err(CadError::InvalidInput(_))
    ));
    assert!(matches!(
        history.record_drawing_with_linetypes(
            empty(),
            vec![
                cad_db::LinetypePatch {
                    id: LinetypeId(1),
                    before: Some(linetype_row(1, "A")),
                    after: Some(linetype_row(1, "B")),
                },
                cad_db::LinetypePatch {
                    id: LinetypeId(1),
                    before: Some(linetype_row(1, "B")),
                    after: Some(linetype_row(1, "C")),
                },
            ],
        ),
        Err(CadError::InvalidInput(_))
    ));

    let mut merged = empty();
    merged.merge_key = Some("drag".into());
    assert!(matches!(
        history.record_drawing_with_linetypes(
            merged,
            vec![cad_db::LinetypePatch {
                id: LinetypeId(1),
                before: Some(linetype_row(1, "A")),
                after: Some(linetype_row(1, "B")),
            }],
        ),
        Err(CadError::InvalidInput(_))
    ));
    assert!(!history.can_undo());
}

// ------------------------------------------------------------------- BIM ---
/// One element with a couple of psets; the strings are what the budget must see.
pub(crate) fn bim_element(name: &str) -> cad_db::BimElement {
    cad_db::BimElement {
        category: Some("IfcWall".into()),
        name: Some(name.into()),
        source: cad_db::BimSource {
            connector: "ifc".into(),
            document_id: Some("doc-1".into()),
            id: Some("2O2Fr$t4X7Zf8Q".into()),
            native_id: Some("22".into()),
        },
        level: Some("level:ifc:doc-1:L1".into()),
        element_type: None,
        material: None,
        psets: vec![cad_db::BimPropertySet {
            name: "Pset_WallCommon".into(),
            properties: vec![cad_db::BimProperty {
                name: "IsExternal".into(),
                value: cad_db::BimValue::Bool(true),
            }],
        }],
        evidence: cad_db::BimEvidence::Declared,
    }
}
pub(crate) fn bim_patch(id: u128, before: &str, after: &str) -> cad_db::BimPatch {
    cad_db::BimPatch {
        id: EntityId(id),
        before: Some(bim_element(before)),
        after: Some(bim_element(after)),
    }
}
pub(crate) fn bim_only_record(transaction: u128, label: &str) -> DrawingUndoRecord {
    DrawingUndoRecord::entity_only(TransactionId(transaction), label, Vec::new())
}

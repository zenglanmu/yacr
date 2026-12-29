
// ---------------------------------------------------------------------------
// Interactive capture: DrawTool option state → DrawIntent::HatchPoints
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hatch_pick_capture_options_serialize_into_the_intent_and_refuse_by_name() {
    use crate::draw_tool::{DrawIntent, DrawTool, DrawToolKind};

    let mut tool = DrawTool::new(DrawToolKind::HatchPick, 0);
    assert_eq!(
        tool.hatch_pick_options()
            .expect("HatchPick owns boundary options")
            .counts(),
        crate::command_id::hatch::HatchPickOptionCounts::default(),
        "fresh capture = whole-drawing discovery, nothing removed or added"
    );
    tool.push_point(p3(1.0, 1.0, 0.0)).unwrap();

    // Boundary Set replaces the set and collapses duplicate refs.
    tool.apply_hatch_pick_option(HatchPickOption::BoundarySet, refs(&[1, 2, 2]))
        .expect("non-empty selection sets the boundary");
    assert_eq!(
        tool.hatch_pick_options().unwrap().counts().boundary_set,
        Some(2),
        "distinct boundary-set entities, not raw ref count"
    );
    tool.apply_hatch_pick_option(HatchPickOption::BoundarySet, refs(&[3]))
        .expect("a second Boundary Set replaces the first");
    assert_eq!(
        tool.hatch_pick_options().unwrap().boundary_set,
        Some(refs(&[3])),
        "replace, not append"
    );

    // Remove / Add append unique refs in selection order.
    tool.apply_hatch_pick_option(HatchPickOption::RemoveBoundaries, refs(&[2]))
        .expect("Remove appends");
    tool.apply_hatch_pick_option(HatchPickOption::RemoveBoundaries, refs(&[2, 3]))
        .expect("Remove dedupes the repeated ref");
    tool.apply_hatch_pick_option(HatchPickOption::AddBoundaries, refs(&[4]))
        .expect("Add appends");
    tool.apply_hatch_pick_option(HatchPickOption::AddBoundaries, refs(&[4]))
        .expect("Add dedupes the repeated ref");
    let counts = tool.hatch_pick_options().unwrap().counts();
    assert_eq!(counts.boundary_set, Some(1));
    assert_eq!(counts.removed, 2);
    assert_eq!(counts.added, 1);

    // The confirmed capture serializes the options exactly onto the intent.
    match tool.intent().expect("one seed + options is a valid intent") {
        DrawIntent::HatchPoints { seeds, options } => {
            assert_eq!(seeds, vec![p3(1.0, 1.0, 0.0)]);
            assert_eq!(options.boundary_set, Some(refs(&[3])));
            assert_eq!(options.excluded, refs(&[2, 3]));
            assert_eq!(options.additions, refs(&[4]));
        }
        other => panic!("expected HatchPoints, got {other:?}"),
    }

    // Undo still drops only the internal point; the options stay.
    tool.undo_last_point().unwrap();
    assert_eq!(
        tool.hatch_pick_options().unwrap().counts(),
        counts,
        "point undo never drops boundary options"
    );

    // An empty selection is a named refusal that changes nothing.
    for (option, code) in [
        (HatchPickOption::BoundarySet, "hatch.set_empty"),
        (HatchPickOption::RemoveBoundaries, "hatch.remove_empty"),
        (HatchPickOption::AddBoundaries, "hatch.add_empty"),
    ] {
        let error = tool
            .apply_hatch_pick_option(option, Vec::new())
            .expect_err("empty selection refuses");
        assert!(format!("{error:?}").contains(code), "{error:?}");
        assert_eq!(
            tool.hatch_pick_options().unwrap().counts(),
            counts,
            "a refusal leaves the capture options untouched"
        );
    }

    // A non-HatchPick tool refuses the option by name and owns no options.
    let mut line = DrawTool::new(DrawToolKind::Line, 0);
    let error = line
        .apply_hatch_pick_option(HatchPickOption::BoundarySet, refs(&[1]))
        .expect_err("LINE is not HatchPick");
    assert!(
        format!("{error:?}").contains("hatch.pick_not_active"),
        "{error:?}"
    );
    assert!(line.hatch_pick_options().is_none());
}

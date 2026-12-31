#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn typed_tolerance_dispatches_a_real_frame() {
    let session = fresh_session();
    session
        .command("TOLERANCE 100 200 0.05|A")
        .expect("the typed TOLERANCE builds one frame");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a drawing is open");
    let entities: Vec<_> = drawing.model_space().into_iter().cloned().collect();
    // The fixture drawing may carry its own entities; the frame is identified by
    // its lower-left corner.
    let borders: Vec<_> = entities
        .iter()
        .filter(|entity| match &entity.geometry {
            SemanticGeometry::Polyline { points, closed, .. } => {
                *closed
                    && points.len() == 4
                    && (points[0].x - 100.0).abs() < 1e-9
                    && (points[0].y - 200.0).abs() < 1e-9
            }
            _ => false,
        })
        .collect();
    assert_eq!(borders.len(), 1, "one border polyline");
    let texts: Vec<&str> = entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text == "0.05" || text == "A" => {
                Some(text.as_str())
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 2, "one TEXT per compartment");
}
#[test]
pub(crate) fn typed_mleader_path_creates_multi_vertex_line_and_spline_leaders() {
    let session = fresh_session();
    session
        .command("MLEADER PATHTYPE LINE PATH 4 0 0 3 4 6 4 10 2 Line note")
        .expect("the typed PATH LINE leader creates");
    session
        .command("MLEADER PATHTYPE SPLINE PATH 4 -20 0 -17 4 -14 4 -10 2 Spline note")
        .expect("the typed PATH SPLINE leader creates");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a drawing is open");
    let leaders: Vec<_> = drawing
        .model_space()
        .into_iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref()),
            _ => None,
        })
        .collect();
    let line = leaders
        .iter()
        .find(|leader| leader.text().string == "Line note")
        .expect("the typed multi-vertex LINE leader");
    assert_eq!(line.lines()[0].points.len(), 4);
    assert_eq!(
        line.lines()[0].path_type,
        MLeaderPathType::StraightLineSegments
    );
    assert_eq!(line.lines()[0].points[0], point(0.0, 0.0));
    assert_eq!(line.lines()[0].points[1], point(3.0, 4.0));
    assert_eq!(line.lines()[0].points[2], point(6.0, 4.0));
    assert!(
        line.lines()[0].points[3].x < 10.0 && line.lines()[0].points[3].x > 0.0,
        "the last vertex is the derived dogleg start, not the landing point: {:?}",
        line.lines()[0].points[3]
    );
    assert!((line.lines()[0].points[3].y - 2.0).abs() < 1e-9);
    assert!(line.display().iter().any(|child| matches!(
        child,
        SemanticGeometry::Polyline { points, .. } if points.len() == 4
    )));

    let spline = leaders
        .iter()
        .find(|leader| leader.text().string == "Spline note")
        .expect("the typed multi-vertex SPLINE leader");
    assert_eq!(spline.lines()[0].points.len(), 4);
    assert_eq!(spline.lines()[0].path_type, MLeaderPathType::Spline);
    assert!(
        spline.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Spline {
                degree: 3,
                control_points,
                ..
            } if control_points == &spline.lines()[0].points
        )),
        "four vertices build a cubic spline through them: {:?}",
        spline.display()
    );

    // A count outside the creation budget is the host's named refusal and
    // writes nothing.
    let revision = drawing.revision();
    drop(controller);
    let error = session
        .command("MLEADER PATH 65 0 0 10 2")
        .expect_err("65 leader points exceed the creation budget");
    assert!(error.contains("mleader.point_budget"), "{error}");
    let controller = session.core.controller.borrow();
    assert_eq!(
        controller.drawing().expect("a drawing is open").revision(),
        revision,
        "the budget refusal wrote nothing"
    );
}

#[test]
pub(crate) fn typed_mleader_content_selects_the_tolerance_kind_and_refuses_an_unknown_block() {
    let session = fresh_session();
    session
        .command("MLEADER CONTENT TOLERANCE 0 0 10 2 |0.05|A|B")
        .expect("the typed tolerance content creates one leader");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a drawing is open");
    assert!(
        drawing
            .model_space()
            .iter()
            .any(|entity| match &entity.geometry {
                SemanticGeometry::MultiLeader(leader) => {
                    *leader.content()
                        == MLeaderContent::Tolerance(cad_domain::MLeaderToleranceContent {
                            text: "|0.05|A|B".into(),
                            height: 0.18,
                        })
                }
                _ => false,
            }),
        "the stored leader carries the tolerance content kind"
    );
    let revision = drawing.revision();
    drop(controller);

    // An unknown block is the command layer's named refusal (the typed line is
    // admitted, the write is not).
    let error = session
        .command("MLEADER CONTENT BLOCK Nope 0 0 10 2")
        .expect_err("an unknown block refuses by name");
    assert!(error.contains("mleader.block_missing"), "{error}");
    // A missing frame text is the tolerance content's own refusal.
    let error = session
        .command("MLEADER CONTENT TOLERANCE 0 0 10 2")
        .expect_err("an empty frame refuses by name");
    assert!(error.contains("mleader.tolerance_text_required"), "{error}");
    let controller = session.core.controller.borrow();
    assert_eq!(
        controller.drawing().expect("a drawing is open").revision(),
        revision,
        "both refusals wrote nothing"
    );
}
#[test]
pub(crate) fn typed_mleader_creates_a_leader_and_refuses_an_unstorable_angle() {
    let session = fresh_session();
    session
        .command("MLEADER 0 0 10 2 Note")
        .expect("the typed MLEADER creates one leader");
    session
        .command("MLEADER DOGLEG 2.5 DOGLEGANGLE 90 ATTACH 1 4 TEXTANGLE PARALLEL -3 1 7 2 Typed")
        .expect("the typed creation options are admitted");
    session
        .command("MLEADER STYLE Standard ANGLE OPTIMIZED 0 0 10 2 Selected")
        .expect("the typed style selector is admitted");
    session
        .command("MLEADER 0 0 10 2")
        .expect("an empty text creates a content-less leader");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a drawing is open");
    let leaders: Vec<_> = drawing
        .model_space()
        .into_iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref()),
            _ => None,
        })
        .collect();
    // The fixture drawing may carry its own entities; the created leaders are
    // identified by their annotation strings.
    let plain = leaders
        .iter()
        .find(|leader| leader.text().string == "Note")
        .expect("the plain typed leader");
    assert!(plain.roots()[0].dogleg_length > 0.0);
    let typed = leaders
        .iter()
        .find(|leader| leader.text().string == "Typed")
        .expect("the leader with the typed options");
    assert_eq!(typed.roots()[0].dogleg_length, 2.5);
    // 90° is `+Y`; `cos(π/2)` leaves a ~6e-17 residue, so compare with tolerance.
    assert!(typed.roots()[0].dogleg_vector.x.abs() < 1e-12);
    assert!((typed.roots()[0].dogleg_vector.y - 1.0).abs() < 1e-12);
    assert_eq!(typed.text().attachment_point, 1);
    assert_eq!(typed.text().left_attachment, 4);
    // The typed mode is the stored snapshot, with the entity override bit.
    assert_eq!(
        typed.style().text_angle_type,
        MLeaderTextAngle::ParallelToLastLeaderLine
    );
    assert_ne!(
        typed.override_mask() & cad_domain::MASK_TEXT_ANGLE,
        0,
        "an entity value that differs from the style's names 0x2000"
    );
    let selected = leaders
        .iter()
        .find(|leader| leader.text().string == "Selected")
        .expect("the leader created from the typed style");
    assert_eq!(selected.style_name(), "Standard");
    assert_eq!(
        selected.style().text_angle_type,
        MLeaderTextAngle::Optimized
    );
    // The empty text is a content-less leader, not a refusal.
    assert!(
        leaders
            .iter()
            .any(|leader| *leader.content() == MLeaderContent::None),
        "the typed line without text creates a content-less leader"
    );
    drop(controller);

    // A numeric angle has no storable mode: refused by name, nothing written.
    let before = {
        let controller = session.core.controller.borrow();
        controller.drawing().expect("a drawing is open").revision()
    };
    for line in [
        "MLEADER TEXTANGLE 2 0 0 10 2 Note",
        "MLEADER TEXTANGLE nan 0 0 10 2 Note",
        "MLEADER TEXTANGLE diagonal 0 0 10 2 Note",
    ] {
        let error = session
            .command(line)
            .expect_err("an unstorable angle is refused by name");
        assert!(
            error.contains("mleader.option_text_angle"),
            "{line}: {error}"
        );
        assert!(error.contains("174"), "{line}: {error}");
    }
    // An unknown style name is refused by name too.
    let error = session
        .command("MLEADER STYLE NoSuchStyle 0 0 10 2 Note")
        .expect_err("an unknown style is refused");
    assert!(error.contains("mleader.style_missing"), "{error}");
    let after = {
        let controller = session.core.controller.borrow();
        controller.drawing().expect("a drawing is open").revision()
    };
    assert_eq!(before, after, "the refusals wrote nothing");
}
#[test]
pub(crate) fn typed_selectors_reach_the_command_layer_with_named_refusals() {
    let session = fresh_session();
    let error = session
        .command("MLEADERALIGN LEFT")
        .expect_err("no multileader is selected");
    assert!(error.contains("mleaderalign.selection"), "{error}");

    let error = session
        .command("-MLEDIT CROSS 0 0")
        .expect_err("no two lines are selected");
    assert!(error.contains("mledit.selection"), "{error}");

    let error = session
        .command("MLEADEREDIT ADD 0 0")
        .expect_err("no multileader is selected");
    assert!(error.contains("mleaderedit.selection"), "{error}");

    let error = session
        .command("TOLERANCE 0 0")
        .expect_err("empty frame text is refused by the command layer");
    assert!(error.contains("tolerance.text"), "{error}");
}
#[test]
pub(crate) fn typed_mleaderedit_text_replaces_the_annotation_in_one_undo_step() {
    let session = fresh_session();
    session
        .command("MLEADER 0 0 10 2 Old")
        .expect("the typed MLEADER creates one leader");
    let (leader_id, before) = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("a drawing is open");
        let entity = drawing
            .model_space()
            .into_iter()
            .find(|entity| {
                matches!(
                    &entity.geometry,
                    SemanticGeometry::MultiLeader(leader) if leader.text().string == "Old"
                )
            })
            .expect("the created leader");
        (entity.id, drawing.revision())
    };
    session
        .select_entities(&[leader_id])
        .expect("select the created leader");

    // The typed line keeps the annotation's spelling (the frontend forwards the
    // `TEXT` tail verbatim; the parser keeps internal spaces).
    session
        .command("MLEADEREDIT TEXT Ground Floor")
        .expect("the typed text edit is admitted");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("a drawing is open");
        let entity = drawing.entity(leader_id).expect("the leader still exists");
        let SemanticGeometry::MultiLeader(leader) = &entity.geometry else {
            panic!("the entity is still a MULTILEADER");
        };
        assert_eq!(leader.text().string, "Ground Floor");
        assert!(
            leader.display().iter().any(|child| matches!(
                child,
                SemanticGeometry::Text { text, .. } if text == "Ground Floor"
            )),
            "the derived display follows the new annotation"
        );
        assert_eq!(
            drawing.revision(),
            cad_domain::Revision(before.0 + 1),
            "one transaction"
        );
    }
    let after_edit = {
        let controller = session.core.controller.borrow();
        controller.drawing().expect("a drawing is open").revision()
    };

    // The same string again is the declared no-op: no revision bump.
    session
        .command("MLEADEREDIT TEXT Ground Floor")
        .expect("the no-op report is admitted");
    {
        let controller = session.core.controller.borrow();
        assert_eq!(
            controller.drawing().expect("a drawing is open").revision(),
            after_edit,
            "a no-op opens no transaction"
        );
    }

    // An empty draft reaches the command layer's named refusal (the parser keeps
    // the empty remainder).
    let error = session
        .command("MLEADEREDIT TEXT")
        .expect_err("an empty annotation text is refused");
    assert!(error.contains("mleaderedit.text"), "{error}");
    let controller = session.core.controller.borrow();
    assert_eq!(
        controller.drawing().expect("a drawing is open").revision(),
        after_edit,
        "the refusal wrote nothing"
    );
}

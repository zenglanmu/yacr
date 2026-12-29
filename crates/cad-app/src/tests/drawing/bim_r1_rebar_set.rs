//! `REBARSET` contracts: distributed round bars in a planar XY set.
//!
//! Split from `bim_r1_rebar.rs` for the file-size limit; the shared fake
//! extruder helpers live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_rebar::{
    app, assert_body, assert_circle, assert_native, assert_refusal, drawing, has_pset, int_in, p,
    real_in, refresh, set_payload, text_in,
};
use super::extrude_profile::with_modeler;
use super::*;

#[test]
fn rebar_set_creates_five_bars_with_identity_on_the_first() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(
            p(0.0, 0.0, 0.0),
            p(4.0, 0.0, 0.0),
            2.0,
            0.1,
            1.0,
            Some("Set A"),
        ),
    )
    .expect("REBARSET");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 5);
    assert_eq!(drawing(&app).entities().count(), 5);
    for (index, object) in outcome.objects.iter().enumerate() {
        let id = EntityId(object.0);
        assert_body(&app, id);
        assert_eq!(
            drawing(&app).bim_element(id).is_some(),
            index == 0,
            "only the first bar carries the set identity"
        );
    }
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("set identity");
    assert_native(element, "rebar_set", "Set A");
    assert_eq!(int_in(element, "Dimensions", "Count"), 5);
    assert!((real_in(element, "Dimensions", "BarLength") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Diameter") - 0.1).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Radius") - 0.05).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Spacing") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "DistributionLength") - 4.0).abs() < 1e-12);
    let volume = 5.0 * std::f64::consts::PI * 0.05 * 0.05 * 2.0;
    assert!((real_in(element, "Dimensions", "Volume") - volume).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "rebar_set");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Set A");
    for (key, expected) in [
        ("StartX", 0.0),
        ("StartY", 0.0),
        ("EndX", 4.0),
        ("EndY", 0.0),
    ] {
        assert!((real_in(element, "Identity Data", key) - expected).abs() < 1e-12);
    }
    assert!(!has_pset(element, "Level"));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "rebarset.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("5 bars, spacing 1, diameter 0.1"),
        "{message}"
    );

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 5);
        for (index, call) in calls.iter().enumerate() {
            assert_eq!(call.curves, 1, "one circular section per bar");
            assert_eq!(call.direction, p(0.0, 1.0, 0.0), "horizontal left normal");
            assert!((call.distance - 2.0).abs() < 1e-12);
            assert_circle(
                &call.profile[0],
                p(index as f64, 0.0, 0.0),
                p(0.0, 1.0, 0.0),
                0.05,
            );
        }
    }

    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(drawing(&app).entities().count(), 0);
    assert!(drawing(&app).bim_element(id).is_none());
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert_eq!(drawing(&app).entities().count(), 5);
    assert!(drawing(&app).bim_element(id).is_some());
}

#[test]
fn rebar_set_rounds_the_count_down_and_uses_the_left_normal() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    // D = 3.5, spacing 1 -> floor(3.5) + 1 = 4 bars.
    let first = execute(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(p(0.0, 0.0, 0.0), p(3.5, 0.0, 0.0), 1.0, 0.2, 1.0, None),
    )
    .expect("REBARSET");
    assert_eq!(first.objects.len(), 4);
    // D = 0.3, spacing 0.1 -> 4 bars; the epsilon absorbs 0.3 / 0.1 < 3.
    let second = execute(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(p(0.0, 0.0, 0.0), p(0.0, 0.3, 0.0), 1.0, 0.2, 0.1, None),
    )
    .expect("REBARSET");
    assert_eq!(second.objects.len(), 4);
    assert_eq!(drawing(&app).revision(), Revision(2));
    assert_eq!(drawing(&app).entities().count(), 8);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 8);
        // Distribution along +Y -> horizontal left normal (-1, 0, 0).
        assert_eq!(calls[4].direction, p(-1.0, 0.0, 0.0));
        assert_circle(
            &calls[4].profile[0],
            p(0.0, 0.0, 0.0),
            p(-1.0, 0.0, 0.0),
            0.1,
        );
        assert_circle(
            &calls[5].profile[0],
            p(0.0, 0.1, 0.0),
            p(-1.0, 0.0, 0.0),
            0.1,
        );
    }
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(first.objects[0].0))
            .and_then(|element| element.name.as_deref()),
        Some("RebarSet 1")
    );
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(second.objects[0].0))
            .and_then(|element| element.name.as_deref()),
        Some("RebarSet 2")
    );
}

#[test]
fn rebar_set_refuses_more_than_the_bar_cap_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    // D = 512, spacing 1 -> 513 bars, one more than the supported maximum.
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(p(0.0, 0.0, 0.0), p(512.0, 0.0, 0.0), 1.0, 0.1, 1.0, None),
        "rebarset.count",
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        0,
        "cap refusal calls no modeler"
    );
    assert_eq!(drawing(&app).revision(), Revision(0));
    assert_eq!(drawing(&app).entities().count(), 0);
}

#[test]
fn rebar_set_refuses_invalid_parameters_and_payload_before_any_write() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    for (payload, marker) in [
        (
            set_payload(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 1.0, 0.1, 1.0, None),
            "rebarset.length",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.0, 0.1, 1.0, None),
            "rebarset.bar_length",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.0, 1.0, None),
            "rebarset.diameter",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, 0.0, None),
            "rebarset.spacing",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, f64::NAN, None),
            "rebarset.spacing",
        ),
        (
            set_payload(p(f64::NAN, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, 1.0, None),
            "rebarset.point",
        ),
        (
            set_payload(p(0.0, 0.0, 1.0), p(2.0, 0.0, 1.0), 1.0, 0.1, 1.0, None),
            "rebarset.plane",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, 1.0, Some(" ")),
            "rebarset.name",
        ),
        (CommandPayload::None, "rebarset.payload"),
    ] {
        assert_refusal(&mut app, &mut session, CommandId::RebarSet, payload, marker);
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "no modeler call on refusal"
    );
}

//! HATCH boundary association (minor 64): creation records the source entities
//! that actually built each loop, and the record is provenance only (no
//! automatic boundary update).

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{hatch_app, run, square, the_hatch};
use super::hatch_internal_point::{point_app, run_point};
use crate::command_id::hatch::HatchPickOptions;
use crate::selection::model_ref;

fn refs(ids: &[u128]) -> Vec<SelectionRef> {
    ids.iter()
        .map(|id| model_ref(DocumentId(1), EntityId(*id)))
        .collect()
}

fn options(
    boundary_set: Option<&[u128]>,
    excluded: &[u128],
    additions: &[u128],
) -> HatchPickOptions {
    HatchPickOptions {
        boundary_set: boundary_set.map(refs),
        excluded: refs(excluded),
        additions: refs(additions),
    }
}

fn run_points(
    app: &mut Application,
    session: &mut SessionState,
    seeds: &[Point3],
    options: HatchPickOptions,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Hatch,
        CommandPayload::HatchPoints {
            seeds: seeds.to_vec(),
            options,
        },
    )
}

fn line(id: u128, x0: f64, y0: f64, x1: f64, y1: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Line {
            start: p3(x0, y0, 0.0),
            end: p3(x1, y1, 0.0),
        },
    )
}

#[test]
fn selecting_closed_entities_records_one_association_path_per_loop() {
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 3.0, 7.0, 0.0)]);
    run(&mut app, &mut session, &[1, 2]).expect("HATCH succeeds");
    let hatch = the_hatch(&app);
    let assoc = hatch.assoc().expect("boundary association recorded");
    assert_eq!(assoc.paths().len(), 2);
    assert_eq!(assoc.paths()[0].loop_index, 0);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);
    assert_eq!(assoc.paths()[1].loop_index, 1);
    assert_eq!(assoc.paths()[1].boundaries, vec![EntityId(2)]);
}

#[test]
fn a_stitched_line_loop_records_every_edge_entity() {
    let (mut app, mut session) = hatch_app(vec![
        line(10, 0.0, 0.0, 10.0, 0.0),
        line(11, 10.0, 0.0, 10.0, 10.0),
        line(12, 10.0, 10.0, 0.0, 10.0),
        line(13, 0.0, 10.0, 0.0, 0.0),
    ]);
    run(&mut app, &mut session, &[10, 11, 12, 13]).expect("HATCH succeeds");
    let hatch = the_hatch(&app);
    let assoc = hatch.assoc().expect("boundary association recorded");
    assert_eq!(assoc.paths().len(), 1, "four edges form one loop");
    assert_eq!(assoc.paths()[0].loop_index, 0);
    let recorded: std::collections::BTreeSet<u128> =
        assoc.paths()[0].boundaries.iter().map(|id| id.0).collect();
    assert_eq!(
        recorded,
        std::collections::BTreeSet::from([10, 11, 12, 13]),
        "every stitched edge entity is associated"
    );
}

#[test]
fn pick_points_options_associate_only_the_final_source_entities() {
    // Boundary set: discovery is restricted to entity 1 -> only [1].
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 3.0, 7.0, 0.0)]);
    run_points(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(Some(&[1]), &[], &[]),
    )
    .expect("pick points with boundary set succeeds");
    let assoc = the_hatch(&app).assoc().expect("association");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);

    // Excluded island: discovery runs without entity 2 -> the excluded entity
    // is not associated.
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 3.0, 7.0, 0.0)]);
    run_points(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[2], &[]),
    )
    .expect("pick points with removed boundary succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "the excluded island is gone");
    let assoc = hatch.assoc().expect("association");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);
    assert!(
        !assoc
            .paths()
            .iter()
            .any(|path| path.boundaries.contains(&EntityId(2))),
        "the excluded entity must not be associated"
    );

    // Added boundary: the added closed shape is a final loop source.
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(3, 20.0, 24.0, 0.0)]);
    run_points(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[], &[3]),
    )
    .expect("pick points with added boundary succeeds");
    let hatch = the_hatch(&app);
    let assoc = hatch.assoc().expect("association");
    assert_eq!(assoc.paths().len(), 2);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);
    assert_eq!(assoc.paths()[1].loop_index, 1);
    assert_eq!(assoc.paths()[1].boundaries, vec![EntityId(3)]);
}

#[test]
fn hatchpoint_records_the_discovered_boundary_association() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(1, 0.0, 10.0, 0.0).1)]);
    run_point(&mut app, &mut session, p3(1.0, 1.0, 0.0)).expect("HATCHPOINT succeeds");
    let hatch = the_hatch(&app);
    let assoc = hatch.assoc().expect("association");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);
}

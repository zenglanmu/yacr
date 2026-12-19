//! The multi-candidate pickbox query (`pick_candidates_at_screen`).
//!
//! These pin the contract selection cycling depends on: every distinct object
//! under one pickbox is offered, nearest first; the first candidate **is** the
//! single-hit result; exclusion is not a skip; the list is bounded and says so;
//! and a pixel that cannot produce a ray is a refusal, never an empty list.

#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing of vertical lines, one per `(x, z)` pair, all on the visible
/// layer `0`. Each line spans `y ∈ [-1, 1]` at its own depth, so lines with the
/// same `x` overlap in the top view and two distinct objects can be asked for.
fn lines_at(points: &[(f64, f64)]) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (index, (x, z)) in points.iter().enumerate() {
        builder
            .insert_entity(model_entity(
                1 + index as u128,
                SemanticGeometry::Line {
                    start: p(*x, -1.0, *z),
                    end: p(*x, 1.0, *z),
                },
                index as i64,
            ))
            .unwrap();
    }
    builder.finish().unwrap()
}

/// The centre pixel of the standard 800×600 viewport: the world origin column in
/// the default top view (eye `z = 1000` looking down `-z`).
fn centre(size: [f64; 2]) -> [f64; 2] {
    [size[0] * 0.5, size[1] * 0.5]
}

/// Query the centre pixel with no overrides, no hidden set and no vendor store.
fn candidates_at_centre(database: &DrawingDatabase) -> PickCandidates {
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    pick_candidates_at_screen(
        database,
        DocumentId(1),
        &camera,
        centre(size),
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &LayerOverrideSet::new(),
        &crate::SelectionSet::new(),
        None,
    )
    .expect("the centre pixel always produces a pick ray")
}

#[test]
pub(crate) fn overlapping_objects_are_all_offered_nearest_first() {
    // Three distinct entities stacked at the same screen column. The single-hit
    // path returns only the topmost one; the candidate query must return all
    // three, ordered by the single path's own ranking (closest first).
    let db = lines_at(&[(0.0, 0.0), (0.0, 5.0), (0.0, 2.0)]);
    let result = candidates_at_centre(&db);
    let entities: Vec<EntityId> = result
        .candidates
        .iter()
        .map(|hit| hit.source.entity)
        .collect();
    // `z = 5` is nearest the eye at `z = 1000`, then `z = 2`, then `z = 0`.
    assert_eq!(
        entities,
        vec![EntityId(2), EntityId(3), EntityId(1)],
        "every overlapping object is a candidate, nearest first"
    );
    assert!(
        !result.truncated,
        "three candidates are well under the bound"
    );
    assert!(
        result.skipped.is_empty(),
        "three pickable lines skip nothing"
    );
    assert!(
        result.candidates[0].distance < result.candidates[1].distance
            && result.candidates[1].distance < result.candidates[2].distance,
        "the order is the real ray distance, not catalogue order"
    );
}

#[test]
pub(crate) fn objects_outside_the_pickbox_are_not_candidates() {
    // A line at `x = 50` is 50 world units off the centre column and far outside
    // any pickbox, so only the overlapping object is a candidate. The query must
    // not pad the list with nearby-but-unpicked geometry.
    let db = lines_at(&[(0.0, 0.0), (50.0, 0.0)]);
    let result = candidates_at_centre(&db);
    assert_eq!(result.candidates.len(), 1);
    assert_eq!(result.candidates[0].source.entity, EntityId(1));
    assert!(result.skipped.is_empty());
}

#[test]
pub(crate) fn a_single_object_yields_exactly_the_single_hit() {
    let db = lines_at(&[(0.0, 0.0)]);
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    let report = pick_at_screen(
        &db,
        DocumentId(1),
        &camera,
        centre(size),
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
    )
    .unwrap()
    .hit
    .expect("the single-hit path finds the line");
    let result = candidates_at_centre(&db);
    assert_eq!(result.candidates.len(), 1);
    assert_eq!(
        result.candidates[0], report,
        "candidates[0] is the single-hit result byte for byte (identity, point, \
         distance, offset, precision and sub-element)"
    );
}

#[test]
pub(crate) fn the_candidate_query_leaves_the_single_hit_report_unchanged() {
    // The whole point of the new query is that it is **additive**: the
    // `PickReport` hover and click consume still carries exactly one hit, and
    // that hit is the candidate list's first entry. Nothing about the old
    // contract (one closest hit + the skipped list) moves.
    let db = lines_at(&[(0.0, 0.0), (0.0, 5.0), (0.0, 2.0)]);
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    let report = pick_at_screen(
        &db,
        DocumentId(1),
        &camera,
        centre(size),
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
    )
    .unwrap();
    let result = candidates_at_centre(&db);
    assert_eq!(
        report.hit.as_ref(),
        result.candidates.first(),
        "the single hit is the first candidate, never a second ranking"
    );
    assert_eq!(
        report.skipped, result.skipped,
        "the skipped list is the same list, with the same stable reasons"
    );
    assert_eq!(
        result.candidates.len(),
        3,
        "the report has one hit while the query has three candidates"
    );
}

#[test]
pub(crate) fn empty_space_offers_no_candidates() {
    let db = lines_at(&[(0.0, 0.0)]);
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    let result = pick_candidates_at_screen(
        &db,
        DocumentId(1),
        &camera,
        [2.0, 2.0],
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &LayerOverrideSet::new(),
        &crate::SelectionSet::new(),
        None,
    )
    .unwrap();
    assert!(result.candidates.is_empty());
    assert!(result.skipped.is_empty());
    assert!(
        !result.truncated,
        "an empty result is complete, not a truncated one"
    );
}

#[test]
pub(crate) fn a_hidden_layer_removes_every_candidate() {
    // The one visibility predicate hover and click use: a temporarily hidden
    // layer's objects are not candidates at all, and exclusion is not a skip.
    let db = lines_at(&[(0.0, 0.0), (0.0, 5.0)]);
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    let shown = candidates_at_centre(&db);
    assert_eq!(shown.candidates.len(), 2);
    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(0), false);
    let result = pick_candidates_at_screen(
        &db,
        DocumentId(1),
        &camera,
        centre(size),
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &hidden,
        &crate::SelectionSet::new(),
        None,
    )
    .unwrap();
    assert!(
        result.candidates.is_empty(),
        "an entity on a hidden layer must not be a candidate"
    );
    assert!(
        result.skipped.is_empty(),
        "exclusion is not a skip: the ref is simply not a candidate"
    );
}

#[test]
pub(crate) fn the_candidate_list_is_bounded_and_reports_truncation() {
    // Twenty coincident-in-projection lines: far more than one pickbox should
    // ever cycle. The query keeps the nearest sixteenth and says it truncated
    // instead of pretending the list is complete.
    let offsets: Vec<f64> = (0..20).map(|index| index as f64 * 0.5).collect();
    let db = lines_at(&offsets.iter().map(|z| (0.0, *z)).collect::<Vec<_>>());
    let result = candidates_at_centre(&db);
    assert_eq!(result.candidates.len(), MAX_SELECTION_CYCLE_CANDIDATES);
    assert!(
        result.truncated,
        "dropping the tail is reported, never silent"
    );
    let nearest = *offsets.last().expect("twenty offsets");
    assert!(
        (result.candidates[0].distance - (1000.0 - nearest)).abs() < 1e-6,
        "the kept candidates are the nearest ones"
    );
}

#[test]
pub(crate) fn an_invalid_pixel_is_refused_not_an_empty_list() {
    // An empty list would read as "nothing is here"; a pixel that cannot produce
    // a ray is a refusal, exactly like the single-hit funnel.
    let db = lines_at(&[(0.0, 0.0)]);
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    let non_finite = pick_candidates_at_screen(
        &db,
        DocumentId(1),
        &camera,
        [f64::NAN, 0.0],
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &LayerOverrideSet::new(),
        &crate::SelectionSet::new(),
        None,
    );
    assert!(
        matches!(non_finite, Err(CadError::InvalidInput(_))),
        "a non-finite pixel is refused, not reported as empty"
    );
    let degenerate = pick_candidates_at_screen(
        &db,
        DocumentId(1),
        &camera,
        [0.0, 0.0],
        [0.0, 0.0],
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &LayerOverrideSet::new(),
        &crate::SelectionSet::new(),
        None,
    );
    assert!(
        matches!(degenerate, Err(CadError::InvalidInput(_))),
        "a degenerate viewport is refused, not reported as empty"
    );
}

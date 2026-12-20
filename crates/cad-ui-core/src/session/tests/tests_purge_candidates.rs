//! The purge-candidate host read (`cad_purge_candidates` /
//! `kind: "purgeCandidates"`) and the typed per-name `PURGE <KIND> <name>...`
//! grammar.
//!
//! The candidate read answers the eight real categories with purgeability and
//! stable refusal codes; the typed command removes only the named rows (whole
//! categories keep their syntax). Contract level: no GUI, no GPU.

use super::super::*;
use super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn layer_names(session: &CadSession) -> Vec<String> {
    let drawing = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document is open");
    drawing.layers().map(|layer| layer.name.clone()).collect()
}

#[test]
fn the_purge_candidates_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    assert_eq!(
        HostReadRequest::PurgeCandidates.kind(),
        crate::purge::PURGE_CANDIDATES_KIND
    );
    assert_eq!(
        serde_json::to_value(&HostReadRequest::PurgeCandidates).unwrap(),
        serde_json::json!({ "kind": "purgeCandidates" })
    );
    let decoded: HostReadRequest =
        serde_json::from_value(serde_json::json!({ "kind": "purgeCandidates" })).expect("decode");
    assert_eq!(decoded, HostReadRequest::PurgeCandidates);
    let answer = HostReadAnswer::PurgeCandidates(crate::purge::PurgeCandidatesResponse::default());
    assert!(matches!(answer, HostReadAnswer::PurgeCandidates(_)));
    assert_eq!(
        no_seam_refusal(&HostReadRequest::PurgeCandidates),
        crate::purge::PURGE_CANDIDATES_UNSUPPORTED
    );
    assert_eq!(
        crate::purge::PURGE_CANDIDATES_UNSUPPORTED,
        "unsupported-runtime: purgeCandidates"
    );
}

#[test]
fn the_session_projects_real_candidates_with_purgeability_and_reasons() {
    let session = fresh_session();
    session
        .command("-LAYER MAKE UNUSED")
        .expect("create an unused layer");
    let answer = session.purge_candidates();
    assert!(answer.revision > 0, "the demo document has a revision");

    let layers: Vec<_> = answer
        .candidates
        .iter()
        .filter(|row| row.kind == crate::purge::PurgeCandidateKind::Layer)
        .collect();
    let zero = layers
        .iter()
        .find(|row| row.name == "0")
        .expect("layer 0 is listed");
    assert!(!zero.purgeable);
    assert_eq!(zero.reason.as_deref(), Some("layer.default_undeletable"));
    let walls = layers
        .iter()
        .find(|row| row.name == "WALLS")
        .expect("WALLS is listed");
    assert!(!walls.purgeable);
    assert_eq!(walls.reason.as_deref(), Some("layer.in_use"));
    let unused = layers
        .iter()
        .find(|row| row.name == "UNUSED")
        .expect("the new layer is listed");
    assert!(unused.purgeable);
    assert_eq!(unused.reason, None);

    // The default Standard rows of the DIMSTYLE/MLEADERSTYLE tables are reported
    // with their own stable refusal codes.
    let dim_standard = answer
        .candidates
        .iter()
        .find(|row| {
            row.kind == crate::purge::PurgeCandidateKind::DimStyle && row.name == "Standard"
        })
        .expect("the DIMSTYLE Standard row is listed");
    assert!(!dim_standard.purgeable);
    assert_eq!(
        dim_standard.reason.as_deref(),
        Some("dimstyle.standard_undeletable")
    );
    let mleader_standard = answer
        .candidates
        .iter()
        .find(|row| {
            row.kind == crate::purge::PurgeCandidateKind::MLeaderStyle && row.name == "Standard"
        })
        .expect("the MLEADERSTYLE Standard row is listed");
    assert!(!mleader_standard.purgeable);
    assert_eq!(
        mleader_standard.reason.as_deref(),
        Some("mleaderstyle.standard_undeletable")
    );

    // Order is stable: category rank (block, dimstyle, group, layer, linetype,
    // material, mleaderstyle, style) then name.
    let mut sorted = answer.candidates.clone();
    sorted.sort_by(|left, right| {
        let rank = |kind| match kind {
            crate::purge::PurgeCandidateKind::Block => 0u8,
            crate::purge::PurgeCandidateKind::DimStyle => 1,
            crate::purge::PurgeCandidateKind::Group => 2,
            crate::purge::PurgeCandidateKind::Layer => 3,
            crate::purge::PurgeCandidateKind::Linetype => 4,
            crate::purge::PurgeCandidateKind::Material => 5,
            crate::purge::PurgeCandidateKind::MLeaderStyle => 6,
            crate::purge::PurgeCandidateKind::Style => 7,
        };
        rank(left.kind)
            .cmp(&rank(right.kind))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.name.cmp(&right.name))
    });
    assert_eq!(answer.candidates, sorted);

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::PurgeCandidates)
        .expect("session serves the request");
    assert_eq!(
        routed,
        crate::host_read::HostReadAnswer::PurgeCandidates(answer)
    );
}

#[test]
fn typed_named_purge_removes_only_the_named_unused_layer() {
    let session = fresh_session();
    session.command("-LAYER MAKE UNUSED").expect("create layer");
    session
        .command("-LAYER MAKE UNUSED_TWO")
        .expect("create layer");
    let before = layer_names(&session);
    assert!(before.contains(&"UNUSED".to_string()));
    assert!(before.contains(&"UNUSED_TWO".to_string()));

    session
        .command("PURGE LAYER UNUSED")
        .expect("a named unused layer is purged");
    let after = layer_names(&session);
    assert!(!after.contains(&"UNUSED".to_string()), "{after:?}");
    assert!(
        after.contains(&"UNUSED_TWO".to_string()),
        "only the named layer is touched: {after:?}"
    );
    assert!(after.contains(&"0".to_string()));
}

#[test]
fn named_purge_keeps_quoted_names_with_spaces_and_skips_nothing_else() {
    let session = fresh_session();
    session
        .command("-LAYER MAKE \"My Layer\"")
        .expect("create a layer whose name contains a space");
    assert!(layer_names(&session).contains(&"My Layer".to_string()));

    session
        .command("PURGE LAYER \"My Layer\"")
        .expect("the quoted name reaches the host verbatim");
    assert!(!layer_names(&session).contains(&"My Layer".to_string()));
}

#[test]
fn named_purge_refuses_unknown_in_use_and_the_default_layer() {
    let session = fresh_session();
    // In-use WALLS and the default layer both stay, the command still reports
    // per-name refusals through diagnostics rather than failing to parse.
    session
        .command("PURGE LAYER WALLS")
        .expect("a named refusal is a recorded diagnostic");
    session
        .command("PURGE LAYER 0")
        .expect("the default layer is refused by name");
    session
        .command("PURGE LAYER NOPE")
        .expect("an unknown name is refused by name");
    let names = layer_names(&session);
    assert!(names.contains(&"0".to_string()));
    assert!(names.contains(&"WALLS".to_string()));
    assert!(!names.contains(&"NOPE".to_string()));
}

#[test]
fn invalid_purge_grammar_stays_refused() {
    let session = fresh_session();
    for line in [
        "PURGE WIDGET",
        "PURGE ALL",
        "PURGE LAYER \"unterminated",
        "PURGE BLOCKISH NAME",
    ] {
        let error = session.command(line).expect_err("outside the grammar");
        assert!(error.contains("invalid PURGE argument"), "{line}: {error}");
    }
    // The whole-kind syntax stays admitted (the fresh demo removes nothing here).
    session
        .command("PURGE BLOCK")
        .expect("whole-kind stays valid");
    session
        .command("PURGE LINETYPE")
        .expect("whole-kind stays valid");
    session
        .command("PURGE STYLE")
        .expect("whole-kind stays valid");
    session
        .command("PURGE DIMSTYLE")
        .expect("whole-kind stays valid");
    session
        .command("PURGE MLEADERSTYLE")
        .expect("whole-kind stays valid");
    session
        .command("PURGE MATERIAL")
        .expect("whole-kind stays valid");
    session
        .command("PURGE GROUP")
        .expect("whole-kind stays valid");
}

#[test]
fn typed_group_purge_refuses_a_group_that_holds_members() {
    let session = fresh_session();
    session
        .command("SELECTALL")
        .expect("the demo document's entities are selectable");
    session
        .command("GROUP CREATE USED_GRP")
        .expect("SELECTALL captures a non-empty group");
    let answer = session.purge_candidates();
    let group = answer
        .candidates
        .iter()
        .find(|row| row.kind == crate::purge::PurgeCandidateKind::Group && row.name == "USED_GRP")
        .expect("the new group is listed as a purge candidate");
    assert!(!group.purgeable);
    assert_eq!(group.reason.as_deref(), Some("group.in_use"));

    // A named refusal is a diagnostic, not a hard error: the group and its
    // members stay.
    session
        .command("PURGE GROUP USED_GRP")
        .expect("a member-holding group is a per-object refusal");
    let drawing = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document is open");
    assert!(drawing.group_by_name("USED_GRP").is_some());
}

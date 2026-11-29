#![allow(unused_imports, unused_macros)]
use super::*;

/// B2: when the entity-level and per-line arrowhead handles disagree, both are
/// named; neither is silently chosen.
#[test]
pub(crate) fn entity_and_per_line_arrowhead_handles_that_disagree_are_both_named() {
    let (doc, mut ml) = mleader_with_style();
    ml.arrowhead_handle = Some(acadrust::types::Handle::new(0x2A));
    ml.context.leader_roots[0].lines[0].arrowhead_handle = Some(acadrust::types::Handle::new(0x2B));
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (_, completeness) = builder.multileader_semantics(&ml);

    let Completeness::Partial(reasons) = completeness else {
        panic!("expected Partial, got {completeness:?}");
    };
    assert!(
        reasons.iter().any(|reason| reason.contains("handle 2A")
            && reason.contains("handle(s) 2B")
            && reason.contains("disagree")),
        "{reasons:?}"
    );
}

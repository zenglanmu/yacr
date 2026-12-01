#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn merge(
    out: &mut DisplayRepresentation,
    seen: &mut BTreeSet<(String, String, Option<ObjectId>)>,
    rep: DisplayRepresentation,
) {
    out.completeness = weaker(&out.completeness, &rep.completeness);
    for diagnostic in rep.diagnostics {
        push_unique_diagnostic(out, seen, diagnostic);
    }
    out.fragments.extend(rep.fragments);
}
pub(crate) fn weaker(a: &Completeness, b: &Completeness) -> Completeness {
    fn rank(c: &Completeness) -> u8 {
        match c {
            Completeness::Complete => 3,
            Completeness::Partial(_) => 1,
            Completeness::Missing(_) => 0,
            Completeness::Unverified => 2,
        }
    }
    if rank(a) <= rank(b) {
        a.clone()
    } else {
        b.clone()
    }
}

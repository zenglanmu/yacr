#![allow(unused_imports, unused_macros)]
use super::*;

/// Append one leader line to the first root, ending on that root's dogleg
/// vertex.
pub(crate) fn add_leader_line(
    leader: &MultiLeaderGeometry,
    arrow: Point3,
) -> CadResult<MultiLeaderGeometry> {
    if !is_finite_point(arrow) {
        return Err(invalid(
            "mleaderedit",
            "arrow",
            "the new leader arrow position must be finite",
        ));
    }
    if leader.style().path_type == cad_domain::MLeaderPathType::Invisible {
        return Err(unsupported(
            "mleaderedit",
            "path_type",
            "the resolved leader style draws no leader line (invisible path type), so a new \
             line would never be displayed",
        ));
    }
    let first_root = leader
        .lines()
        .iter()
        .find(|line| line.root_index == 0)
        .ok_or_else(|| {
            unsupported(
                "mleaderedit",
                "no_line",
                "the multileader has no leader line on its first root to extend",
            )
        })?;
    let connection = *first_root.points.last().ok_or_else(|| {
        unsupported(
            "mleaderedit",
            "no_line",
            "the multileader's first leader line has no vertices",
        )
    })?;
    if cad_geometry::distance(arrow, connection) <= MLEADER_EDIT_EPS {
        return Err(invalid(
            "mleaderedit",
            "degenerate",
            "the new arrow position coincides with the root's dogleg vertex",
        ));
    }
    // The new line inherits the leader line it extends **effectively**: when the
    // sibling line carries a per-line path override (for example `PATHTYPE 0
    // SPLINE` on a straight style), copying only `path_type` without the override
    // bit would lose that path on the new line. Keep the override bit exactly
    // when the effective path differs from the resolved style path.
    let inherited_path = if first_root.override_flags & MLeaderLine::PATH_TYPE != 0 {
        first_root.path_type
    } else {
        leader.style().path_type
    };
    let inherited_path_override = if inherited_path != leader.style().path_type {
        MLeaderLine::PATH_TYPE
    } else {
        0
    };
    let mut parts = parts_of(leader);
    let next_index = parts
        .lines
        .iter()
        .filter(|line| line.root_index == 0)
        .map(|line| line.index)
        .max()
        .unwrap_or(-1)
        + 1;
    parts.lines.push(MLeaderLine {
        root_index: 0,
        index: next_index,
        points: vec![arrow, connection],
        path_type: inherited_path,
        // The path override is carried only when the sibling's effective path
        // differs from the style; the arrowhead still inherits the style.
        override_flags: inherited_path_override,
        arrowhead_size: leader.style().arrowhead_size,
        arrowhead_handle: None,
    });
    MultiLeaderGeometry::new(parts)
}
/// Remove one leader line by its 0-based index.
///
/// Removing a root's **last** line is allowed: that root keeps its landing point
/// and dogleg length (`LEADER` `40`/`11`) but draws no leader line, which is
/// exactly what the user asked for and what the `LEADER{}` record can carry on
/// export (a root with no `LEADER_LINE{}` child). The one structural floor is
/// the multileader itself: [`MultiLeaderGeometry::new`] requires at least one
/// leader line, so the leader's **only** remaining line is refused by name
/// (`mleaderedit.last_line`), and nothing is written.
pub(crate) fn remove_leader_line(
    leader: &MultiLeaderGeometry,
    line_index: usize,
) -> CadResult<MultiLeaderGeometry> {
    if leader.lines().get(line_index).is_none() {
        return Err(line_index_refusal(leader, line_index));
    }
    if leader.lines().len() <= 1 {
        return Err(unsupported(
            "mleaderedit",
            "last_line",
            format!(
                "leader line {line_index} is the multileader's only line; a MULTILEADER needs \
                 at least one leader line, so REMOVE cannot empty it"
            ),
        ));
    }
    let mut parts = parts_of(leader);
    parts.lines.remove(line_index);
    MultiLeaderGeometry::new(parts)
}
/// The definition parts of one stored leader (every field the constructor reads).
pub(crate) fn parts_of(leader: &MultiLeaderGeometry) -> MultiLeaderParts {
    MultiLeaderParts {
        style: leader.style().clone(),
        style_name: leader.style_name().to_string(),
        override_mask: leader.override_mask(),
        content: leader.content().clone(),
        text: leader.text().clone(),
        roots: leader.roots().to_vec(),
        lines: leader.lines().to_vec(),
        reserved: leader.reserved().clone(),
        plane: leader.plane(),
    }
}
/// Whether the leader carries stored break pairs the reshape cannot move.
pub(crate) fn has_reserved_breaks(leader: &MultiLeaderGeometry) -> bool {
    leader
        .reserved()
        .roots
        .iter()
        .any(|root| !root.breaks.is_empty())
        || leader
            .reserved()
            .lines
            .iter()
            .any(|line| !line.breaks.is_empty() || !line.legacy_breaks.is_empty())
}
/// Whether the reserved bag carries anything at all.
pub(crate) fn reserved_is_empty(reserved: &MLeaderReserved) -> bool {
    reserved.roots.is_empty()
        && reserved.lines.is_empty()
        && reserved.background.is_none()
        && reserved.columns.is_none()
}

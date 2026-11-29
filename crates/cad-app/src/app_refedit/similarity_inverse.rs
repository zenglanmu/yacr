#![allow(unused_imports, unused_macros)]
use super::*;

/// The exact inverse of a positive-determinant similarity.
///
/// The placement was validated at `REFEDIT` time; this recomputes the inverse so
/// a save never trusts a stale derivation. A non-similarity is
/// `refedit.non_uniform` (nothing is written).
pub(crate) fn similarity_inverse(transform: &Transform3) -> CadResult<Transform3> {
    let determinant = transform.determinant();
    if !is_finite_transform(transform)
        || !determinant.is_finite()
        || determinant.abs() <= f64::EPSILON
        || !transform.is_uniform_scale(SIMILARITY_TOLERANCE)
    {
        return Err(invalid(
            "refedit",
            "non_uniform",
            "the stored placement is not an invertible similarity",
        ));
    }
    let m = &transform.matrix;
    let a = [
        [m[0][0], m[0][1], m[0][2]],
        [m[1][0], m[1][1], m[1][2]],
        [m[2][0], m[2][1], m[2][2]],
    ];
    let cofactor = |row: usize, col: usize| -> f64 {
        let rows = [(row + 1) % 3, (row + 2) % 3];
        let cols = [(col + 1) % 3, (col + 2) % 3];
        a[rows[0]][cols[0]] * a[rows[1]][cols[1]] - a[rows[0]][cols[1]] * a[rows[1]][cols[0]]
    };
    let inv_det = 1.0 / determinant;
    // inv[i][j] = cofactor(j, i) / det (the inverse is the transposed adjugate).
    let mut inv = [[0.0f64; 3]; 3];
    for (i, row) in inv.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = cofactor(j, i) * inv_det;
        }
    }
    let translation = [m[0][3], m[1][3], m[2][3]];
    let mut matrix = [[0.0f64; 4]; 4];
    for (i, row) in inv.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            matrix[i][j] = *value;
        }
        matrix[i][3] =
            -(row[0] * translation[0] + row[1] * translation[1] + row[2] * translation[2]);
    }
    matrix[3][3] = 1.0;
    Ok(Transform3 { matrix })
}
/// The block member list the batch leaves behind, in the database's own order.
///
/// The stored member list must be **exactly** the post-batch entities whose space
/// is `SpaceId::Block(block)`, ordered by `draw_order` with the ascending entity
/// id as the stable tie-break — the same order the database's own post-batch view
/// builds (see `cad_db::drawing::block_edit`).
pub(crate) fn expected_block_members(
    candidate: &DrawingDatabase,
    block: BlockId,
    changes: &[(EntityId, Option<DbEntity>)],
) -> Vec<EntityId> {
    let batch: BTreeMap<EntityId, Option<&DbEntity>> = changes
        .iter()
        .map(|(id, change)| (*id, change.as_ref()))
        .collect();
    let mut rows: Vec<(i64, u128)> = candidate
        .entities()
        .filter(|entity| !batch.contains_key(&entity.id))
        .chain(batch.values().filter_map(|change| *change))
        .filter(|entity| entity.space == SpaceId::Block(block))
        .map(|entity| (entity.draw_order, entity.id.0))
        .collect();
    rows.sort_by_key(|(order, id)| (*order, *id));
    rows.into_iter().map(|(_, id)| EntityId(id)).collect()
}
/// Reject a non-empty payload: the four selectors take their option from the
/// typed argument channel, never from a point/selection payload.
pub(crate) fn require_none(command: &Command, prefix: &str) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(invalid(
            prefix,
            "invalid_option",
            format!(
                "{} takes no payload; the option is ADD|REMOVE / SAVE|DISCARD",
                prefix.to_ascii_uppercase()
            ),
        ))
    }
}
/// One changed entity's before/after row and display state, captured around the
/// single write so an undo replays the exact stored value.
pub(crate) struct CapturedChange {
    id: EntityId,
    before: Option<DbEntity>,
    before_state: EntityDisplayState,
}
/// Snapshot every staged entity before the write (all staged ids exist).
pub(crate) fn capture_before(
    candidate: &DrawingDatabase,
    changes: &[(EntityId, Option<DbEntity>)],
) -> Vec<CapturedChange> {
    changes
        .iter()
        .map(|(id, _)| CapturedChange {
            id: *id,
            before: candidate.entity(*id).cloned(),
            before_state: candidate.entity_display_state(*id),
        })
        .collect()
}
/// Build the patch list from the captured before side and the committed candidate.
pub(crate) fn patches_after(
    candidate: &DrawingDatabase,
    captured: Vec<CapturedChange>,
) -> Vec<DrawingPatch> {
    captured
        .into_iter()
        .map(|change| {
            let after = candidate.entity(change.id).cloned();
            let after_state = after
                .as_ref()
                .map(|_| candidate.entity_display_state(change.id));
            DrawingPatch {
                id: change.id,
                before: change.before,
                after,
                before_state: Some(change.before_state),
                after_state,
            }
        })
        .collect()
}

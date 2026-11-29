#![allow(unused_imports, unused_macros)]
use super::*;

/// Dynamic-visibility membership of one entity, snapshotted before a delete.
///
/// The delete path prunes these lists (see [`DrawingDatabase::remove_entity`]),
/// so an undo must capture and restore them or a deleted block member would lose
/// its visibility-state membership.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VisibilityMembership {
    /// Blocks whose plain `entities` member list contained the entity.
    pub blocks: Vec<BlockId>,
    /// Dynamic-visibility placements, one per block that governed the entity.
    pub visibility: Vec<VisibilityStateMembership>,
}
/// One block's dynamic-visibility placement of an entity before a delete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibilityStateMembership {
    pub block: BlockId,
    /// Whether the entity was in the block's governed `member_entities`.
    pub member: bool,
    /// Names of the visibility states that contained the entity.
    pub states: Vec<String>,
}
/// The full display state of an entity, snapshotted before a delete so an undo
/// can restore it exactly (render attributes + dynamic-visibility membership).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EntityDisplayState {
    pub attributes: EntityRenderAttributes,
    pub visibility: VisibilityMembership,
}

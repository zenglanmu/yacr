#![allow(unused_imports, unused_macros)]
use super::*;

/// The id-pass value for "no geometry": the cleared background.
pub(crate) const PICK_KEY_NONE: u32 = 0;
/// Upper bound on renderer pick keys within one device generation. The key space
/// grows with the batches appended since the last full clear; the bound keeps the
/// flags table (indexed by key) finite and is reported when exhausted rather than
/// silently wrapping.
pub(crate) const MAX_PICK_KEYS: u32 = 1 << 20;
/// Machine key: the batch carries no source at all, so the key cannot name an
/// entity.
pub(crate) const PICK_REASON_NO_SOURCE: &str = "pick-batch-has-no-source";
/// Machine key: the batch carries several sources whose geometry is
/// indistinguishable after representation, so the hit is ambiguous.
pub(crate) const PICK_REASON_MULTI_SOURCE: &str = "pick-multi-source-batch";
/// Machine key: a mesh-face sub-element is not derivable from the id pass (wgpu
/// exposes no primitive index to the fragment stage); CPU refinement is the
/// documented fallback.
pub(crate) const PICK_REASON_SUB_ELEMENT: &str = "pick-sub-element-requires-cpu-refinement";
/// The CPU-side resolution of one pick key.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PickEntry {
    /// Index into the *combined* batch+image list this entry was built from:
    /// batches first (`0..batches.len()`), then images (`batches.len() + i`).
    /// Internal bookkeeping for the table; not part of the public hit surface.
    pub(crate) batch: u32,
    /// Every source that can own a fragment of this key, in the batch's own
    /// order.
    pub(crate) sources: Vec<SelectionRef>,
    /// `true` when one of this entry's sources shares its low-32 `EntityId` with
    /// another distinct identity elsewhere in the table.
    pub(crate) collision: bool,
}
/// A repeated renderer pick key in the resident set.
///
/// Keys are allocated monotonically within a device generation, so a duplicate
/// can only come from the allocator being restarted while keys are still
/// resident — a lifecycle error, never a legitimate state. The table cannot be
/// built unambiguously, so it is reported rather than resolved "first wins".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DuplicatePickKey {
    /// The key carried by two different owners.
    pub(crate) key: u32,
    /// Combined batch/image index of the first owner.
    pub(crate) first: u32,
    /// Combined batch/image index of the second owner.
    pub(crate) second: u32,
}
/// The resolution of one key, owned so a caller can hold it past the table.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ResolvedPick {
    pub(crate) batch: u32,
    pub(crate) sources: Vec<SelectionRef>,
    /// The exact identity when the key names exactly one source.
    pub(crate) source: Option<SelectionRef>,
    /// Machine key explaining a non-exact resolution.
    pub(crate) reason: Option<&'static str>,
    pub(crate) collision: bool,
}
/// Whole-entity identity (`document + entity + instance`) → the pick keys whose
/// entry carries that identity as a **whole-entity** source. The lazy index the
/// entity-flag path builds (see `PickTable::ensure_source_index`).
pub(crate) type SourceIdentityIndex = HashMap<(DocumentId, EntityId, Vec<EntityId>), Vec<u32>>;
/// Key → (batch, full identities) resolution, plus the detected truncation
/// collisions.
///
/// Indexed by key, so `entries[0]` is the background slot and gaps (retired keys)
/// are `None`. Pure data: built from the resident batches and unit-tested without
/// a GPU.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PickTable {
    pub(crate) entries: Vec<Option<PickEntry>>,
    pub(crate) collisions: Vec<PickCollision>,
    /// Highest key present (0 when the table has no entries).
    pub(crate) max_key: u32,
    /// Whole-entity identity → pick keys, so an entity-flag update is
    /// `O(refs)` instead of `O(refs × entries × sources)`. Only sources that are
    /// themselves whole-entity (`sub_element.is_none()`) are indexed: a
    /// sub-element-carrying source is the sub-element overlay and must never be
    /// matched by an entity-level flag (a face highlight would otherwise be
    /// double-tinted, or discarded by `FLAG_HIDDEN`).
    ///
    /// `None` when the index has not been built: it is only ever read by
    /// [`Self::keys_for_source`], which is only called from the entity-flag path,
    /// so a scene that never issues an entity-flag request never pays for it
    /// (see [`Self::ensure_source_index`]). [`Self::replace_suffix`] keeps an
    /// already-built index exact and leaves an unbuilt one unbuilt.
    pub(crate) source_index: Option<SourceIdentityIndex>,
    /// Truncated `EntityId` (`entity.0 as u32`) → the ascending pick keys whose
    /// entry carries a source with that low-32 value. Retained so an incremental
    /// [`Self::replace_suffix`] keeps `EntityId`-truncation collision detection
    /// **exact** without rescanning every resident source: a fresh
    /// [`Self::build`] derives the identical index, so the two agree by
    /// construction (see [`Self::collision_identities_for`]).
    pub(crate) truncated_index: std::collections::BTreeMap<u32, Vec<u32>>,
}

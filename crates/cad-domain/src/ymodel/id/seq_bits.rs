#![allow(unused_imports, unused_macros)]
use super::*;

/// Bits reserved for the sequence part of a [`PersistentId`].
pub const SEQ_BITS: u32 = 45;
/// Largest sequence number a persisted identifier can carry.
pub const MAX_SEQ: u128 = (1 << SEQ_BITS) - 1;
/// Elements per `elements/<model>-<shard>.json` entry.
///
/// Part of the format contract: an element's shard depends only on its
/// sequence number, and sequences are never reused, so an element changes
/// shard only when it changes Model.
pub const SHARD_ELEMENTS: u128 = 2048;
/// Which identifier family a sequence number belongs to.
///
/// The numeric values are file-format constants: append new kinds, never
/// renumber or reuse an existing value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum IdKind {
    Entity = 1,
    Layer = 2,
    Block = 3,
    Layout = 4,
    Style = 5,
    DimStyle = 6,
    MLeaderStyle = 7,
    Linetype = 8,
    Scale = 9,
    /// `cad:ModelSpace`. Its sequence is always 0.
    ModelSpace = 10,
    /// The one SubCategory mirroring a DWG layer (D7).
    SubCategory = 11,
    Relationship = 12,
    Aspect = 13,
    /// `cad:PaperSpace`; the sequence is the owning layout id (never 0).
    PaperModel = 14,
    /// `cad:BlockModel`; the sequence is the owning block id (never 0).
    BlockModel = 15,
    /// The document-level `cad:DefinitionModel`. Its sequence is always 0.
    DefinitionModel = 16,
}
impl IdKind {
    /// All kinds, in format order. Used by registry checks and tests.
    pub const ALL: [IdKind; 16] = [
        IdKind::Entity,
        IdKind::Layer,
        IdKind::Block,
        IdKind::Layout,
        IdKind::Style,
        IdKind::DimStyle,
        IdKind::MLeaderStyle,
        IdKind::Linetype,
        IdKind::Scale,
        IdKind::ModelSpace,
        IdKind::SubCategory,
        IdKind::Relationship,
        IdKind::Aspect,
        IdKind::PaperModel,
        IdKind::BlockModel,
        IdKind::DefinitionModel,
    ];

    /// Decode a persisted kind byte. `None` means "not this build's format" —
    /// callers must refuse the document, never guess a kind.
    pub const fn from_u8(value: u8) -> Option<IdKind> {
        match value {
            1 => Some(IdKind::Entity),
            2 => Some(IdKind::Layer),
            3 => Some(IdKind::Block),
            4 => Some(IdKind::Layout),
            5 => Some(IdKind::Style),
            6 => Some(IdKind::DimStyle),
            7 => Some(IdKind::MLeaderStyle),
            8 => Some(IdKind::Linetype),
            9 => Some(IdKind::Scale),
            10 => Some(IdKind::ModelSpace),
            11 => Some(IdKind::SubCategory),
            12 => Some(IdKind::Relationship),
            13 => Some(IdKind::Aspect),
            14 => Some(IdKind::PaperModel),
            15 => Some(IdKind::BlockModel),
            16 => Some(IdKind::DefinitionModel),
            _ => None,
        }
    }
}
/// A persisted identifier: `(kind << 45) | seq`, always ≤ 2^53.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PersistentId(i64);
impl PersistentId {
    /// Build an identifier, refusing a sequence this format cannot store.
    pub const fn new(kind: IdKind, seq: u128) -> Option<PersistentId> {
        if seq > MAX_SEQ {
            return None;
        }
        // kind ≤ 13 and seq < 2^45, so the result is < 2^49: no overflow.
        Some(PersistentId(((kind as i64) << SEQ_BITS) | seq as i64))
    }

    /// Build an identifier from parts already known to be in range.
    ///
    /// # Panics
    ///
    /// Panics when `seq > MAX_SEQ`. Use it only for values that came from a
    /// validated document or from a sequence the allocator promised.
    pub const fn expect(kind: IdKind, seq: u128) -> PersistentId {
        match PersistentId::new(kind, seq) {
            Some(id) => id,
            None => panic!("persistent id sequence exceeds 45 bits"),
        }
    }

    /// Decode a raw on-disk identifier.
    ///
    /// A negative value, or a kind byte this build does not know, yields
    /// `None`: the document is from a different format generation.
    pub const fn from_raw(raw: i64) -> Option<PersistentId> {
        if raw < 0 || raw > MAX_ID {
            return None;
        }
        match PersistentId::kind_of(raw) {
            Some(_) => Some(PersistentId(raw)),
            None => None,
        }
    }

    /// The identifier family.
    pub const fn kind(self) -> IdKind {
        // Invariant: `PersistentId` is only ever built through `new`/`from_raw`.
        match IdKind::from_u8((self.0 >> SEQ_BITS) as u8) {
            Some(kind) => kind,
            None => unreachable!(),
        }
    }

    /// The sequence number inside its family.
    pub const fn seq(self) -> u128 {
        (self.0 & (MAX_SEQ as i64)) as u128
    }

    /// Raw composite value, as written to disk.
    pub const fn raw(self) -> i64 {
        self.0
    }

    const fn kind_of(raw: i64) -> Option<IdKind> {
        let kind = ((raw >> SEQ_BITS) & 0xff) as u8;
        IdKind::from_u8(kind)
    }
}
/// Largest representable persistent identifier (2^53 - 1).
pub const MAX_ID: i64 = (1 << 53) - 1;
/// An in-memory identifier newtype that has a stable persistent family.
///
/// Implemented for the existing `cad-domain` newtypes so the store can convert
/// without knowing their layout. `ObjectId` deliberately shares [`IdKind::Entity`]
/// with `EntityId`: they are one numeric space.
pub trait PersistentIdOf: Sized + Copy {
    /// The family this newtype belongs to.
    const KIND: IdKind;

    /// The sequence number this value carries inside its family.
    fn seq(self) -> u128;

    /// Rebuild the newtype from a sequence number.
    fn from_seq(seq: u128) -> Self;

    /// The persisted form.
    fn persistent(self) -> PersistentId {
        PersistentId::expect(Self::KIND, self.seq())
    }
}
/// A Model in the ymodel sense, derived from the in-memory space of an element.
///
/// Model identifiers are not allocated: each kind of model has its own
/// [`IdKind`], so paper and block models that share a numeric sequence are
/// still distinct identifiers. A paper layout's model reuses the layout's
/// sequence under [`IdKind::PaperModel`], a block's model reuses the block's
/// under [`IdKind::BlockModel`], and model space / the definition model are
/// sequence 0 under their own kinds. Deleted layouts/blocks take their model id
/// with them and it is never handed out again, because the underlying
/// layout/block allocator never rewinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ModelKey {
    /// The single model space (`cad:ModelSpace`).
    ModelSpace,
    /// One paper layout (`cad:PaperSpace`).
    Paper(LayoutId),
    /// One block definition's contents (`cad:BlockModel`).
    Block(BlockId),
    /// The document-level `cad:DefinitionModel`: block definition elements,
    /// text/dimension/mleader styles, the layer category and its
    /// sub-categories.
    Definitions,
}
impl ModelKey {
    /// The Model this element space belongs to.
    pub const fn from_space(space: SpaceId) -> ModelKey {
        match space {
            SpaceId::Model => ModelKey::ModelSpace,
            SpaceId::Paper(layout) => ModelKey::Paper(layout),
            SpaceId::Block(block) => ModelKey::Block(block),
        }
    }

    /// The persisted Model identifier.
    ///
    /// # Panics
    ///
    /// Paper and block models encode their owner's sequence, and sequence 0 is
    /// reserved for [`ModelKey::ModelSpace`]. The allocators never issue it, so
    /// only a malformed row — `Paper(LayoutId(0))` or `Block(BlockId(0))` —
    /// reaches the panic (a debug assertion when they are compiled out); such a
    /// row is refused on load by [`ModelKey::from_persistent`], never built from
    /// a document.
    pub const fn persistent(self) -> PersistentId {
        match self {
            ModelKey::ModelSpace => PersistentId::expect(IdKind::ModelSpace, 0),
            ModelKey::Paper(layout) => {
                debug_assert!(
                    layout.0 != 0,
                    "layout sequence 0 is reserved for model space"
                );
                PersistentId::expect(IdKind::PaperModel, layout.0)
            }
            ModelKey::Block(block) => {
                debug_assert!(block.0 != 0, "block sequence 0 is reserved for model space");
                PersistentId::expect(IdKind::BlockModel, block.0)
            }
            ModelKey::Definitions => PersistentId::expect(IdKind::DefinitionModel, 0),
        }
    }

    /// Rebuild a key from a persisted Model id.
    ///
    /// The kind carries the family, so no side table is needed: `ModelSpace`
    /// and `DefinitionModel` are sequence 0, `PaperModel` and `BlockModel` are
    /// any non-zero sequence. Sequence 0 is reserved because the layout and
    /// block allocators never issue it, so a `PaperModel`/`BlockModel` id with
    /// sequence 0 is not a model this format can mean.
    pub const fn from_persistent(id: PersistentId) -> Option<ModelKey> {
        match (id.kind(), id.seq()) {
            (IdKind::ModelSpace, 0) => Some(ModelKey::ModelSpace),
            (IdKind::ModelSpace, _) => None,
            (IdKind::PaperModel, 0) => None,
            (IdKind::PaperModel, seq) => Some(ModelKey::Paper(LayoutId(seq))),
            (IdKind::BlockModel, 0) => None,
            (IdKind::BlockModel, seq) => Some(ModelKey::Block(BlockId(seq))),
            (IdKind::DefinitionModel, 0) => Some(ModelKey::Definitions),
            (IdKind::DefinitionModel, _) => None,
            _ => None,
        }
    }
}
/// A shard index inside one Model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shard(pub u64);
impl Shard {
    /// Shard holding the given element sequence.
    pub const fn of(seq: u128) -> Shard {
        Shard((seq / SHARD_ELEMENTS) as u64)
    }

    /// First element sequence in this shard.
    pub const fn first_seq(self) -> u128 {
        self.0 as u128 * SHARD_ELEMENTS
    }
}
/// Shard holding the given element sequence.
pub const fn shard_of(seq: u128) -> Shard {
    Shard::of(seq)
}

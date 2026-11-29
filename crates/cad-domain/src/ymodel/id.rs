//! Stable persistent identity for ymodel documents (ADR-0037 D5).
//!
//! In memory the database keeps its historical per-family `u128` newtypes, so
//! `LayerId(1)` and `EntityId(1)` coexist and every existing "numeric equality"
//! invariant survives. On disk an identifier is a single `i64` composite:
//!
//! ```text
//! (kind << 45) | seq          kind: u8 (8 bits), seq: < 2^45
//! ```
//!
//! The whole value therefore stays under 2^53 and is exactly representable as
//! an IEEE-754 double, which is what JSON parsers and `jq` use. Identifiers
//! larger than 2^53 must be written as strings by whoever owns the field; this
//! module refuses to build one.
//!
//! `seq` is never reused. The high-water marks live in
//! [`super::DocumentHeader`], are persisted, and are restored verbatim on load
//! — reconstructing them from `max(id) + 1` would hand a deleted identifier to
//! a new object.

#![allow(unused_imports, unused_macros)]
use crate::{
    BlockId, DimStyleId, EntityId, LayerId, LayoutId, LinetypeId, MLeaderStyleId, ObjectId,
    ScaleId, SpaceId, StyleId,
};

macro_rules! persistent_ids {
    ($($name:ident => $kind:ident),* $(,)?) => {$(
        impl PersistentIdOf for $name {
            const KIND: IdKind = IdKind::$kind;

            fn seq(self) -> u128 {
                self.0
            }

            fn from_seq(seq: u128) -> Self {
                $name(seq)
            }
        }
    )*};
}

persistent_ids!(
    EntityId => Entity,
    ObjectId => Entity,
    LayerId => Layer,
    BlockId => Block,
    LayoutId => Layout,
    StyleId => Style,
    DimStyleId => DimStyle,
    MLeaderStyleId => MLeaderStyle,
    LinetypeId => Linetype,
    ScaleId => Scale,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_values_are_file_format_constants() {
        // Pinned deliberately: renumbering silently reinterprets old files.
        let expected = [
            (IdKind::Entity, 1u8),
            (IdKind::Layer, 2),
            (IdKind::Block, 3),
            (IdKind::Layout, 4),
            (IdKind::Style, 5),
            (IdKind::DimStyle, 6),
            (IdKind::MLeaderStyle, 7),
            (IdKind::Linetype, 8),
            (IdKind::Scale, 9),
            (IdKind::ModelSpace, 10),
            (IdKind::SubCategory, 11),
            (IdKind::Relationship, 12),
            (IdKind::Aspect, 13),
            (IdKind::PaperModel, 14),
            (IdKind::BlockModel, 15),
            (IdKind::DefinitionModel, 16),
        ];
        for (kind, byte) in expected {
            assert_eq!(kind as u8, byte, "{kind:?}");
            assert_eq!(IdKind::from_u8(byte), Some(kind));
        }
        assert_eq!(IdKind::from_u8(0), None);
        assert_eq!(IdKind::from_u8(17), None);
        assert_eq!(IdKind::ALL.len(), expected.len());
    }

    #[test]
    fn persistent_id_round_trips() {
        for kind in IdKind::ALL {
            for seq in [0u128, 1, 2047, 2048, MAX_SEQ] {
                let id = PersistentId::new(kind, seq).expect("in range");
                assert_eq!(id.kind(), kind);
                assert_eq!(id.seq(), seq);
                assert_eq!(PersistentId::from_raw(id.raw()), Some(id));
            }
        }
    }

    #[test]
    fn sequence_beyond_45_bits_is_rejected() {
        assert!(PersistentId::new(IdKind::Entity, MAX_SEQ).is_some());
        assert!(PersistentId::new(IdKind::Entity, MAX_SEQ + 1).is_none());
    }

    #[test]
    fn every_identifier_stays_inside_the_exact_json_range() {
        // 2^53 is where `f64`-backed JSON parsers start rounding integers.
        for kind in IdKind::ALL {
            let id = PersistentId::new(kind, MAX_SEQ).expect("in range");
            assert!(
                id.raw() <= MAX_ID,
                "{kind:?} at max sequence must stay ≤ 2^53-1, got {}",
                id.raw()
            );
        }
    }

    #[test]
    fn from_raw_rejects_negative_and_unknown_kind() {
        assert_eq!(PersistentId::from_raw(-1), None);
        // Kind 17 shifted into place is not a kind this build knows.
        let unknown = (17i64) << SEQ_BITS;
        assert_eq!(PersistentId::from_raw(unknown), None);
        // Above 2^53.
        assert_eq!(PersistentId::from_raw(MAX_ID + 1), None);
    }

    #[test]
    fn families_do_not_collide() {
        let entity = EntityId(1).persistent();
        let layer = LayerId(1).persistent();
        let block = BlockId(1).persistent();
        let layout = LayoutId(1).persistent();
        assert_ne!(entity, layer);
        assert_ne!(entity, block);
        assert_ne!(layer, layout);
        assert_eq!(
            entity,
            ObjectId(1).persistent(),
            "EntityId and ObjectId share a space"
        );
    }

    #[test]
    fn shards_follow_sequence_not_document_order() {
        assert_eq!(Shard::of(0), Shard(0));
        assert_eq!(Shard::of(2047), Shard(0));
        assert_eq!(Shard::of(2048), Shard(1));
        assert_eq!(Shard::of(4096), Shard(2));
        assert_eq!(Shard(2).first_seq(), 4096);
        assert_eq!(shard_of(4095), Shard(1));
    }

    #[test]
    fn model_keys_are_distinct_per_space() {
        let model_space = ModelKey::from_space(SpaceId::Model).persistent();
        let paper = ModelKey::from_space(SpaceId::Paper(LayoutId(1))).persistent();
        let block = ModelKey::from_space(SpaceId::Block(BlockId(1))).persistent();
        assert_eq!(ModelKey::from_space(SpaceId::Model), ModelKey::ModelSpace);
        assert_ne!(model_space, paper);
        assert_ne!(model_space, block);
        // A paper layout and a block with the same sequence are different
        // models: the kind, not the sequence, carries the family.
        assert_eq!(paper.kind(), IdKind::PaperModel);
        assert_eq!(block.kind(), IdKind::BlockModel);
        assert_ne!(
            ModelKey::Paper(LayoutId(1)).persistent(),
            ModelKey::Block(BlockId(1)).persistent()
        );
        assert_eq!(
            ModelKey::from_persistent(model_space),
            Some(ModelKey::ModelSpace)
        );
        assert_eq!(
            ModelKey::from_persistent(paper),
            Some(ModelKey::Paper(LayoutId(1)))
        );
        assert_eq!(
            ModelKey::from_persistent(block),
            Some(ModelKey::Block(BlockId(1)))
        );
        assert_eq!(ModelKey::from_persistent(EntityId(1).persistent()), None);
    }

    #[test]
    fn definition_model_uses_sequence_zero_under_its_own_kind() {
        let definitions = ModelKey::Definitions.persistent();
        assert_eq!(definitions.kind(), IdKind::DefinitionModel);
        assert_eq!(definitions.seq(), 0);
        assert_eq!(
            ModelKey::from_persistent(definitions),
            Some(ModelKey::Definitions)
        );
        assert_ne!(definitions, ModelKey::ModelSpace.persistent());
        // An ordinary paper sequence cannot claim the definition model, and a
        // definition-model id with a non-zero sequence is not a model at all.
        assert_eq!(
            ModelKey::from_persistent(ModelKey::Paper(LayoutId(1)).persistent()),
            Some(ModelKey::Paper(LayoutId(1)))
        );
        assert_eq!(
            ModelKey::from_persistent(PersistentId::expect(IdKind::DefinitionModel, 1)),
            None
        );
    }

    #[test]
    fn from_persistent_rejects_reserved_and_mismatched_sequences() {
        // Model space and the definition model are sequence 0 only.
        assert_eq!(
            ModelKey::from_persistent(PersistentId::expect(IdKind::ModelSpace, 1)),
            None
        );
        // Paper and block models never carry sequence 0: it belongs to model
        // space, and no allocator issues it.
        assert_eq!(
            ModelKey::from_persistent(PersistentId::expect(IdKind::PaperModel, 0)),
            None
        );
        assert_eq!(
            ModelKey::from_persistent(PersistentId::expect(IdKind::BlockModel, 0)),
            None
        );
        assert_eq!(
            ModelKey::from_persistent(PersistentId::expect(IdKind::PaperModel, 1)),
            Some(ModelKey::Paper(LayoutId(1)))
        );
        assert_eq!(
            ModelKey::from_persistent(PersistentId::expect(IdKind::BlockModel, 1)),
            Some(ModelKey::Block(BlockId(1)))
        );
    }
}
mod seq_bits;
pub use seq_bits::{
    shard_of, IdKind, ModelKey, PersistentId, PersistentIdOf, Shard, MAX_ID, MAX_SEQ, SEQ_BITS,
    SHARD_ELEMENTS,
};

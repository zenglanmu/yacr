//! The kind catalogue's key/index/label round-trip contract.
//!
//! Split out of `draw_tool/tests.rs` to keep that file under the code-size limit.
//! The shell mirrors [`DrawToolKind::ALL`] by index, so every kind must round-trip
//! through `key`/`from_key`, `label`/`from_label` and `index`/`from_index`.

use super::*;

#[test]
fn keys_indices_and_labels_round_trip_and_reject_unknowns() {
    for (index, kind) in DrawToolKind::ALL.iter().copied().enumerate() {
        assert_eq!(kind.index(), index);
        assert_eq!(DrawToolKind::from_index(index as i32), Some(kind));
        assert_eq!(DrawToolKind::from_key(kind.key()), Some(kind));
        assert_eq!(DrawToolKind::from_label(kind.label()), Some(kind));
    }
    assert_eq!(DrawToolKind::from_key("arc"), Some(DrawToolKind::Arc));
    assert_eq!(DrawToolKind::from_key("elbow"), None);
    assert_eq!(DrawToolKind::from_index(-1), None);
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32),
        None
    );
    assert_eq!(DrawToolKind::from_label("半径"), None);
    // The catalogue length is mirrored by the UI selector, so a new kind must be
    // appended (never inserted) and the count updated deliberately.
    assert_eq!(DrawToolKind::ALL.len(), 82);
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 1),
        Some(DrawToolKind::Align3D)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 2),
        Some(DrawToolKind::Slice)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 3),
        Some(DrawToolKind::HatchPick)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 4),
        Some(DrawToolKind::Arc2Point)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 5),
        Some(DrawToolKind::CircleTtr)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 6),
        Some(DrawToolKind::Loft)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 7),
        Some(DrawToolKind::Sweep)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 8),
        Some(DrawToolKind::Thicken)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 9),
        Some(DrawToolKind::DraftCheck)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 10),
        Some(DrawToolKind::DatumAxis)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 11),
        Some(DrawToolKind::DatumPlane)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 12),
        Some(DrawToolKind::WeldSymbol)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 13),
        Some(DrawToolKind::LookAround)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 14),
        Some(DrawToolKind::Walk)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 15),
        Some(DrawToolKind::PositionCamera)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 16),
        Some(DrawToolKind::Freehand)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 17),
        Some(DrawToolKind::Pie)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::ALL.len() as i32 - 18),
        Some(DrawToolKind::RectangRotated)
    );
    assert_eq!(
        DrawToolKind::LookAround.index(),
        DrawToolKind::ALL.len() - 13
    );
}

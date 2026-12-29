
#[cfg(test)]
mod tests {
    use super::*;
    use crate::grips::mode::GRIP_MODE_ORDER;
    use crate::grips::reason_unsupported_kind::GripKind;
    use crate::grips::REASON_NON_FINITE_TARGET;
    use cad_domain::EntityId;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn grip(index: u8, position: Point3) -> Grip {
        Grip {
            id: GripId {
                entity: EntityId(7),
                kind: GripKind::Endpoint,
                index,
            },
            position,
        }
    }

    /// A new session is one hot handle in `Stretch`, not copying, based on it.
    #[test]
    fn a_new_session_holds_one_hot_grip_in_stretch() {
        let at = point(2.0, -3.0, 0.5);
        let session = GripSession::new(grip(0, at));
        assert_eq!(session.hot_count(), 1);
        assert_eq!(session.mode(), GripMode::Stretch);
        assert!(!session.copy());
        assert_eq!(session.base(), GripBasePoint::SelectedGrip);
        assert_eq!(session.base_point(), Some(at));
        assert!(session.contains(grip(0, at).id));
        assert!(
            !session.contains(grip(1, at).id),
            "the other handle is not hot"
        );
        assert!(session.mode_is_wired(), "Stretch is wired");
    }

    /// The cycle visits all five modes and keeps Copy and the picked base point.
    #[test]
    fn cycling_keeps_copy_and_the_base_point() {
        let at = point(1.0, 2.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        assert!(session.toggle_copy());
        let picked = point(9.0, -4.0, 1.5);
        session.set_base_point(picked).expect("a finite pick");
        for expected in GRIP_MODE_ORDER.iter().skip(1) {
            assert_eq!(session.next_mode(), *expected);
            assert!(session.copy(), "copy survives the cycle");
            assert_eq!(session.base_point(), Some(picked));
            assert_eq!(session.hot_count(), 1);
        }
        assert_eq!(session.next_mode(), GripMode::Stretch, "the cycle wraps");
    }

    /// `Enter`/`Space` step is a state step only: the geometry is not involved.
    #[test]
    fn the_cycle_is_a_pure_state_step() {
        let at = point(0.0, 0.0, 0.0);
        let before = GripSession::new(grip(0, at));
        let mut after = before.clone();
        after.next_mode();
        after.toggle_copy();
        assert_eq!(before, GripSession::new(grip(0, at)));
        assert_ne!(before, after);
    }

    /// All five modes are wired; none reports pending.
    #[test]
    fn all_five_modes_can_be_committed() {
        assert_eq!(GRIP_MODE_WIRED, [true, true, true, true, true]);
        for mode in GRIP_MODE_ORDER {
            assert!(grip_mode_is_wired(mode), "{mode:?}");
            assert_eq!(grip_mode_pending_reason(mode), None, "{mode:?} is wired");
        }
        let mut session = GripSession::new(grip(0, point(0.0, 0.0, 0.0)));
        for mode in GRIP_MODE_ORDER {
            session.set_mode(mode);
            assert!(session.mode_is_wired(), "{mode:?}");
        }
    }

    /// A stale handle (same id, moved position) does not match the session.
    #[test]
    fn a_moved_handle_no_longer_matches_the_session() {
        let at = point(5.0, 5.0, 0.0);
        let session = GripSession::new(grip(0, at));
        assert!(session.matches(grip(0, at)));
        assert!(!session.matches(grip(0, point(6.0, 5.0, 0.0))), "moved");
        assert!(!session.matches(grip(1, at)), "another handle");
    }

    /// Dismissing reports what ended and cannot be reused afterwards.
    #[test]
    fn dismissing_reports_the_ended_state() {
        let mut session = GripSession::new(grip(0, point(1.0, 1.0, 0.0)));
        session.next_mode();
        session.toggle_copy();
        let end = session.dismiss();
        assert_eq!(end.hot_count, 1);
        assert_eq!(end.mode, GripMode::Move);
        assert!(end.copy);
    }

    /// The Base point option arms a pick, the pick clears it, and restoring the
    /// selected grip also drops a pending pick.
    #[test]
    fn the_base_point_pick_is_a_pending_state_with_an_explicit_restore() {
        let at = point(1.0, 2.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        assert!(!session.base_pick_pending());
        session.begin_base_pick();
        assert!(session.base_pick_pending());
        assert_eq!(session.base(), GripBasePoint::SelectedGrip);

        let picked = point(4.0, 5.0, 0.0);
        session.set_base_point(picked).expect("a finite pick");
        assert!(
            !session.base_pick_pending(),
            "a successful pick ends the arm"
        );
        assert_eq!(session.base(), GripBasePoint::Picked(picked));

        session.begin_base_pick();
        session.reset_base_point();
        assert!(session.base().is_selected_grip());
        assert!(
            !session.base_pick_pending(),
            "restore drops the pending pick"
        );
        assert_eq!(session.base_point(), Some(at));

        session.begin_base_pick();
        session.cancel_base_pick();
        assert!(!session.base_pick_pending());
        assert!(session.base().is_selected_grip());
    }

    /// A non-finite pick is refused without losing the pending arm or the old
    /// base point.
    #[test]
    fn a_refused_base_point_pick_keeps_the_pending_arm() {
        let at = point(0.0, 0.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        session.begin_base_pick();
        assert_eq!(
            session.set_base_point(point(f64::NAN, 0.0, 0.0)),
            Err(REASON_NON_FINITE_TARGET)
        );
        assert!(session.base_pick_pending());
        assert_eq!(session.base_point(), Some(at));
    }

    /// Stretch ignores a picked base point while Move/Copy have a stable reason
    /// for the one copy form this build cannot commit yet.
    #[test]
    fn the_copy_pending_reason_is_a_stable_grip_code() {
        assert_eq!(REASON_GRIP_COPY_PENDING, "grip.copy_pending");
        assert!(REASON_GRIP_COPY_PENDING.starts_with("grip."));
    }

    /// `Shift`-click adds and removes hot handles by id; a second handle of the
    /// same entity and a handle of another entity are both distinct members.
    #[test]
    fn toggle_hot_adds_and_removes_members_across_entities_and_kinds() {
        let first = grip(0, point(0.0, 0.0, 0.0));
        let mut session = GripSession::new(first);
        let second = Grip {
            id: GripId {
                entity: EntityId(7),
                kind: GripKind::Vertex,
                index: 3,
            },
            position: point(4.0, 5.0, 0.0),
        };
        let other_entity = Grip {
            id: GripId {
                entity: EntityId(8),
                kind: GripKind::Endpoint,
                index: 1,
            },
            position: point(-2.0, 1.0, 0.0),
        };

        assert!(session.add_hot(second), "a new id becomes hot");
        assert!(
            !session.add_hot(second),
            "an already hot id is not duplicated"
        );
        assert!(session.add_hot(other_entity));
        assert_eq!(session.hot_count(), 3);
        assert_eq!(session.hot().len(), 3);
        assert_eq!(session.hot()[0], HotGrip::new(first));
        assert_eq!(session.hot()[1], HotGrip::new(second));
        assert_eq!(session.hot()[2], HotGrip::new(other_entity));
        assert!(session.contains(second.id));
        assert!(session.contains(other_entity.id));
        assert_eq!(
            session.primary(),
            Some(HotGrip::new(first)),
            "first stays base"
        );

        // Toggling another hot id off removes only that member.
        assert!(!session.toggle_hot(other_entity));
        assert_eq!(session.hot_count(), 2);
        assert!(!session.contains(other_entity.id));
        // Toggling an absent id adds it back.
        assert!(session.toggle_hot(other_entity));
        assert_eq!(session.hot_count(), 3);
    }

    /// Removing the primary promotes the next member as the base and a removed
    /// handle is no longer hot; an emptied set is the host's dismissal signal.
    #[test]
    fn removing_the_primary_promotes_the_next_hot_handle() {
        let at = point(1.0, 2.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        let second = grip(1, point(3.0, 4.0, 0.0));
        session.add_hot(second);

        assert!(session.remove_hot(grip(0, at).id));
        assert_eq!(session.hot_count(), 1);
        assert_eq!(session.primary(), Some(HotGrip::new(second)));
        assert_eq!(session.base_point(), Some(second.position));
        assert!(!session.matches(grip(0, at)), "the removed handle is gone");
        assert!(session.matches(second));

        assert!(session.remove_hot(second.id));
        assert!(session.set().is_empty());
        assert_eq!(session.hot_count(), 0);
        assert_eq!(session.primary(), None);
        assert_eq!(session.base_point(), None);
    }

    /// The multi-hot capability answer: Stretch and Move are wired for any hot
    /// count; Rotate/Scale/Mirror only while one handle is hot.
    #[test]
    fn multi_hot_capability_is_wired_only_for_stretch_and_move() {
        assert_eq!(GRIP_MODE_MULTI_WIRED, [true, true, false, false, false]);
        let mut session = GripSession::new(grip(0, point(0.0, 0.0, 0.0)));
        session.add_hot(grip(1, point(1.0, 1.0, 0.0)));
        assert_eq!(session.hot_count(), 2);
        for mode in GRIP_MODE_ORDER {
            session.set_mode(mode);
            let expected = matches!(mode, GripMode::Stretch | GripMode::Move);
            assert_eq!(grip_mode_multi_is_wired(mode), expected, "{mode:?}");
            assert_eq!(session.mode_is_multi_wired(), expected, "{mode:?}");
            assert!(session.mode_is_wired(), "single-hot wiring is unchanged");
        }
        assert_eq!(REASON_GRIP_MULTI_MODE_PENDING, "grip.multi_mode_pending");
    }

    /// Dismissing a multi-hot session reports the real hot count.
    #[test]
    fn dismissing_reports_every_hot_handle() {
        let mut session = GripSession::new(grip(0, point(0.0, 0.0, 0.0)));
        session.add_hot(grip(1, point(2.0, 0.0, 0.0)));
        session.add_hot(grip(2, point(2.0, 2.0, 0.0)));
        let end = session.dismiss();
        assert_eq!(end.hot_count, 3);
    }
}

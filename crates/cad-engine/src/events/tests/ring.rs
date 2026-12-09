#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn envelope() -> EventEnvelope {
    EventEnvelope {
        sequence: 0,
        request_id: Some(RequestId(1)),
        origin: RequestOrigin::Ui,
        document: DocumentId(0),
        generation: 0,
        revision: Revision(0),
        transaction: None,
        event: EngineEvent::ToolChanged {
            generation: 0,
            kind: ToolKind::Idle,
        },
    }
}

pub(crate) fn publish_one(ring: &EventRing) -> u64 {
    let mut permit = ring.reserve_trace(1).unwrap();
    permit.publish(envelope()).unwrap()
}

#[test]
pub(crate) fn events_are_shared_by_arc_across_subscribers() {
    let ring = EventRing::new();
    let a = ring.subscribe().unwrap();
    let b = ring.subscribe().unwrap();
    assert_eq!(publish_one(&ring), 0);

    let EventPoll::Events(first) = ring.poll_events(a, MAX_POLL).unwrap() else {
        panic!("expected events");
    };
    let EventPoll::Events(second) = ring.poll_events(b, MAX_POLL).unwrap() else {
        panic!("expected events");
    };
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert!(Arc::ptr_eq(&first[0], &second[0]), "records are shared");
}

#[test]
pub(crate) fn ring_lag_advances_cursor_to_oldest_then_delivers_real_events() {
    let ring = EventRing::with_capacity(2);
    let sub = ring.subscribe().unwrap();
    publish_one(&ring);
    publish_one(&ring);
    publish_one(&ring); // overwrites sequence 0

    let lag = ring.poll_events(sub, MAX_POLL).unwrap();
    assert!(matches!(
        lag,
        EventPoll::Lagged {
            missed: 1,
            next_sequence: 1
        }
    ));
    // The cursor was advanced to the oldest retained sequence.
    let EventPoll::Events(events) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("expected events after lag");
    };
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].sequence, 1);
    assert_eq!(events[1].sequence, 2);
}

#[test]
pub(crate) fn watermark_reports_oldest_tail_and_capacity() {
    let ring = EventRing::with_capacity(3);
    let empty = ring.watermark();
    assert_eq!(empty.oldest_sequence, None);
    assert_eq!(empty.next_sequence, 0);
    assert_eq!(empty.records, 0);
    assert_eq!(empty.capacity, 3, "capacity is not the default zero");
    assert!(!empty.exhausted);
    publish_one(&ring);
    publish_one(&ring);
    let mark = ring.watermark();
    assert_eq!(mark.oldest_sequence, Some(0));
    assert_eq!(mark.next_sequence, 2);
    assert_eq!(mark.records, 2);
    assert_eq!(mark.capacity, 3);
    assert!(!mark.exhausted);
}

#[test]
pub(crate) fn subscribe_caps_at_thirty_two_and_unsubscribe_frees_a_slot() {
    let ring = EventRing::new();
    let mut ids = Vec::new();
    for _ in 0..MAX_SUBSCRIBERS {
        ids.push(ring.subscribe().unwrap());
    }
    assert!(
        ring.subscribe().is_err(),
        "the 33rd subscription is refused"
    );

    ring.unsubscribe(ids[0]).unwrap();
    let retry = ring.subscribe().unwrap();
    assert!(
        !ids.contains(&retry),
        "ids are never reused after a slot is freed"
    );
    assert!(ring.subscribe().is_err(), "still capped at 32");
}

#[test]
pub(crate) fn unknown_subscription_ids_are_explicit_errors() {
    let ring = EventRing::new();
    let missing = SubscriptionId(99);
    assert!(ring.poll_events(missing, MAX_POLL).is_err());
    assert!(ring.unsubscribe(missing).is_err());
    // A well-formed id that was unsubscribed is also unknown.
    let id = ring.subscribe().unwrap();
    ring.unsubscribe(id).unwrap();
    assert!(ring.poll_events(id, MAX_POLL).is_err());
    assert!(ring.unsubscribe(id).is_err());
}

#[test]
pub(crate) fn poll_respects_limit_and_capacity_overwrites_oldest() {
    let ring = EventRing::with_capacity(4);
    let sub = ring.subscribe().unwrap();
    for _ in 0..6 {
        publish_one(&ring);
    }
    assert_eq!(
        ring.watermark().records,
        4,
        "capacity bounds retained records"
    );
    // The subscriber was at tail 0; the oldest retained is sequence 2, so the
    // first poll reports an explicit lag and advances the cursor.
    let lag = ring.poll_events(sub, 2).unwrap();
    assert!(matches!(
        lag,
        EventPoll::Lagged {
            missed: 2,
            next_sequence: 2
        }
    ));
    // The next poll delivers real retained events, limited to two at a time.
    let EventPoll::Events(first) = ring.poll_events(sub, 2).unwrap() else {
        panic!("expected events after lag");
    };
    assert_eq!(first.len(), 2, "poll honours the limit");
    assert_eq!(first[0].sequence, 2, "oldest retained is delivered first");
    assert_eq!(first[1].sequence, 3);
    let EventPoll::Events(second) = ring.poll_events(sub, 2).unwrap() else {
        panic!("expected the remaining events");
    };
    assert_eq!(second.len(), 2);
    assert_eq!(second[0].sequence, 4);
    assert_eq!(second[1].sequence, 5);
}

#[test]
pub(crate) fn sequence_exhaustion_is_permanent_and_poll_reports_it_at_the_tail() {
    let ring = EventRing::new();
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX;
        core.reserved = 0;
    }
    // Subscribing now places the cursor exactly at the tail.
    let sub = ring.subscribe().unwrap();
    assert!(ring.reserve_trace(1).is_err(), "no headroom left");
    assert!(ring.is_exhausted());
    assert!(ring.reserve_trace(1).is_err(), "exhaustion is permanent");
    // Caught up to the tail with no live permit: explicit Exhausted error.
    assert!(matches!(
        ring.poll_events(sub, MAX_POLL),
        Err(CadError::InvalidInput(_))
    ));
    // An unknown subscription is still an explicit unknown-id error.
    assert!(matches!(
        ring.poll_events(SubscriptionId(12345), MAX_POLL),
        Err(CadError::ResourceMissing(_))
    ));
}

#[test]
pub(crate) fn exhausted_ring_delivers_committed_events_then_reports_at_the_tail() {
    let ring = EventRing::new();
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 2;
        core.reserved = 0;
    }
    let sub = ring.subscribe().unwrap(); // cursor at the tail (MAX - 2)
    let mut first = ring.reserve_trace(1).unwrap();
    let mut second = ring.reserve_trace(1).unwrap();
    assert!(
        ring.reserve_trace(1).is_err(),
        "no headroom for a new admission"
    );
    assert!(ring.is_exhausted());

    // At the tail with live permits: empty events, never a premature error.
    let poll = ring.poll_events(sub, MAX_POLL).unwrap();
    assert!(matches!(poll, EventPoll::Events(ref events) if events.is_empty()));

    // The already-committed permits still fulfil their promised slots.
    assert_eq!(first.publish(envelope()).unwrap(), u64::MAX - 2);
    assert_eq!(second.publish(envelope()).unwrap(), u64::MAX - 1);
    let EventPoll::Events(events) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("committed events must be readable");
    };
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].sequence, u64::MAX - 2);
    assert_eq!(events[1].sequence, u64::MAX - 1);

    // Drained, no live permits left: now the explicit Exhausted error.
    assert!(matches!(
        ring.poll_events(sub, MAX_POLL),
        Err(CadError::InvalidInput(_))
    ));
}

#[test]
pub(crate) fn exhausted_ring_drains_lag_then_retained_events() {
    let ring = EventRing::with_capacity(4);
    let sub = ring.subscribe().unwrap(); // cursor 0
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 4;
        core.reserved = 0;
    }
    let mut first = ring.reserve_trace(2).unwrap();
    let mut second = ring.reserve_trace(2).unwrap();
    assert!(ring.reserve_trace(1).is_err());
    assert!(ring.is_exhausted());
    first.publish_batch(vec![envelope(), envelope()]).unwrap();
    second.publish_batch(vec![envelope(), envelope()]).unwrap();

    // Old records were still readable: first an explicit lag to the oldest.
    let lag = ring.poll_events(sub, MAX_POLL).unwrap();
    assert!(matches!(
        lag,
        EventPoll::Lagged { next_sequence, .. } if next_sequence == u64::MAX - 4
    ));
    let EventPoll::Events(events) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("retained events must be readable");
    };
    assert_eq!(events.len(), 4);
    assert_eq!(events[0].sequence, u64::MAX - 4);
    assert_eq!(events[3].sequence, u64::MAX - 1);

    // Drained at the tail with no live permits: explicit Exhausted error.
    assert!(matches!(
        ring.poll_events(sub, MAX_POLL),
        Err(CadError::InvalidInput(_))
    ));
}

#[test]
pub(crate) fn single_last_finished_event_is_delivered_before_exhaustion() {
    let ring = EventRing::new();
    let mut permit = ring.reserve_trace(1).unwrap();
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 1;
    }
    let sub = ring.subscribe().unwrap(); // cursor at the tail (MAX - 1)
    assert!(ring.reserve_trace(1).is_err(), "admission closes");
    assert!(ring.is_exhausted());

    // Live permit at the tail: empty events, not a premature error.
    assert!(matches!(
        ring.poll_events(sub, MAX_POLL).unwrap(),
        EventPoll::Events(ref events) if events.is_empty()
    ));

    // The single last finished trace is delivered with its real sequence.
    assert_eq!(permit.publish(envelope()).unwrap(), u64::MAX - 1);
    let EventPoll::Events(events) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("the last event must be delivered");
    };
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].sequence, u64::MAX - 1);

    // Only the next poll reports Exhausted.
    assert!(matches!(
        ring.poll_events(sub, MAX_POLL),
        Err(CadError::InvalidInput(_))
    ));
}

#[test]
pub(crate) fn final_batch_is_delivered_with_real_sequences_before_exhaustion() {
    let ring = EventRing::new();
    let mut first = ring.reserve_trace(2).unwrap();
    let mut second = ring.reserve_trace(2).unwrap();
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 4;
    }
    let sub = ring.subscribe().unwrap(); // cursor at the tail (MAX - 4)
    assert!(ring.reserve_trace(1).is_err());
    assert!(ring.is_exhausted());

    assert_eq!(
        first.publish_batch(vec![envelope(), envelope()]).unwrap(),
        vec![u64::MAX - 4, u64::MAX - 3]
    );
    let EventPoll::Events(first_events) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("the first batch must be delivered");
    };
    assert_eq!(first_events.len(), 2);

    // The final batch is delivered with its real sequences, before any error.
    assert_eq!(
        second.publish_batch(vec![envelope(), envelope()]).unwrap(),
        vec![u64::MAX - 2, u64::MAX - 1]
    );
    let EventPoll::Events(last) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("the final batch must be delivered, not dropped");
    };
    assert_eq!(
        last.iter().map(|event| event.sequence).collect::<Vec<_>>(),
        vec![u64::MAX - 2, u64::MAX - 1]
    );

    // Only the following poll reports Exhausted.
    assert!(matches!(
        ring.poll_events(sub, MAX_POLL),
        Err(CadError::InvalidInput(_))
    ));
}

#[test]
pub(crate) fn limit_zero_does_not_misreport_exhaustion_for_unread_events() {
    let ring = EventRing::new();
    let sub = ring.subscribe().unwrap();
    publish_one(&ring);
    publish_one(&ring);
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX;
        core.reserved = 0;
    }
    assert!(ring.reserve_trace(1).is_err());
    assert!(ring.is_exhausted());

    // limit 0 must not advance the cursor, so the unread events keep the ring
    // away from the tail and this is empty events, not an Exhausted error.
    let poll = ring.poll_events(sub, 0).unwrap();
    assert!(matches!(poll, EventPoll::Events(ref events) if events.is_empty()));

    // The unread events remain readable afterwards.
    let EventPoll::Events(events) = ring.poll_events(sub, MAX_POLL).unwrap() else {
        panic!("unread events must remain readable");
    };
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].sequence, 0);
    assert_eq!(events[1].sequence, 1);
}

#[test]
pub(crate) fn reserved_permits_never_oversell_and_release_unused() {
    let ring = EventRing::new();
    assert_eq!(
        ring.outstanding_reserved(),
        0,
        "the ring holds no startup reservation"
    );
    assert_eq!(ring.next_sequence(), 0);
    let mut permit = ring.reserve_trace(TRACE_ALLOWANCE).unwrap();
    assert_eq!(ring.outstanding_reserved(), TRACE_ALLOWANCE);
    assert_eq!(
        ring.next_sequence(),
        0,
        "reserving does not advance the sequence"
    );
    permit.publish(envelope()).unwrap();
    assert_eq!(ring.next_sequence(), 1, "only publishing advances it");
    drop(permit);
    assert_eq!(
        ring.outstanding_reserved(),
        0,
        "drop returns the whole unused reservation"
    );
    assert!(
        ring.reserve_trace(0).is_ok(),
        "a zero reservation is a no-op"
    );
}

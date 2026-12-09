#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn new_admission_refused_at_capacity_but_existing_permits_still_publish() {
    let ring = EventRing::new();
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 4;
        core.reserved = 0;
    }
    // Two permits reserve the entire remaining headroom (4 slots).
    let mut first = ring.reserve_trace(2).unwrap();
    let mut second = ring.reserve_trace(2).unwrap();
    assert_eq!(ring.outstanding_reserved(), 4);

    // A new admission is permanently refused and closes admissions.
    assert!(ring.reserve_trace(1).is_err());
    assert!(ring.is_exhausted());

    // The already-committed permits must still be fulfilled without wrapping.
    let first_seqs = first.publish_batch(vec![envelope(), envelope()]).unwrap();
    let second_seqs = second.publish_batch(vec![envelope(), envelope()]).unwrap();
    assert_eq!(first_seqs, vec![u64::MAX - 4, u64::MAX - 3]);
    assert_eq!(second_seqs, vec![u64::MAX - 2, u64::MAX - 1]);
    assert_eq!(ring.next_sequence(), u64::MAX);

    // No new request may start.
    assert!(ring.reserve_trace(1).is_err());
}

#[test]
pub(crate) fn publish_batch_rejects_atomically_without_partial_commit() {
    let ring = EventRing::new();
    let mut permit = ring.reserve_trace(TRACE_ALLOWANCE).unwrap();

    // 17 > the 16-event allowance: rejected with zero state change.
    let too_many: Vec<EventEnvelope> = (0..17).map(|_| envelope()).collect();
    assert!(matches!(
        permit.publish_batch(too_many),
        Err(RequestError::Execution(CadError::Invariant(_)))
    ));
    assert_eq!(permit.remaining(), TRACE_ALLOWANCE);
    assert_eq!(ring.next_sequence(), 0);
    assert_eq!(ring.outstanding_reserved(), TRACE_ALLOWANCE);

    // A batch that fits publishes whole and preserves Arc-shared payloads.
    let batch: Vec<EventEnvelope> = (0..2).map(|_| envelope()).collect();
    assert_eq!(permit.publish_batch(batch).unwrap(), vec![0, 1]);
    assert_eq!(ring.next_sequence(), 2);
    assert_eq!(permit.remaining(), TRACE_ALLOWANCE - 2);

    // Insufficient sequence headroom is refused atomically too.
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 1;
    }
    let overflow: Vec<EventEnvelope> = (0..4).map(|_| envelope()).collect();
    assert!(matches!(
        permit.publish_batch(overflow),
        Err(RequestError::Execution(CadError::Invariant(_)))
    ));
    assert_eq!(ring.next_sequence(), u64::MAX - 1, "no partial commit");
    assert_eq!(permit.remaining(), TRACE_ALLOWANCE - 2, "permit untouched");
}

#[test]
pub(crate) fn reservation_cannot_exceed_sequence_headroom() {
    let ring = EventRing::new();
    {
        let mut core = ring.core.borrow_mut();
        core.next_sequence = u64::MAX - 2;
        core.reserved = 0;
    }
    assert!(ring.reserve_trace(3).is_err(), "3 > 2 headroom is refused");
    assert!(ring.is_exhausted());
}

#[test]
pub(crate) fn trace_permit_cannot_publish_beyond_its_reservation() {
    let ring = EventRing::new();
    let mut permit = ring.reserve_trace(1).unwrap();
    permit.publish(envelope()).unwrap();
    assert!(
        matches!(
            permit.publish(envelope()),
            Err(RequestError::Execution(CadError::Invariant(_)))
        ),
        "a spent permit refuses rather than faking success"
    );
}

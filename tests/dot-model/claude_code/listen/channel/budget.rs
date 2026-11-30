use super::*;

#[test]
fn waits_for_room_beyond_its_bound_and_stops_once_closed() {
    let budget = Budget::default();

    assert!(budget.take(MOST_QUEUED_BYTES + 1));
    assert!(!budget.take(1));
    budget.give_back(MOST_QUEUED_BYTES + 1);
    assert!(budget.take(MOST_QUEUED_BYTES));
    assert!(!budget.take(1));
    budget.close();
    assert!(!budget.wait_for(1));
}

#[test]
fn a_kept_piece_holds_its_bytes_until_it_is_dropped() {
    let budget = Arc::new(Budget::default());
    assert!(budget.take(3));

    let kept = Kept::within(b"one".to_vec(), &budget, 3);
    let held = budget.spent.load(Ordering::Acquire);
    drop(kept);

    assert_eq!(held, 3);
    assert_eq!(budget.spent.load(Ordering::Acquire), 0);
    assert_eq!(&*Kept::new(b"free".to_vec()), b"free");
}

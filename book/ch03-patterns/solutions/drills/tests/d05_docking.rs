// Copy of book/ch03-patterns/drills/tests/d05_docking.rs, run against the solution crate.
use ch03_drills_solution::d05_docking::*;

#[test]
fn happy_path() {
    let s = Docking::Approaching { distance: 15 };
    let s = s.next(Event::Closer(10)).unwrap();
    assert_eq!(s, Docking::Approaching { distance: 5 });
    let s = s.next(Event::Closer(9)).unwrap();
    assert_eq!(s, Docking::Approaching { distance: 0 }, "saturates at 0");
    let s = s.next(Event::RequestClearance).unwrap();
    assert_eq!(s, Docking::AwaitingClearance);
    let s = s.next(Event::Granted { bay: 4 }).unwrap();
    assert_eq!(s, Docking::Cleared { bay: 4 });
    let s = s.next(Event::Touchdown).unwrap();
    assert_eq!(s, Docking::Docked { bay: 4 });
}

#[test]
fn denied_means_go_around() {
    let s = Docking::AwaitingClearance.next(Event::Denied).unwrap();
    assert_eq!(s, Docking::Approaching { distance: 10 });
}

#[test]
fn too_far_to_request() {
    let err = Docking::Approaching { distance: 3 }
        .next(Event::RequestClearance)
        .unwrap_err();
    assert_eq!(
        err,
        InvalidTransition {
            state: Docking::Approaching { distance: 3 },
            event: Event::RequestClearance
        },
        "both the state and the event come back"
    );
}

#[test]
fn abort_from_any_active_state() {
    for state in [
        Docking::Approaching { distance: 9 },
        Docking::AwaitingClearance,
        Docking::Cleared { bay: 2 },
    ] {
        let next = state.next(Event::Abort("engine fire".into())).unwrap();
        assert_eq!(
            next,
            Docking::Aborted {
                reason: "engine fire".into()
            }
        );
    }
}

#[test]
fn cannot_abort_when_finished() {
    for state in [
        Docking::Docked { bay: 1 },
        Docking::Aborted {
            reason: "earlier".into(),
        },
    ] {
        let err = state.clone().next(Event::Abort("late".into())).unwrap_err();
        assert_eq!(err.state, state);
        assert_eq!(err.event, Event::Abort("late".into()));
    }
}

#[test]
fn other_invalid_transitions() {
    assert!(Docking::AwaitingClearance.next(Event::Touchdown).is_err());
    assert!(Docking::Cleared { bay: 1 }.next(Event::Closer(1)).is_err());
    assert!(
        Docking::Docked { bay: 1 }
            .next(Event::Granted { bay: 2 })
            .is_err()
    );
    assert!(
        Docking::Approaching { distance: 0 }
            .next(Event::Granted { bay: 1 })
            .is_err()
    );
}

#[test]
fn run_sequences() {
    let ok = run(
        5,
        vec![
            Event::Closer(5),
            Event::RequestClearance,
            Event::Granted { bay: 7 },
            Event::Touchdown,
        ],
    );
    assert_eq!(ok, Ok(Docking::Docked { bay: 7 }));

    let stopped = run(
        5,
        vec![
            Event::Closer(5),
            Event::Touchdown, // invalid here
            Event::RequestClearance,
        ],
    );
    assert_eq!(
        stopped,
        Err(InvalidTransition {
            state: Docking::Approaching { distance: 0 },
            event: Event::Touchdown
        })
    );
    assert_eq!(run(3, vec![]), Ok(Docking::Approaching { distance: 3 }));
}

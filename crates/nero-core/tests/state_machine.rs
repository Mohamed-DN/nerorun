use nero_core::state::{StepState, Transition};
use proptest::prelude::*;

use StepState::*;
use Transition as T;

const ALL_STATES: [StepState; 8] = [
    Pending, Ready, Running, Blocked, Passed, Failed, Skipped, Cancelled,
];
const ALL_TRANSITIONS: [Transition; 9] = [
    T::MakeReady,
    T::Start,
    T::Block,
    T::Unblock,
    T::Pass,
    T::Fail,
    T::Skip,
    T::Cancel,
    T::Retry,
];

/// The full table of allowed moves (masterplan §7).
fn allowed(from: StepState, t: Transition) -> Option<StepState> {
    match (from, t) {
        (Pending, T::MakeReady) => Some(Ready),
        (Pending, T::Skip) | (Ready, T::Skip) => Some(Skipped),
        (Pending, T::Cancel) | (Ready, T::Cancel) | (Running, T::Cancel) | (Blocked, T::Cancel) => {
            Some(Cancelled)
        }
        (Ready, T::Start) => Some(Running),
        (Ready, T::Block) | (Running, T::Block) => Some(Blocked),
        (Blocked, T::Unblock) => Some(Ready),
        (Running, T::Pass) => Some(Passed),
        (Running, T::Fail) => Some(Failed),
        (Failed, T::Retry) => Some(Ready),
        _ => None,
    }
}

#[test]
fn transition_table_is_exact() {
    for from in ALL_STATES {
        for t in ALL_TRANSITIONS {
            let got = from.apply(t);
            match allowed(from, t) {
                Some(to) => assert_eq!(got, Ok(to), "{from:?} --{t:?}--> {to:?}"),
                None => assert!(got.is_err(), "{from:?} --{t:?}--> must be rejected"),
            }
        }
    }
}

#[test]
fn terminal_states() {
    for s in ALL_STATES {
        assert_eq!(
            s.is_terminal(),
            matches!(s, Passed | Skipped | Cancelled),
            "{s:?}"
        );
    }
}

#[test]
fn display_uses_masterplan_names() {
    assert_eq!(Pending.to_string(), "PENDING");
    assert_eq!(Cancelled.to_string(), "CANCELLED");
}

proptest! {
    #[test]
    fn no_sequence_leaves_a_terminal_state(seq in proptest::collection::vec(0usize..9, 0..40)) {
        let mut state = Pending;
        for i in seq {
            let was_terminal = state.is_terminal();
            if let Ok(next) = state.apply(ALL_TRANSITIONS[i]) {
                prop_assert!(!was_terminal, "left terminal state {state:?}");
                state = next;
            }
        }
    }
}

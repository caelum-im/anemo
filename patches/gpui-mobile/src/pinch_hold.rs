//! Caelum: keeps the fingers of a pinch from GPUI.
//!
//! [`crate::pinch`] tells of a pinch besides the touches, which still reach
//! GPUI. Its recognizer follows the first finger, so what is pinched would
//! also be dragged by it, and jump into a pan with the finger left at the end.
//! So when a pinch starts, the first finger's touch is cancelled (whatever it
//! was becoming: a tap, a long press, a pan or a claimed drag), and no finger
//! reaches GPUI until all that were down in the pinch have lifted.

use crate::pinch::PointerPhase;

/// What to do with a touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    /// Relay it to GPUI.
    Pass,
    /// Keep it from GPUI.
    Hold,
    /// Keep it from GPUI, and cancel there the touch of this pointer, which
    /// was last at this position.
    Cancel(i32, (f32, f32)),
}

#[derive(Default)]
pub(crate) struct PinchHold {
    /// The pointers down that GPUI knows of, with where they last were.
    passed: Vec<(i32, (f32, f32))>,
    /// The pointers down that are kept from it.
    held: Vec<i32>,
}

impl PinchHold {
    /// Takes in what the pointer `id` did, and whether that is part of a pinch.
    pub(crate) fn touch(
        &mut self,
        id: i32,
        phase: PointerPhase,
        at: (f32, f32),
        pinches: bool,
    ) -> Step {
        match phase {
            PointerPhase::Down => {
                if pinches {
                    self.held.push(id);
                    // A pinch starts with the second finger down, so there is
                    // one other at most.
                    return match self.passed.pop() {
                        Some((first, last)) => {
                            self.held.push(first);
                            Step::Cancel(first, last)
                        }
                        None => Step::Hold,
                    };
                }
                if !self.held.is_empty() {
                    self.held.push(id);
                    return Step::Hold;
                }
                self.passed.push((id, at));
                Step::Pass
            }
            PointerPhase::Move => {
                if self.held.contains(&id) {
                    return Step::Hold;
                }
                if let Some((_, last)) = self.passed.iter_mut().find(|(other, _)| *other == id) {
                    *last = at;
                }
                Step::Pass
            }
            PointerPhase::Up | PointerPhase::Cancel => {
                if self.held.contains(&id) {
                    self.held.retain(|other| *other != id);
                    return Step::Hold;
                }
                self.passed.retain(|(other, _)| *other != id);
                Step::Pass
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pinch::PinchTracker;
    use PointerPhase::*;

    /// Both, as `AndroidWindow` runs them.
    #[derive(Default)]
    struct Fingers(PinchTracker, PinchHold);

    impl Fingers {
        fn touch(&mut self, id: i32, phase: PointerPhase, at: (f32, f32)) -> Step {
            let pinch = self.0.update(id, phase, at.0, at.1);
            self.1.touch(id, phase, at, pinch.is_some())
        }
    }

    #[test]
    fn one_finger_passes_through() {
        let mut fingers = Fingers::default();
        assert_eq!(fingers.touch(7, Down, (10., 10.)), Step::Pass);
        assert_eq!(fingers.touch(7, Move, (30., 10.)), Step::Pass);
        assert_eq!(fingers.touch(7, Up, (30., 10.)), Step::Pass);
    }

    #[test]
    fn a_pinch_cancels_the_first_finger_and_holds_both() {
        let mut fingers = Fingers::default();
        fingers.touch(0, Down, (100., 100.));
        fingers.touch(0, Move, (100., 110.));
        assert_eq!(
            fingers.touch(1, Down, (100., 210.)),
            Step::Cancel(0, (100., 110.))
        );
        assert_eq!(fingers.touch(0, Move, (100., 120.)), Step::Hold);
        assert_eq!(fingers.touch(1, Move, (100., 260.)), Step::Hold);
        assert_eq!(fingers.touch(0, Up, (100., 120.)), Step::Hold);
        // The finger left down stays away from GPUI.
        assert_eq!(fingers.touch(1, Move, (90., 250.)), Step::Hold);
        assert_eq!(fingers.touch(1, Up, (90., 250.)), Step::Hold);
        // Then all is as before.
        assert_eq!(fingers.touch(0, Down, (10., 10.)), Step::Pass);
    }

    #[test]
    fn a_finger_put_down_again_pinches_without_cancelling() {
        let mut fingers = Fingers::default();
        fingers.touch(0, Down, (0., 0.));
        fingers.touch(1, Down, (0., 100.));
        fingers.touch(1, Up, (0., 100.));
        // GPUI knows nothing of finger 0 any more.
        assert_eq!(fingers.touch(1, Down, (0., 50.)), Step::Hold);
    }

    #[test]
    fn a_third_finger_is_held_until_it_lifts() {
        let mut fingers = Fingers::default();
        fingers.touch(0, Down, (0., 0.));
        fingers.touch(1, Down, (0., 100.));
        assert_eq!(fingers.touch(2, Down, (50., 50.)), Step::Hold);
        fingers.touch(0, Up, (0., 0.));
        fingers.touch(1, Up, (0., 100.));
        assert_eq!(fingers.touch(2, Move, (60., 50.)), Step::Hold);
        assert_eq!(fingers.touch(2, Up, (60., 50.)), Step::Hold);
        assert_eq!(fingers.touch(3, Down, (0., 0.)), Step::Pass);
    }
}

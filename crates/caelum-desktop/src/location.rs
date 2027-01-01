// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Finds out where the computer is, which the system asks the user about or
//! lets them set.

use std::sync::Arc;
#[cfg(any(target_os = "macos", windows))]
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender, TryRecvError};
use caelum_core::{Following, Location, LocationFollower, app};
use caelum_ui::Locator;

#[cfg(target_os = "linux")]
#[path = "location/linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "location/macos.rs"]
mod system;
#[cfg(windows)]
#[path = "location/windows.rs"]
mod system;

/// A place, or why there is none, for the user.
type Found = Result<Location, String>;

/// How long to look before giving up, where one place is asked for.
const PATIENCE: Duration = Duration::from_secs(30);
/// How often to see whether there is one.
const LOOK: Duration = Duration::from_millis(100);

/// What the system's part follows the computer with: `None` where it cannot.
pub fn follower() -> Option<LocationFollower> {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    return system::follower();
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    None
}

/// Asks once: follows the computer until it is known where that is.
pub fn locator() -> Option<Locator> {
    let follow = follower()?;
    Some(Arc::new(move || once(follow())))
}

/// The first place of `following`, which goes on until then.
fn once(following: Following) -> Receiver<Found> {
    let (tell, found) = async_channel::bounded(1);
    let spawned = std::thread::Builder::new()
        .name("location".into())
        .spawn(move || {
            // All of it: with only its places in here, the rest would be
            // dropped outside, which ends it before there is one.
            let following = following;
            first(&following.places, &tell, PATIENCE);
        });
    if let Err(e) = spawned {
        log::warn!("finding out where this computer is: {e}");
    }
    found
}

/// Passes on the first of `places`, unless the user stops waiting for it.
fn first(places: &Receiver<Found>, tell: &Sender<Found>, patience: Duration) {
    let start = Instant::now();
    while !tell.is_closed() {
        match places.try_recv() {
            Ok(found) => {
                tell.try_send(found).ok();
                return;
            }
            Err(TryRecvError::Closed) => return,
            Err(TryRecvError::Empty) if start.elapsed() > patience => {
                let late = "This computer took too long to find out where it is.";
                tell.try_send(Err(late.to_owned())).ok();
                return;
            }
            Err(TryRecvError::Empty) => std::thread::sleep(LOOK),
        }
    }
}

/// Says that the user, or whoever runs the computer, does not allow it, and
/// `way`, where to change that.
fn not_allowed(way: &str) -> String {
    format!(
        "{} is not allowed to see where this computer is. {way}",
        app().name
    )
}

/// A place the system found, with how many metres off it may be.
fn place(latitude: f64, longitude: f64, accuracy: f64) -> Option<Location> {
    let mut here = Location::new(latitude, longitude)?;
    here.accuracy = Some(accuracy).filter(|a| a.is_finite() && *a >= 0.);
    Some(here)
}

/// Whether nobody wants to know any more, for callbacks that come later.
#[cfg(any(target_os = "macos", windows))]
#[derive(Clone, Default)]
struct Stopped(Arc<AtomicBool>);

#[cfg(any(target_os = "macos", windows))]
impl Stopped {
    fn set(&self) {
        self.0.store(true, Relaxed);
    }

    fn get(&self) -> bool {
        self.0.load(Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asking_once_does_not_stop_before_there_is_a_place() {
        let here = place(52.5, 13.4, 20.).unwrap();
        let (sender, places) = async_channel::unbounded();
        let (stop, stopped) = async_channel::bounded::<()>(1);
        let found = once(Following::new(places, move || drop(stop)));
        // As the system's part does, it says nothing more once stopped.
        std::thread::sleep(LOOK);
        assert!(!stopped.is_closed(), "stopped before there was a place");
        sender.try_send(Ok(here.clone())).unwrap();
        assert_eq!(found.recv_blocking().unwrap(), Ok(here));
        // Then it does stop.
        assert!(stopped.recv_blocking().is_err());
    }

    #[test]
    fn the_first_place_will_do() {
        let here = place(52.5, 13.4, 20.).unwrap();
        assert_eq!(here.accuracy, Some(20.));
        assert_eq!(place(52.5, 13.4, -1.).unwrap().accuracy, None);
        assert_eq!(place(152.5, 13.4, 1.), None);
        let look = |found: Vec<Found>, patience| {
            let (sender, places) = async_channel::unbounded();
            for found in found {
                sender.try_send(found).unwrap();
            }
            // Not allowed, unless there is still patience to lose.
            let open = (patience == Duration::ZERO).then_some(sender);
            let (tell, told) = async_channel::bounded(1);
            first(&places, &tell, patience);
            drop((open, tell));
            told.try_recv().ok()
        };
        let there = place(1., 2., 3.).unwrap();
        let both = vec![Ok(here.clone()), Ok(there)];
        assert_eq!(look(both, PATIENCE), Some(Ok(here)));
        assert_eq!(look(vec![], PATIENCE), None);
        assert!(look(vec![], Duration::ZERO).unwrap().is_err());
    }
}

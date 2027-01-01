// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Asks macOS, whose Location Services ask the user the first time.
//!
//! Its location manager tells the thread it was made on, if that runs
//! events, so all of this happens on the main thread.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use async_channel::Sender;
use caelum_core::{Following, LocationFollower};
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_core_location::{
    CLAuthorizationStatus, CLError, CLLocation, CLLocationManager, CLLocationManagerDelegate,
    kCLLocationAccuracyBest,
};
use objc2_foundation::{NSArray, NSBundle, NSError, NSObject, NSObjectProtocol};

use super::{Found, Stopped, not_allowed, place};

/// How old a place can be, in seconds: the first can be one from long ago.
const FRESH: f64 = 60.;

/// How far to move before macOS says so again, in metres.
const STEP: f64 = 5.;

type Search = (Retained<CLLocationManager>, Retained<Delegate>);

thread_local! {
    /// What runs, on the main thread, until nobody wants to know any more.
    static SEARCHES: RefCell<HashMap<u64, Search>> = RefCell::default();
}

/// `None` outside an app bundle, for which macOS asks nobody.
pub fn follower() -> Option<LocationFollower> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(Arc::new(|| {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Relaxed);
        let (tell, places) = async_channel::unbounded();
        let stopped = Stopped::default();
        let gone = stopped.clone();
        DispatchQueue::main().exec_async(move || {
            if !gone.get() {
                let search = start(tell);
                SEARCHES.with_borrow_mut(|searches| searches.insert(id, search));
            }
        });
        Following::new(places, move || {
            stopped.set();
            DispatchQueue::main().exec_async(move || {
                let search = SEARCHES.with_borrow_mut(|searches| searches.remove(&id));
                if let Some((manager, _)) = search {
                    // SAFETY: on the thread it was made on.
                    unsafe {
                        manager.stopUpdatingLocation();
                        manager.setDelegate(None);
                    }
                }
            });
        })
    }))
}

fn start(tell: Sender<Found>) -> Search {
    let delegate = Delegate::new(tell);
    // SAFETY: on the main thread, which runs events, and the delegate is kept
    // for as long as the manager is, which has none after that.
    let manager = unsafe {
        let manager = CLLocationManager::new();
        manager.setDesiredAccuracy(kCLLocationAccuracyBest);
        manager.setDistanceFilter(STEP);
        // This tells the delegate whether it is allowed.
        manager.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        manager
    };
    (manager, delegate)
}

struct Ivars {
    tell: Sender<Found>,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this one does not
    // implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Ivars]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl CLLocationManagerDelegate for Delegate {
        // Also once it has a delegate.
        #[unsafe(method(locationManagerDidChangeAuthorization:))]
        fn authorization_changed(&self, manager: &CLLocationManager) {
            // SAFETY: on the thread it was made on.
            unsafe {
                match manager.authorizationStatus() {
                    CLAuthorizationStatus::NotDetermined => manager.requestWhenInUseAuthorization(),
                    CLAuthorizationStatus::Denied | CLAuthorizationStatus::Restricted => {
                        self.fail(not_allowed(
                            "You can allow that in System Settings, under Privacy & Security, \
                             Location Services.",
                        ))
                    }
                    _ => manager.startUpdatingLocation(),
                }
            }
        }

        #[unsafe(method(locationManager:didUpdateLocations:))]
        fn updated(&self, _: &CLLocationManager, locations: &NSArray<CLLocation>) {
            // The newest comes last.
            let Some(newest) = locations.lastObject() else {
                return;
            };
            // SAFETY: these only read it.
            let (there, accuracy, age) = unsafe {
                (
                    newest.coordinate(),
                    newest.horizontalAccuracy(),
                    -newest.timestamp().timeIntervalSinceNow(),
                )
            };
            // Without an accuracy, the coordinates mean nothing.
            if accuracy < 0. || age > FRESH {
                return;
            }
            if let Some(here) = place(there.latitude, there.longitude, accuracy) {
                self.ivars().tell.try_send(Ok(here)).ok();
            }
        }

        #[unsafe(method(locationManager:didFailWithError:))]
        fn failed(&self, _: &CLLocationManager, error: &NSError) {
            // It goes on looking, and what is not allowed was told above.
            let looking = [CLError::LocationUnknown, CLError::Denied];
            if looking.iter().any(|code| code.0 == error.code()) {
                return;
            }
            log::warn!("asking macOS where this computer is: {error}");
            self.fail("This computer could not find out where it is.".to_owned());
        }
    }
);

impl Delegate {
    fn new(tell: Sender<Found>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars { tell });
        // SAFETY: NSObject's `init` takes nothing.
        unsafe { msg_send![super(this), init] }
    }

    fn fail(&self, why: String) {
        self.ivars().tell.try_send(Err(why)).ok();
    }
}

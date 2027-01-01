// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Asks Windows, where the user allows it to all apps from outside the Store
//! at once, in the settings.

use std::sync::{Arc, Mutex, MutexGuard};

use async_channel::Sender;
use caelum_core::{Following, Location, LocationFollower};
use windows::Devices::Geolocation::{
    GeolocationAccessStatus, Geolocator, PositionAccuracy, PositionChangedEventArgs,
    PositionStatus, StatusChangedEventArgs,
};
use windows::Foundation::TypedEventHandler;
use windows::core::Result;

use super::{Found, Stopped, not_allowed, place};

/// How far to move before Windows says so again, in metres.
const STEP: f64 = 5.;

const FAILED: &str = "This computer could not find out where it is.";

/// What Windows follows the computer with, and what to stop that with.
type Search = Arc<Mutex<Option<(Geolocator, i64, i64)>>>;

pub fn follower() -> Option<LocationFollower> {
    Some(Arc::new(|| {
        let (tell, places) = async_channel::unbounded();
        let (search, stopped) = (Search::default(), Stopped::default());
        if let Err(e) = ask(tell.clone(), search.clone(), stopped.clone()) {
            failed(&e, &tell);
        }
        Following::new(places, move || {
            stopped.set();
            let search = lock(&search).take();
            if let Some((geolocator, moved, changed)) = search {
                geolocator.RemovePositionChanged(moved).ok();
                geolocator.RemoveStatusChanged(changed).ok();
            }
        })
    }))
}

fn lock(search: &Search) -> MutexGuard<'_, Option<(Geolocator, i64, i64)>> {
    search.lock().unwrap_or_else(|e| e.into_inner())
}

fn failed(e: &windows::core::Error, tell: &Sender<Found>) {
    log::warn!("asking Windows where this computer is: {e}");
    tell.try_send(Err(FAILED.to_owned())).ok();
}

fn refused(tell: &Sender<Found>) {
    let way = "You can allow that in the Windows settings, under Privacy & security, Location.";
    tell.try_send(Err(not_allowed(way))).ok();
}

/// Asks whether it is allowed, and starts then.
fn ask(tell: Sender<Found>, search: Search, stopped: Stopped) -> Result<()> {
    Geolocator::RequestAccessAsync()?.when(move |access| {
        // Held until it is known what to stop.
        let mut search = lock(&search);
        if stopped.get() {
            return;
        }
        let started = match access {
            Ok(GeolocationAccessStatus::Allowed) => start(&tell),
            Ok(_) => return refused(&tell),
            Err(e) => Err(e),
        };
        match started {
            Ok(started) => *search = Some(started),
            Err(e) => failed(&e, &tell),
        }
    })
}

fn start(tell: &Sender<Found>) -> Result<(Geolocator, i64, i64)> {
    let geolocator = Geolocator::new()?;
    geolocator.SetDesiredAccuracy(PositionAccuracy::High)?;
    geolocator.SetMovementThreshold(STEP)?;
    let found = tell.clone();
    // Windows says where it is once this listens, and then when that changes.
    let moved = geolocator.PositionChanged(&TypedEventHandler::<
        Geolocator,
        PositionChangedEventArgs,
    >::new(move |_, moved| {
        let here = moved.as_ref().map(read).transpose()?.flatten();
        if let Some(here) = here {
            found.try_send(Ok(here)).ok();
        }
        Ok(())
    }))?;
    let tell = tell.clone();
    let changed = geolocator.StatusChanged(&TypedEventHandler::<
        Geolocator,
        StatusChangedEventArgs,
    >::new(move |_, changed| {
        match changed.as_ref().map(|c| c.Status()).transpose()? {
            // Turned off since.
            Some(PositionStatus::Disabled) => refused(&tell),
            Some(PositionStatus::NotAvailable) => {
                tell.try_send(Err(FAILED.to_owned())).ok();
            }
            _ => {}
        }
        Ok(())
    }))?;
    Ok((geolocator, moved, changed))
}

fn read(moved: &PositionChangedEventArgs) -> Result<Option<Location>> {
    let there = moved.Position()?.Coordinate()?;
    let point = there.Point()?.Position()?;
    Ok(place(point.Latitude, point.Longitude, there.Accuracy()?))
}

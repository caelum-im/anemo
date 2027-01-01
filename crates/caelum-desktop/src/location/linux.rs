// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Asks GeoClue over D-Bus, the service desktops have for it. Whether an app
//! may know is up to the desktop's settings, or it asks the user.

use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use caelum_core::{Following, LocationFollower, app};
use futures_util::StreamExt as _;
use futures_util::future::{Either, select};
use zbus::zvariant::{ObjectPath, OwnedObjectPath};

use super::{Found, not_allowed, place};

#[zbus::proxy(
    interface = "org.freedesktop.GeoClue2.Manager",
    default_service = "org.freedesktop.GeoClue2",
    default_path = "/org/freedesktop/GeoClue2/Manager"
)]
trait Manager {
    fn get_client(&self) -> zbus::Result<OwnedObjectPath>;
}

#[zbus::proxy(
    interface = "org.freedesktop.GeoClue2.Client",
    default_service = "org.freedesktop.GeoClue2"
)]
trait Client {
    fn start(&self) -> zbus::Result<()>;
    fn stop(&self) -> zbus::Result<()>;

    #[zbus(property)]
    fn set_desktop_id(&self, id: &str) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_requested_accuracy_level(&self, level: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    fn location_updated(&self, old: ObjectPath<'_>, new: ObjectPath<'_>) -> zbus::Result<()>;
}

#[zbus::proxy(
    interface = "org.freedesktop.GeoClue2.Location",
    default_service = "org.freedesktop.GeoClue2"
)]
trait Place {
    #[zbus(property)]
    fn latitude(&self) -> zbus::Result<f64>;
    #[zbus(property)]
    fn longitude(&self) -> zbus::Result<f64>;
    #[zbus(property)]
    fn accuracy(&self) -> zbus::Result<f64>;
}

/// As exactly as can be, in GeoClue's `GClueAccuracyLevel`.
const EXACT: u32 = 8;
/// How long GeoClue may take to let the app in. It does not answer before the
/// desktop's agent, which says what apps may know, is there: at once, or a
/// moment after GeoClue started, but never where the desktop runs none.
const AGENT: Duration = Duration::from_secs(10);

pub fn follower() -> Option<LocationFollower> {
    Some(Arc::new(|| {
        let (tell, places) = async_channel::unbounded();
        // Closes once nobody wants to know any more.
        let (stop, stopped) = async_channel::bounded::<()>(1);
        let spawned = std::thread::Builder::new()
            .name("geoclue".into())
            .spawn(move || {
                async_io::block_on(async {
                    let followed = async {
                        let connection = zbus::Connection::system().await?;
                        follow(&connection, &tell, &stopped, AGENT).await
                    };
                    if let Err(e) = followed.await {
                        log::warn!("asking GeoClue where this computer is: {e}");
                        tell.try_send(Err(problem(&e))).ok();
                    }
                })
            });
        if let Err(e) = spawned {
            log::warn!("asking GeoClue where this computer is: {e}");
        }
        Following::new(places, move || drop(stop))
    }))
}

/// Tells of each place until `stopped` closes, or that GeoClue did not let the
/// app in for as long as `patience`.
async fn follow(
    connection: &zbus::Connection,
    tell: &Sender<Found>,
    stopped: &Receiver<()>,
    patience: Duration,
) -> zbus::Result<()> {
    let manager = ManagerProxy::new(connection).await?;
    let client = std::pin::pin!(manager.get_client());
    let late = std::pin::pin!(async_io::Timer::after(patience));
    let left = std::pin::pin!(stopped.recv());
    let enough = select(late, left);
    let client = match select(client, enough).await {
        Either::Left((client, _)) => client?,
        Either::Right((Either::Left(_), _)) => {
            log::warn!("GeoClue does not answer; is an agent for it running?");
            tell.try_send(Err(NO_AGENT.to_owned())).ok();
            return Ok(());
        }
        Either::Right((Either::Right(_), _)) => return Ok(()),
    };
    let client = ClientProxy::builder(connection)
        .path(client)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    client.set_desktop_id(app().id).await?;
    client.set_requested_accuracy_level(EXACT).await?;
    // Before it starts, so as not to miss the first.
    let mut moved = client.receive_location_updated().await?;
    let start = std::pin::pin!(client.start());
    // This waits while the desktop asks the user.
    match select(start, std::pin::pin!(stopped.recv())).await {
        Either::Left((started, _)) => started?,
        Either::Right(_) => return Ok(()),
    }
    loop {
        let stopped = std::pin::pin!(stopped.recv());
        let Either::Left((Some(signal), _)) = select(moved.next(), stopped).await else {
            break;
        };
        let there = PlaceProxy::builder(connection)
            .path(signal.args()?.new)?
            .cache_properties(zbus::proxy::CacheProperties::No)
            .build()
            .await?;
        let (latitude, longitude) = (there.latitude().await?, there.longitude().await?);
        if let Some(here) = place(latitude, longitude, there.accuracy().await?) {
            tell.try_send(Ok(here)).ok();
        }
    }
    client.stop().await
}

/// Why GeoClue does not answer, for the user.
const NO_AGENT: &str = "GeoClue does not answer. It waits for a program that says which apps may \
                        see where this computer is (a GeoClue agent), and none seems to be running.";

/// What went wrong, for the user.
fn problem(error: &zbus::Error) -> String {
    let name = match error {
        zbus::Error::MethodError(name, ..) => name.as_str(),
        zbus::Error::FDO(error) => match &**error {
            zbus::fdo::Error::AccessDenied(_) => "org.freedesktop.DBus.Error.AccessDenied",
            zbus::fdo::Error::ServiceUnknown(_) => "org.freedesktop.DBus.Error.ServiceUnknown",
            _ => "",
        },
        _ => "",
    };
    match name {
        "org.freedesktop.DBus.Error.AccessDenied" => {
            not_allowed("You can allow that in your desktop's privacy settings.")
        }
        "org.freedesktop.DBus.Error.ServiceUnknown" => {
            "This needs GeoClue, which is not installed on this computer.".to_owned()
        }
        _ => "This computer could not find out where it is.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;
    use std::sync::Mutex;
    use zbus::object_server::SignalEmitter;

    const CLIENT: &str = "/org/freedesktop/GeoClue2/Client/1";

    struct FakeManager {
        has_agent: bool,
    }

    #[zbus::interface(name = "org.freedesktop.GeoClue2.Manager")]
    impl FakeManager {
        async fn get_client(&self) -> OwnedObjectPath {
            if !self.has_agent {
                std::future::pending::<()>().await;
            }
            ObjectPath::from_static_str_unchecked(CLIENT).into()
        }
    }

    #[derive(Clone, Default)]
    struct Asked {
        desktop_id: String,
        level: u32,
        stopped: bool,
    }

    struct FakeClient {
        asked: Arc<Mutex<Asked>>,
        allows: bool,
    }

    #[zbus::interface(name = "org.freedesktop.GeoClue2.Client")]
    impl FakeClient {
        async fn start(
            &self,
            #[zbus(signal_emitter)] to: SignalEmitter<'_>,
        ) -> zbus::fdo::Result<()> {
            if !self.allows {
                return Err(zbus::fdo::Error::AccessDenied("no".into()));
            }
            let path = |path| ObjectPath::from_static_str_unchecked(path);
            Self::location_updated(&to, path("/"), path("/one")).await?;
            Self::location_updated(&to, path("/one"), path("/two")).await?;
            Ok(())
        }

        fn stop(&self) {
            self.asked.lock().unwrap().stopped = true;
        }

        #[zbus(property)]
        fn desktop_id(&self) -> String {
            self.asked.lock().unwrap().desktop_id.clone()
        }
        #[zbus(property)]
        fn set_desktop_id(&self, id: String) {
            self.asked.lock().unwrap().desktop_id = id;
        }
        #[zbus(property)]
        fn requested_accuracy_level(&self) -> u32 {
            self.asked.lock().unwrap().level
        }
        #[zbus(property)]
        fn set_requested_accuracy_level(&self, level: u32) {
            self.asked.lock().unwrap().level = level;
        }

        #[zbus(signal)]
        async fn location_updated(
            to: &SignalEmitter<'_>,
            old: ObjectPath<'_>,
            new: ObjectPath<'_>,
        ) -> zbus::Result<()>;
    }

    struct FakePlace(f64);

    #[zbus::interface(name = "org.freedesktop.GeoClue2.Location")]
    impl FakePlace {
        #[zbus(property)]
        fn latitude(&self) -> f64 {
            self.0
        }
        #[zbus(property)]
        fn longitude(&self) -> f64 {
            13.4
        }
        #[zbus(property)]
        fn accuracy(&self) -> f64 {
            30.
        }
    }

    /// Follows what a stand-in for GeoClue says, until `enough` came: what
    /// that was, how it ended, and what it was asked.
    fn followed(
        has_agent: bool,
        allows: bool,
        enough: usize,
    ) -> (Vec<Found>, zbus::Result<()>, Asked) {
        let asked = Arc::new(Mutex::new(Asked::default()));
        let client = FakeClient {
            asked: asked.clone(),
            allows,
        };
        let (ours, theirs) = UnixStream::pair().unwrap();
        async_io::block_on(async {
            let server = async {
                zbus::connection::Builder::async_io_unix_stream(theirs)
                    .server(zbus::Guid::generate())?
                    .p2p()
                    .serve_at(
                        "/org/freedesktop/GeoClue2/Manager",
                        FakeManager { has_agent },
                    )?
                    .serve_at(CLIENT, client)?
                    .serve_at("/one", FakePlace(52.5))?
                    .serve_at("/two", FakePlace(52.6))?
                    .build()
                    .await
            };
            let app = zbus::connection::Builder::async_io_unix_stream(ours)
                .p2p()
                .build();
            let (_server, app) = futures_util::try_join!(server, app).unwrap();
            let (tell, places) = async_channel::unbounded();
            let (stop, stopped) = async_channel::bounded(1);
            let gather = async {
                let mut found = Vec::new();
                while found.len() < enough {
                    found.push(places.recv().await.unwrap());
                }
                drop(stop);
                found
            };
            let patience = if has_agent {
                AGENT
            } else {
                Duration::from_millis(50)
            };
            let following = follow(&app, &tell, &stopped, patience);
            let (ended, found) = futures_util::join!(following, gather);
            let asked = asked.lock().unwrap().clone();
            (found, ended, asked)
        })
    }

    #[test]
    fn geoclue_says_where_the_computer_is() {
        caelum_core::start_app(&caelum_core::ANEMO, caelum_core::Backend::NONE);
        let (found, ended, asked) = followed(true, true, 2);
        ended.unwrap();
        let latitudes: Vec<f64> = found.iter().map(|f| f.as_ref().unwrap().latitude).collect();
        assert_eq!(latitudes, [52.5, 52.6]);
        assert_eq!(found[0].as_ref().unwrap().accuracy, Some(30.));
        assert_eq!((asked.desktop_id.as_str(), asked.level), (app().id, EXACT));
        assert!(asked.stopped);

        // The desktop may say no.
        let (_, ended, asked) = followed(true, false, 0);
        if let Err(e) = ended {
            assert!(problem(&e).contains("not allowed"), "{e}");
        }
        assert!(!asked.stopped);
    }

    #[test]
    fn a_desktop_without_an_agent_is_told_apart() {
        caelum_core::start_app(&caelum_core::ANEMO, caelum_core::Backend::NONE);
        let (found, ended, asked) = followed(false, true, 1);
        ended.unwrap();
        assert_eq!(found, [Err(NO_AGENT.to_owned())]);
        // It never got as far as saying who asks.
        assert_eq!(asked.desktop_id, "");
        // Whoever stops waiting does not wait for that.
        followed(false, true, 0).1.unwrap();
    }

    #[test]
    fn a_desktop_that_says_no_is_told_apart() {
        caelum_core::start_app(&caelum_core::ANEMO, caelum_core::Backend::NONE);
        let error = |error| problem(&zbus::Error::FDO(Box::new(error)));
        assert!(error(zbus::fdo::Error::AccessDenied(String::new())).contains("privacy settings"));
        assert!(error(zbus::fdo::Error::ServiceUnknown(String::new())).contains("GeoClue"));
        assert!(!error(zbus::fdo::Error::Failed(String::new())).contains("GeoClue"));
    }
}

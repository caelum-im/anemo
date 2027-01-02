// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Starts the app, and connects it to what is in the other files.

use std::rc::Rc;
use std::sync::Arc;

use anyhow::Context as _;
use caelum_core::Storage;
use caelum_native::notification_center::AppleNotifier;
use caelum_native::video::{self, NativeVideo};
use caelum_ui::PlatformHooks;
use gpui::TaskExt as _;

use crate::{files, screen, sound};

/// Runs the app. iOS ends it without returning from here.
pub fn main() -> anyhow::Result<()> {
    // To standard error, which Xcode shows, and `simctl launch --console`.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(
        "warn,tracing::span=error,caelum_core=info,caelum_matrix=info,caelum_ui=info,caelum_call=info",
    ))
    .init();

    let root = Storage::default_root().context("no data directory for this app")?;
    let storage = Storage::new(&root, true)?;
    files::leave_out_of_backups(&root);
    let (links_tx, links) = async_channel::unbounded();
    let app = gpui_platform::application().with_assets(caelum_ui::Assets);
    app.on_open_urls(move |urls| {
        for url in urls {
            links_tx.try_send(url).ok();
        }
    });
    app.run(move |cx| {
        caelum_ui::init(cx);
        // GPUI can only tell once there is a window.
        caelum_ui::set_appearance(screen::appearance(), cx);
        if screen::reduces_motion() {
            log::info!("the system turned animations off");
            cx.set_reduce_motion(true);
        }
        caelum_ui::observe_theme(|dark, _| screen::color_status_bar(dark), cx);
        screen::follow_keyboard();
        let hooks = PlatformHooks {
            links: Some(links),
            ..hooks()
        };
        let opened = caelum_ui::open_main_window(storage, hooks, true, cx);
        #[cfg(feature = "demo")]
        let opened = show_demo(opened, cx);
        opened.detach_and_log_err(cx);
    });
    Ok(())
}

/// Shows made-up chats once the window is open, if the environment asks.
#[cfg(feature = "demo")]
fn show_demo(
    opened: gpui::Task<anyhow::Result<()>>,
    cx: &mut gpui::App,
) -> gpui::Task<anyhow::Result<()>> {
    cx.spawn(async move |cx: &mut gpui::AsyncApp| {
        opened.await?;
        match std::env::var("CAELUM_DEMO").as_deref() {
            Ok("chats") => cx.update(|cx| caelum_ui::show_demo(false, cx)),
            Ok("room") => cx.update(|cx| caelum_ui::show_demo(true, cx)),
            _ => {}
        }
        Ok(())
    })
}

fn hooks() -> PlatformHooks {
    let audio = Rc::new(caelum_audio::Audio::new());
    let (notifier, notification_actions) = AppleNotifier::start().unzip();
    PlatformHooks {
        safe_area: Some(Arc::new(screen::safe_area)),
        keyboard_height: Some(Arc::new(screen::keyboard_height)),
        notifier,
        notification_actions,
        save_download: Some(Arc::new(files::save)),
        open_file: Some(Arc::new(files::share)),
        pick_file: Some(Arc::new(files::pick)),
        audio: Some(Rc::new(sound::IosAudio::new(audio.clone()))),
        video: Some(Rc::new(NativeVideo(audio))),
        read_still: Some(video::still_reader()),
        calls: Some(Rc::new(sound::IosCalls::default())),
        ..Default::default()
    }
}

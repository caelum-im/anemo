// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The main window as a whole, driven through a test window.

use std::rc::Rc;

use super::conversation::typing_line;
use super::navigation::BackTarget;
use super::open::SideTab;
use super::room_settings::RoomPage;
use super::spaces::SpaceChange;
use super::*;
use caelum_core::MessageState;
use caelum_core::{
    AccountId, Attachment, AttachmentKind, BackendCommand, BackendEvent, ChatLink, Conversation,
    ConversationCommand, ConversationId, ConversationKind, FoundMessage, JoinRule, Location,
    MediaCommand, MediaEvent, Message, MessageCommand, MessageKind, PackChange, Protocol, Revision,
    RoomCommand, RoomEvent, RoomPreview, SettingsField, SettingsForm, SettingsInput, Space,
    SpaceChild, Storage, ThreadCommand, ThreadSummary, TimelineEvent, Visit,
};
use gpui::{AppContext as _, Focusable as _, KeyUpEvent, TestAppContext, VisualTestContext};

#[gpui::test]
fn system_back_unwinds_one_layer_at_a_time(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let (press, requested) = async_channel::unbounded();
    let (enabled, changes) = async_channel::unbounded();
    let hooks = PlatformHooks {
        back: Some(crate::BackHooks {
            requested,
            set_enabled: Rc::new(move |on| enabled.try_send(on).unwrap()),
        }),
        ..Default::default()
    };
    let mut view = None;
    let window = cx.add_window(|window, cx| {
        let app = cx.new(|cx| CaelumApp::new(chat.clone(), hooks, window, cx));
        view = Some(app.clone());
        gpui_base::Root::new(app, window, cx)
    });
    let app = view.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let draw = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
    };
    let back = |cx: &mut VisualTestContext| {
        press.try_send(()).unwrap();
        draw(cx);
    };
    draw(&mut cx);
    assert!(changes.is_empty(), "initial sign-in is a root screen");

    let room = Conversation::new("!room:example.org", "Room", ConversationKind::Group);
    let id = room.id.clone();
    chat.update(&mut cx, |chat, cx| {
        chat.add_demo_account(
            Protocol::Matrix,
            "@me:example.org",
            vec![BackendEvent::Room(RoomEvent::ConversationUpserted(room))],
            cx,
        );
    });
    draw(&mut cx);
    assert!(changes.is_empty(), "the conversation list is a root screen");
    app.update_in(&mut cx, |app, window, cx| {
        app.open_conversation(id.clone(), cx);
        app.open_thread("$root".into(), window, cx);
        app.open.panel = Some(Panel::Notify);
    });
    draw(&mut cx);
    assert!(changes.try_recv().unwrap());
    back(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.open.shows(Panel::Notify)));
    assert!(chat.read_with(&cx, |chat, _| chat.thread.is_some()));
    back(&mut cx);
    chat.read_with(&cx, |chat, _| {
        assert!(chat.thread.is_none());
        assert_eq!(chat.active_conversation.as_ref(), Some(&id));
    });
    chat.update(&mut cx, |chat, cx| chat.list_threads(false, cx));
    back(&mut cx);
    chat.read_with(&cx, |chat, _| {
        assert!(chat.thread_list.is_none());
        assert_eq!(chat.active_conversation.as_ref(), Some(&id));
    });
    assert!(changes.is_empty(), "Back stays enabled inside the chat");
    back(&mut cx);
    assert!(chat.read_with(&cx, |chat, _| chat.active_conversation.is_none()));
    assert!(!changes.try_recv().unwrap());

    app.update_in(&mut cx, |app, window, cx| {
        app.start_adding_account(window, cx)
    });
    draw(&mut cx);
    assert!(changes.try_recv().unwrap());
    back(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.adding_account));
    assert!(!changes.try_recv().unwrap());

    app.update_in(&mut cx, |app, window, cx| {
        let account = chat.read(cx).active_account.clone().unwrap();
        app.security
            .update(cx, |panel, cx| panel.open(&account, window, cx));
    });
    draw(&mut cx);
    assert!(changes.try_recv().unwrap());
    back(&mut cx);
    assert!(!changes.try_recv().unwrap());

    chat.update(&mut cx, |chat, cx| {
        chat.accounts[0].crypto.recovery = crate::state::RecoveryTask::NewKey("test key".into());
        cx.notify();
    });
    draw(&mut cx);
    assert!(changes.try_recv().unwrap());
    back(&mut cx);
    assert!(chat.read_with(&cx, |chat, _| matches!(
        chat.accounts[0].crypto.recovery,
        crate::state::RecoveryTask::NewKey(_)
    )));
    assert!(changes.is_empty());
}

#[gpui::test]
fn each_conversation_keeps_its_own_draft(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let mut view = None;
    let window = cx.add_window(|window, cx| {
        let app = cx.new(|cx| CaelumApp::new(chat.clone(), PlatformHooks::default(), window, cx));
        view = Some(app.clone());
        gpui_base::Root::new(app, window, cx)
    });
    let app = view.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let ana = Conversation::new("!ana:example.net", "Ana", ConversationKind::Direct);
    let bo = Conversation::new("!bo:example.net", "Bo", ConversationKind::Direct);
    let (a, b) = (ana.id.clone(), bo.id.clone());
    chat.update(&mut cx, |chat, cx| {
        chat.add_demo_account(
            Protocol::Matrix,
            "@me:example.net",
            vec![
                BackendEvent::Room(RoomEvent::ConversationUpserted(ana)),
                BackendEvent::Room(RoomEvent::ConversationUpserted(bo)),
            ],
            cx,
        );
    });
    let write = |cx: &mut VisualTestContext, text: &str| {
        app.update_in(cx, |app, window, cx| {
            app.composer
                .update(cx, |s, cx| s.set_value(text.to_owned(), window, cx))
        });
    };
    let open = |cx: &mut VisualTestContext, id: &caelum_core::ConversationId| {
        app.update(cx, |app, cx| app.open_conversation(id.clone(), cx));
        cx.run_until_parked();
    };
    let written = |cx: &mut VisualTestContext| {
        app.read_with(cx, |app, cx| app.composer.read(cx).value().to_string())
    };

    open(&mut cx, &a);
    write(&mut cx, "for Ana");
    open(&mut cx, &b);
    assert_eq!(
        written(&mut cx),
        "",
        "Ana's text does not follow into Bo's chat"
    );
    write(&mut cx, "for Bo");
    open(&mut cx, &a);
    assert_eq!(written(&mut cx), "for Ana");

    // Editing a message borrows the composer; leaving keeps the draft
    // from before the edit, not the edited text.
    let mut own = Message::text("m1", "@me:example.net", "sent earlier", 1);
    own.own = true;
    app.update_in(&mut cx, |app, window, cx| {
        app.start_editing(&own, window, cx)
    });
    assert_eq!(written(&mut cx), "sent earlier");
    open(&mut cx, &b);
    assert_eq!(written(&mut cx), "for Bo");
    open(&mut cx, &a);
    assert_eq!(written(&mut cx), "for Ana");

    // Drafts outlive the app.
    chat.read_with(&cx, |chat, _| {
        let account = chat.active_account.clone().unwrap();
        let reloaded = crate::drafts::Drafts::load(dir.path().join("drafts.json"));
        assert_eq!(reloaded.get(&(account, b.clone(), None)), Some("for Bo"));
    });
}

#[test]
fn typing_line_names_up_to_three() {
    let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(typing_line(&[]), None);
    assert_eq!(typing_line(&names(&["Ana"])).unwrap(), "Ana is typing…");
    assert_eq!(
        typing_line(&names(&["Ana", "Kofi"])).unwrap(),
        "Ana and Kofi are typing…"
    );
    assert_eq!(
        typing_line(&names(&["A", "B", "C", "D"])).unwrap(),
        "Several people are typing…"
    );
}

/// A player whose sound, of 4 seconds, moves only when told.
#[derive(Default)]
struct DummyAudio(std::cell::Cell<Option<crate::PlaybackStatus>>);

impl DummyAudio {
    fn change(&self, change: impl FnOnce(&mut crate::PlaybackStatus)) {
        let mut status = self.0.get();
        status.as_mut().map(change);
        self.0.set(status);
    }
}

impl crate::AudioDevice for DummyAudio {
    fn play(&self, _: &std::path::Path) -> Result<(), String> {
        self.0.set(Some(crate::PlaybackStatus {
            position_ms: 0,
            duration_ms: Some(4000),
            playing: true,
            finished: false,
        }));
        Ok(())
    }
    fn pause(&self) {
        self.change(|s| s.playing = false);
    }
    fn resume(&self) {
        self.change(|s| s.playing = true);
    }
    fn stop(&self) {
        self.0.set(None);
    }
    fn seek(&self, ms: u64) {
        self.change(|s| s.position_ms = ms);
    }
    fn status(&self) -> Option<crate::PlaybackStatus> {
        self.0.get()
    }
    fn recording_extension(&self) -> String {
        "ogg".into()
    }
    fn start_recording(&self, _: &std::path::Path) -> crate::AudioTask<()> {
        Box::pin(std::future::ready(Ok(())))
    }
    fn level(&self) -> f32 {
        0.7
    }
    fn finish_recording(&self) -> crate::AudioTask<u64> {
        Box::pin(std::future::ready(Ok(2400)))
    }
    fn cancel_recording(&self) {}
}

/// A player whose video, 16 × 8 for 4 seconds, moves only when told.
#[derive(Default)]
struct DummyVideo {
    /// What it was asked to do.
    asked: std::cell::RefCell<Vec<String>>,
    state: std::cell::RefCell<Option<crate::VideoStatus>>,
    new_frame: std::cell::Cell<bool>,
}

impl DummyVideo {
    fn ask(&self, what: impl Into<String>, change: impl FnOnce(&mut crate::VideoStatus)) {
        self.asked.borrow_mut().push(what.into());
        change(self.state.borrow_mut().as_mut().unwrap());
    }

    fn asked(&self) -> Vec<String> {
        self.asked.take()
    }
}

struct DummyDevice {
    video: Rc<DummyVideo>,
    early: bool,
}

impl crate::VideoDevice for DummyDevice {
    fn open(
        &self,
        path: &std::path::Path,
        mime: &str,
    ) -> Result<Rc<dyn crate::VideoPlayer>, String> {
        assert!(path.is_file());
        Ok(self.start(format!("open {mime}")))
    }

    fn plays_early(&self) -> bool {
        self.early
    }

    fn open_arriving(
        &self,
        _: std::sync::Arc<caelum_core::Arriving>,
        mime: &str,
    ) -> Result<Rc<dyn crate::VideoPlayer>, String> {
        Ok(self.start(format!("open early {mime}")))
    }
}

impl DummyDevice {
    fn start(&self, how: String) -> Rc<DummyVideo> {
        self.video.state.replace(Some(crate::VideoStatus {
            playback: crate::PlaybackStatus {
                position_ms: 0,
                duration_ms: Some(4000),
                playing: true,
                finished: false,
            },
            loading: false,
            muted: false,
            size: Some((16, 8)),
            error: None,
        }));
        self.video.new_frame.set(true);
        self.video.ask(how, |_| {});
        self.video.clone()
    }
}

impl crate::VideoPlayer for DummyVideo {
    fn play(&self) {
        self.ask("play", |s| s.playback.playing = true);
    }
    fn pause(&self) {
        self.ask("pause", |s| s.playback.playing = false);
    }
    fn seek(&self, ms: u64) {
        self.ask(format!("seek {ms}"), |s| s.playback.position_ms = ms);
    }
    fn set_muted(&self, muted: bool) {
        self.ask(format!("mute {muted}"), |s| s.muted = muted);
    }
    fn status(&self) -> crate::VideoStatus {
        self.state.borrow().clone().unwrap()
    }
    fn frame(&self, _: (u32, u32)) -> Option<crate::VideoFrame> {
        self.new_frame.take().then(|| crate::VideoFrame {
            width: 16,
            height: 8,
            bgra: vec![255; 16 * 8 * 4],
        })
    }
}

#[allow(clippy::type_complexity)]
fn chat_fixture(
    cx: &mut TestAppContext,
) -> (
    VisualTestContext,
    Entity<CaelumApp>,
    Entity<ChatState>,
    async_channel::Receiver<BackendCommand>,
    tempfile::TempDir,
    AccountId,
) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let mut view = None;
    let window = cx.add_window(|window, cx| {
        let app = cx.new(|cx| {
            CaelumApp::new(
                chat.clone(),
                PlatformHooks {
                    audio: Some(Rc::new(DummyAudio::default())),
                    ..Default::default()
                },
                window,
                cx,
            )
        });
        view = Some(app.clone());
        gpui_base::Root::new(app, window, cx)
    });
    let app = view.unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    // With a screen reader connected, two elements with the same name for it
    let (id, rx) = chat.update(&mut vcx, |chat, cx| {
        chat.add_offline_account(
            Protocol::Matrix,
            "@me:example.org",
            vec![
                BackendEvent::Room(RoomEvent::ConversationUpserted(Conversation::new(
                    "!a:example.org",
                    "A",
                    ConversationKind::Group,
                ))),
                BackendEvent::Room(RoomEvent::ConversationUpserted(Conversation::new(
                    "!b:example.org",
                    "B",
                    ConversationKind::Group,
                ))),
            ],
            cx,
        )
    });
    app.update(&mut vcx, |app, cx| {
        app.open_conversation(ConversationId("!a:example.org".into()), cx)
    });
    vcx.run_until_parked();
    while rx.try_recv().is_ok() {}
    (vcx, app, chat, rx, dir, id)
}

fn photo() -> Message {
    let mut m = Message::text("42", "@bo:example.org", "", 100);
    m.attachment = Some(Attachment {
        kind: AttachmentKind::Image,
        name: "photo.jpg".into(),
        mime: Some("image/jpeg".into()),
        ..Default::default()
    });
    m
}

/// A voice message goes on in another conversation, under a bar that leads
/// back to it, even though Matrix numbers its messages anew by then.
#[gpui::test]
fn audio_goes_on_in_another_conversation(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let voice = |number: &str| {
        let mut m = Message::text(number, "@bo:example.org", "", 100);
        m.event_id = Some("$voice".into());
        m.sender_name = "Bo".into();
        m.attachment = Some(Attachment {
            kind: AttachmentKind::Audio,
            name: "voice.ogg".into(),
            mime: Some("audio/ogg".into()),
            voice: true,
            ..Default::default()
        });
        m
    };
    let load = |cx: &mut VisualTestContext, messages: Vec<Message>| {
        chat.update(cx, |chat, cx| {
            let conversation = ConversationId("!a:example.org".into());
            let reset = TimelineEvent::TimelineReset {
                conversation: conversation.clone(),
                messages,
            };
            let page = TimelineEvent::HistoryPageFinished {
                conversation,
                thread: None,
                error: None,
            };
            for event in [reset, page] {
                chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
            }
        });
        cx.run_until_parked();
    };
    let audio = app.read_with(&cx, |app, _| app.hooks.audio.clone().unwrap());
    load(&mut cx, vec![voice("1")]);
    app.update(&mut cx, |app, cx| app.toggle_play(&voice("1"), cx));
    // The download ends once the conversation is no longer open.
    let other = ConversationId("!b:example.org".into());
    app.update(&mut cx, |app, cx| app.open_conversation(other, cx));
    cx.run_until_parked();
    let path = std::iter::from_fn(|| rx.try_recv().ok())
        .find_map(|command| match command {
            BackendCommand::Media(MediaCommand::SaveMedia { path, .. }) => Some(path),
            _ => None,
        })
        .unwrap();
    std::fs::write(&path, b"sound").unwrap();
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id.clone(), BackendEvent::Media(MediaEvent::Saved(path)), cx)
    });
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    let playing = || audio.status().is_some_and(|s| s.playing);
    assert!(playing());

    let bar =
        |cx: &VisualTestContext| app.read_with(cx, |app, cx| app.playing_elsewhere(cx).is_some());
    assert!(bar(&cx));
    app.update(&mut cx, |app, cx| app.toggle_playing(cx));
    assert!(!playing() && audio.status().is_some());
    app.update(&mut cx, |app, cx| app.toggle_playing(cx));
    assert!(playing());

    app.update_in(&mut cx, |app, window, cx| app.show_playing(window, cx));
    cx.run_until_parked();
    load(&mut cx, vec![voice("7")]);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.open.jumped.as_deref(), Some("7"));
    });
    assert!(!bar(&cx));
    // The message's own button is the one that steers it.
    app.update(&mut cx, |app, cx| app.toggle_play(&voice("7"), cx));
    assert!(!playing() && audio.status().is_some());

    let other = ConversationId("!b:example.org".into());
    app.update(&mut cx, |app, cx| app.open_conversation(other, cx));
    cx.run_until_parked();
    assert!(bar(&cx));
    app.update(&mut cx, |app, cx| app.stop_audio(cx));
    assert!(audio.status().is_none() && !bar(&cx));
}

#[gpui::test]
fn failed_download_preserves_existing_file(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    let p = dir.path().join("photo.jpg");
    std::fs::write(&p, b"original").unwrap();
    app.update(&mut cx, |app, cx| app.save(&photo(), cx));
    cx.simulate_new_path_selection(|_| Some(p.clone()));
    cx.run_until_parked();
    let mut failed = false;
    while let Ok(cmd) = rx.try_recv() {
        if let BackendCommand::Media(MediaCommand::SaveMedia { path, .. }) = cmd {
            assert_eq!(path, p);
            failed = true;
            chat.update(&mut cx, |chat, cx| {
                chat.apply_test_event(
                    id.clone(),
                    BackendEvent::Media(MediaEvent::SaveFailed {
                        path,
                        error: "download failed".into(),
                    }),
                    cx,
                )
            });
        }
    }
    cx.run_until_parked();
    assert!(failed);
    assert_eq!(
        std::fs::read(&p).ok().as_deref(),
        Some(b"original".as_slice()),
        "original file should survive download failure"
    );
}

#[gpui::test]
fn changing_conversation_cancels_pending_file_picker(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    app.update(&mut cx, |app, cx| app.attach(cx));
    assert!(cx.did_prompt_for_paths());
    chat.update(&mut cx, |chat, cx| {
        chat.notification_opened(id, ConversationId("!b:example.org".into()), None, cx)
    });
    cx.run_until_parked();
    cx.simulate_path_prompt_response(|_| Some(vec![dir.path().join("photo.jpg")]));
    cx.run_until_parked();
    assert!(
        !std::iter::from_fn(|| rx.try_recv().ok()).any(|cmd| matches!(
            cmd,
            BackendCommand::Message(MessageCommand::SendFile { .. })
        ))
    );
}

#[gpui::test]
fn changing_threads_cancels_pending_save_as(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, dir, _id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_thread("$one".into(), window, cx);
        app.save(&photo(), cx);
    });
    app.update_in(&mut cx, |app, window, cx| {
        app.open_thread("$two".into(), window, cx);
    });
    cx.simulate_new_path_selection(|_| Some(dir.path().join("photo.jpg")));
    cx.run_until_parked();
    assert!(
        !std::iter::from_fn(|| rx.try_recv().ok())
            .any(|cmd| matches!(cmd, BackendCommand::Media(MediaCommand::SaveMedia { .. })))
    );
}

#[gpui::test]
fn leaving_thread_cancels_recording(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_thread("$one".into(), window, cx)
    });
    app.update(&mut cx, |app, cx| app.start_recording(cx));
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(2));
    assert!(app.read_with(&cx, |app, _| app.media.recording()));
    app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
    cx.executor().advance_clock(Duration::from_secs(1));
    assert!(!app.read_with(&cx, |app, _| app.media.recording()));
    assert!(
        !std::iter::from_fn(|| rx.try_recv().ok()).any(|cmd| matches!(
            cmd,
            BackendCommand::Message(MessageCommand::SendVoice { .. })
        ))
    );
}

#[gpui::test]
fn a_recording_goes_where_it_was_made(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    let room = app.read_with(&cx, |app, cx| {
        app.chat.read(cx).active_conversation.clone().unwrap()
    });
    app.update(&mut cx, |app, cx| {
        app.start_recording(cx);
        // The microphone is not open yet.
        app.send_recording(cx);
        assert!(app.media.recording());
    });
    cx.run_until_parked();
    app.update(&mut cx, |app, cx| {
        app.send_recording(cx);
        // Its file may take until after the user went elsewhere.
        app.open_conversation(ConversationId("!b:example.org".into()), cx);
    });
    cx.run_until_parked();
    let sent = std::iter::from_fn(|| rx.try_recv().ok()).find_map(|cmd| match cmd {
        BackendCommand::Message(MessageCommand::SendVoice {
            conversation,
            duration_ms,
            ..
        }) => Some((conversation, duration_ms)),
        _ => None,
    });
    assert_eq!(sent, Some((room, 2400)));
}

#[gpui::test]
fn reopening_room_restarts_history_pagination(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    let page = |start| {
        BackendEvent::Timeline(TimelineEvent::TimelineReset {
            conversation: room.clone(),
            messages: (start..60)
                .map(|n| Message::text(n.to_string(), "@bo:example.org", "text", n))
                .collect(),
        })
    };
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id.clone(), page(0), cx);
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::HistoryExhausted(room.clone())),
            cx,
        );
    });
    app.update(&mut cx, |app, cx| {
        app.open_conversation(ConversationId("!b:example.org".into()), cx)
    });
    while rx.try_recv().is_ok() {}
    app.update(&mut cx, |app, cx| app.open_conversation(room.clone(), cx));
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id, page(40), cx);
        chat.load_older(cx);
        assert_eq!(chat.active_timeline().unwrap().len(), 20);
    });
    let mut loaded = false;
    while let Ok(cmd) = rx.try_recv() {
        if matches!(cmd, BackendCommand::Conversation(ConversationCommand::LoadOlder(ref r)) if r == &room)
        {
            loaded = true
        }
    }
    assert!(
        loaded,
        "reopening room with shorter timeline prevented automatic and manual pagination"
    );
}

#[gpui::test]
fn reselecting_room_preserves_edit(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    let mut m = Message::text("m1", "@me:example.org", "sent earlier", 1);
    m.own = true;
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("saved draft".into(), window, cx);
        app.start_editing(&m, window, cx);
        app.set_composer("edited".into(), window, cx);
    });
    app.update(&mut cx, |app, cx| {
        app.open_conversation(ConversationId("!a:example.org".into()), cx)
    });
    cx.run_until_parked();
    app.update_in(&mut cx, |app, window, cx| app.send(window, cx));
    assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|cmd| {
        matches!(cmd, BackendCommand::Message(MessageCommand::EditMessage { message_id, body, .. })
            if message_id == "m1" && body == "edited")
    }));
}

#[gpui::test]
fn logging_out_discards_unsaved_draft(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, dir, id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("unsubmitted".into(), window, cx)
    });
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id.clone(), BackendEvent::LoggedOut, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let reloaded = crate::drafts::Drafts::load(dir.path().join("drafts.json"));
    assert_eq!(
        reloaded.get(&(id, ConversationId("!a:example.org".into()), None)),
        None
    );
}

#[gpui::test]
fn thread_media_cache_distinguishes_events(cx: &mut TestAppContext) {
    use std::sync::{Arc, Mutex};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let opened = Arc::new(Mutex::new(Vec::new()));
    app.update(&mut cx, |app, _| {
        let record = opened.clone();
        app.hooks.open_file = Some(Arc::new(move |p, _| {
            record.lock().unwrap().push(std::fs::read(p).unwrap());
            Ok(())
        }));
    });
    for (root, event, bytes) in [("$one", "$photo1", "first"), ("$two", "$photo2", "second")] {
        let mut m = photo();
        m.id = "thread-1".into();
        m.event_id = Some(event.into());
        app.update_in(&mut cx, |app, window, cx| {
            app.open_thread(root.into(), window, cx)
        });
        chat.update(&mut cx, |chat, cx| {
            chat.apply_test_event(
                id.clone(),
                BackendEvent::Timeline(TimelineEvent::ThreadReset {
                    conversation: ConversationId("!a:example.org".into()),
                    root: root.into(),
                    messages: vec![m.clone()],
                }),
                cx,
            )
        });
        app.update(&mut cx, |app, cx| app.open_media(&m, cx));
        while let Ok(cmd) = rx.try_recv() {
            if let BackendCommand::Media(MediaCommand::SaveMedia { path, .. }) = cmd {
                std::fs::write(&path, bytes).unwrap();
                chat.update(&mut cx, |chat, cx| {
                    chat.apply_test_event(
                        id.clone(),
                        BackendEvent::Media(MediaEvent::Saved(path)),
                        cx,
                    )
                });
            }
        }
        cx.run_until_parked();
        app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
    }
    let seen = opened
        .lock()
        .unwrap()
        .iter()
        .map(|s| String::from_utf8_lossy(s).to_string())
        .collect::<Vec<_>>();
    assert_eq!(seen, vec!["first", "second"]);
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(width, height, image::Rgba([40, 120, 200, 255]))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

fn saves(rx: &async_channel::Receiver<BackendCommand>) -> Vec<std::path::PathBuf> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|cmd| match cmd {
            BackendCommand::Media(MediaCommand::SaveMedia { path, .. }) => Some(path),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn a_download_that_outlives_its_message_leaves_no_file(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let mut m = photo();
    let show = |cx: &mut VisualTestContext, m: &Message| {
        let messages = vec![m.clone()];
        chat.update(cx, |chat, cx| {
            let reset = TimelineEvent::TimelineReset {
                conversation: ConversationId("!a:example.org".into()),
                messages,
            };
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(reset), cx)
        });
        cx.run_until_parked();
    };
    show(&mut cx, &m);
    while rx.try_recv().is_ok() {}
    app.update(&mut cx, |app, cx| app.open_media(&m, cx));
    let saved = saves(&rx).swap_remove(0);
    std::fs::write(&saved, png(6, 4)).unwrap();
    // It disappears before the download ends.
    m.kind = MessageKind::Redacted;
    m.attachment = None;
    show(&mut cx, &m);
    chat.update(&mut cx, |chat, cx| {
        let event = BackendEvent::Media(MediaEvent::Saved(saved.clone()));
        chat.apply_test_event(id.clone(), event, cx)
    });
    cx.run_until_parked();
    let left = std::fs::read_dir(saved.parent().unwrap()).unwrap();
    assert_eq!(left.count(), 0);
}

#[gpui::test]
fn a_viewed_picture_downloads_once_and_back_closes_it(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let m = photo();
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::TimelineReset {
                conversation: ConversationId("!a:example.org".into()),
                messages: vec![m.clone()],
            }),
            cx,
        )
    });
    cx.run_until_parked();
    while rx.try_recv().is_ok() {}
    // Two quick taps share one download.
    app.update_in(&mut cx, |app, window, cx| {
        app.view_media(&m, window, cx);
        app.view_media(&m, window, cx);
    });
    let saved = saves(&rx);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert!(app.read_with(&cx, |app, _| app.viewing()));
    assert_eq!(app.read_with(&cx, |app, _| app.viewed_pixels()), None);
    std::fs::write(&saved[0], png(6, 4)).unwrap();
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Media(MediaEvent::Saved(saved[0].clone())),
            cx,
        )
    });
    cx.run_until_parked();
    assert_eq!(
        app.read_with(&cx, |app, _| app.viewed_pixels()),
        Some((6, 4))
    );
    // Viewed again, it comes from the cache.
    app.update_in(&mut cx, |app, window, cx| app.view_media(&m, window, cx));
    cx.run_until_parked();
    assert_eq!(saves(&rx), Vec::<std::path::PathBuf>::new());
    assert_eq!(
        app.read_with(&cx, |app, _| app.viewed_pixels()),
        Some((6, 4))
    );
    app.update_in(&mut cx, |app, window, cx| app.system_back(window, cx));
    assert!(!app.read_with(&cx, |app, _| app.viewing()));
}

#[gpui::test]
fn a_whole_preview_is_viewed_without_downloading(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let m = photo();
    let conversation = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::TimelineReset {
                conversation: conversation.clone(),
                messages: vec![m.clone()],
            }),
            cx,
        );
        chat.load_media(m.id.clone());
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Media(MediaEvent::Media {
                conversation,
                message_id: m.id.clone(),
                thumbnail: true,
                whole: true,
                result: Ok(std::sync::Arc::new(png(5, 3))),
            }),
            cx,
        );
    });
    cx.run_until_parked();
    while rx.try_recv().is_ok() {}
    app.update_in(&mut cx, |app, window, cx| app.view_media(&m, window, cx));
    cx.run_until_parked();
    assert_eq!(saves(&rx), Vec::<std::path::PathBuf>::new());
    assert_eq!(
        app.read_with(&cx, |app, _| app.viewed_pixels()),
        Some((5, 3))
    );
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
}

/// The picture in a conversation's details opens large, from its own file.
#[gpui::test]
fn a_profile_picture_shows_large(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let mut room = Conversation::new("!a:example.org", "Garden", ConversationKind::Group);
    let key = "mxc://example.org/garden";
    room.avatar = Some(key.into());
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    apply(
        BackendEvent::Room(RoomEvent::ConversationUpserted(room)),
        &mut cx,
    );
    app.update_in(&mut cx, |app, window, cx| {
        app.open_conversation(ConversationId("!a:example.org".into()), cx);
        app.open_side(SideTab::Info, window, cx);
    });
    draw(&mut cx);
    assert!(shown(&mut cx, "info-picture").is_none(), "nothing to show");
    apply(
        BackendEvent::Media(MediaEvent::Avatar {
            key: key.into(),
            result: Ok(std::sync::Arc::new(png(96, 96))),
        }),
        &mut cx,
    );
    while rx.try_recv().is_ok() {}
    press(&mut cx, "info-picture");
    draw(&mut cx);
    let asked = std::iter::from_fn(|| rx.try_recv().ok()).find_map(|command| match command {
        BackendCommand::Media(MediaCommand::SaveAvatar { key, path }) => Some((key, path)),
        _ => None,
    });
    let (asked, path) = asked.expect("the whole picture is asked for");
    assert_eq!(asked, key);
    for button in [
        "viewer-save",
        "viewer-open",
        "viewer-forward",
        "viewer-next",
    ] {
        assert!(shown(&mut cx, button).is_none(), "{button}");
    }
    std::fs::write(&path, png(640, 480)).unwrap();
    apply(BackendEvent::Media(MediaEvent::Saved(path)), &mut cx);
    cx.run_until_parked();
    app.read_with(&cx, |app, _| {
        assert_eq!(app.viewed_pixels(), Some((640, 480)));
    });
    press(&mut cx, "viewer-close");
    assert!(app.read_with(&cx, |app, _| app.viewer_state().is_none()));
}

/// The viewer open on the first of two pictures, 1200 × 900, whose
/// previews are whole.
fn viewing_two_pictures(
    cx: &mut TestAppContext,
) -> (
    VisualTestContext,
    Entity<CaelumApp>,
    Vec<Message>,
    tempfile::TempDir,
) {
    cx.update(bind_keys);
    let (mut cx, app, chat, _rx, dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let pictures: Vec<Message> = ["p1", "p2"]
        .into_iter()
        .map(|name| {
            let mut m = photo();
            m.id = name.into();
            m
        })
        .collect();
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::TimelineReset {
                conversation: conversation.clone(),
                messages: pictures.clone(),
            }),
            cx,
        );
        for m in &pictures {
            chat.load_media(m.id.clone());
            chat.apply_test_event(
                id.clone(),
                BackendEvent::Media(MediaEvent::Media {
                    conversation: conversation.clone(),
                    message_id: m.id.clone(),
                    thumbnail: true,
                    whole: true,
                    result: Ok(std::sync::Arc::new(png(1200, 900))),
                }),
                cx,
            );
        }
    });
    draw(&mut cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.view_media(&pictures[0], window, cx)
    });
    draw(&mut cx);
    (cx, app, pictures, dir)
}

#[gpui::test]
fn a_large_picture_shows_all_its_detail_zoomed_in(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let m = photo();
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::TimelineReset {
            conversation: conversation.clone(),
            messages: vec![m.clone()],
        };
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
        chat.load_media(m.id.clone());
        let event = MediaEvent::Media {
            conversation,
            message_id: m.id.clone(),
            thumbnail: true,
            whole: true,
            result: Ok(std::sync::Arc::new(png(5000, 1500))),
        };
        chat.apply_test_event(id, BackendEvent::Media(event), cx);
    });
    draw(&mut cx);
    app.update_in(&mut cx, |app, window, cx| app.view_media(&m, window, cx));
    draw(&mut cx);
    let shown = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| (app.viewed_pixels(), app.viewed_tiles()))
    };
    assert_eq!(shown(&cx), (Some((5000, 1500)), 0));
    app.update_in(&mut cx, |app, window, cx| app.zoom_viewed(100., window, cx));
    draw(&mut cx);
    assert_eq!(shown(&cx), (Some((5000, 1500)), 10));
    app.update_in(&mut cx, |app, window, cx| app.zoom_viewed(0., window, cx));
    draw(&mut cx);
    assert_eq!(shown(&cx), (Some((5000, 1500)), 0));
}

#[gpui::test]
fn the_files_of_one_message_show_and_step_as_pictures(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let mut message = photo();
    message.more_files = vec![message.attachment.clone().unwrap(); 2];
    while rx.try_recv().is_ok() {}
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::TimelineReset {
            conversation: conversation.clone(),
            messages: vec![message.clone()],
        };
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
    });
    let mut asked = Vec::new();
    while let Ok(command) = rx.try_recv() {
        if let BackendCommand::Media(MediaCommand::FetchMedia { message_id, .. }) = command {
            asked.push(message_id);
        }
    }
    let files: Vec<Message> = message.further_files().collect();
    assert_eq!(asked, ["42", &files[0].id, &files[1].id]);
    chat.update(&mut cx, |chat, cx| {
        for message_id in asked {
            let event = MediaEvent::Media {
                conversation: conversation.clone(),
                message_id,
                thumbnail: true,
                whole: true,
                result: Ok(std::sync::Arc::new(png(300, 200))),
            };
            chat.apply_test_event(id.clone(), BackendEvent::Media(event), cx);
        }
    });
    draw(&mut cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.view_media(&message, window, cx);
        for expected in [&files[0].id, &files[1].id, &files[1].id] {
            app.show_neighbor(1, window, cx);
            assert_eq!(&app.viewer.as_ref().unwrap().key.message_id, expected);
        }
        app.show_neighbor(-1, window, cx);
        app.show_neighbor(-1, window, cx);
        assert_eq!(app.viewer.as_ref().unwrap().key.message_id, "42");
    });
    draw(&mut cx);
}

/// A file with a text of its own shows that: over a picture next to others,
/// or below. What it hides stays hidden.
#[gpui::test]
fn the_files_of_one_message_have_captions(cx: &mut TestAppContext) {
    use caelum_core::markup::{Rich, Span, Style};
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let mut message = photo();
    let mut picture = message.attachment.clone().unwrap();
    picture.caption = Some(Rich::plain("a red one"));
    let mut hides = Rich::plain("she does");
    hides.blocks[0].spans.push(Span {
        range: 0..8,
        style: Style::Spoiler,
    });
    let notes = Attachment {
        name: "notes.txt".into(),
        caption: Some(hides),
        ..Default::default()
    };
    message.more_files = vec![picture, notes];
    let show = |cx: &mut gpui::VisualTestContext, message: &Message| {
        chat.update(cx, |chat, cx| {
            let event = TimelineEvent::TimelineReset {
                conversation: ConversationId("!a:example.org".into()),
                messages: vec![message.clone()],
            };
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
        });
        draw(cx);
    };
    show(&mut cx, &message);
    assert!(cx.debug_bounds("tile-caption").is_some());
    let file = message.further_files().nth(1).unwrap();
    app.update(&mut cx, |app, cx| {
        assert!(app.open.revealed.is_empty());
        app.reveal(&file.id, cx);
    });
    draw(&mut cx);

    // One that is hidden says so in its place.
    message.more_files[0].spoiler = Some(String::new());
    show(&mut cx, &message);
    assert!(cx.debug_bounds("tile-caption").is_none());
}

#[gpui::test]
fn a_file_its_sender_hides_waits_to_be_asked_for(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let mut hidden = photo();
    hidden.id = "hidden".into();
    let file = hidden.attachment.as_mut().unwrap();
    file.dimensions = Some((300, 200));
    file.blurhash = Some("LEHV6nWB2yk8pyo0adR*.7kCMdnj".into());
    file.spoiler = Some("the end".into());
    let asked = || -> Vec<String> {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|command| match command {
                BackendCommand::Media(MediaCommand::FetchMedia { message_id, .. }) => {
                    Some(message_id)
                }
                _ => None,
            })
            .collect()
    };
    let arrives = |message_id: &str, cx: &mut VisualTestContext| {
        let event = MediaEvent::Media {
            conversation: conversation.clone(),
            message_id: message_id.into(),
            thumbnail: true,
            whole: true,
            result: Ok(std::sync::Arc::new(png(300, 200))),
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Media(event), cx);
        });
        draw(cx);
    };
    let shown = photo();
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::TimelineReset {
            conversation: conversation.clone(),
            messages: vec![shown.clone(), hidden.clone()],
        };
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
    });
    draw(&mut cx);
    assert_eq!(asked(), ["42"]);
    arrives("42", &mut cx);
    // The viewer does not come across it either.
    let next = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            app.view_media(&shown, window, cx);
            app.show_neighbor(1, window, cx);
            let at = app.viewer.as_ref().unwrap().key.message_id.clone();
            app.close_viewer(cx);
            at
        })
    };
    assert_eq!(next(&mut cx), "42");
    draw(&mut cx);

    let button = cx.debug_bounds("uncover").expect("a button that shows it");
    cx.simulate_click(button.center(), gpui::Modifiers::default());
    assert_eq!(asked(), ["hidden"]);
    arrives("hidden", &mut cx);
    assert!(cx.debug_bounds("uncover").is_none());
    assert_eq!(next(&mut cx), "hidden");
}

fn clip(id: &str) -> Message {
    let mut m = Message::text(id, "@bo:example.org", "", 100);
    m.attachment = Some(Attachment {
        kind: AttachmentKind::Video,
        name: "clip.mp4".into(),
        mime: Some("video/mp4".into()),
        ..Default::default()
    });
    m
}

#[gpui::test]
fn a_video_shows_its_colours_until_its_picture_is_there(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let mut film = clip("v1");
    let file = film.attachment.as_mut().unwrap();
    file.dimensions = Some((240, 160));
    let shows = |film: &Message, cx: &mut VisualTestContext| {
        let event = TimelineEvent::TimelineReset {
            conversation: conversation.clone(),
            messages: vec![film.clone()],
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
        });
        draw(cx);
        cx.debug_bounds("blurred-video")
    };
    let arrives = |result, cx: &mut VisualTestContext| {
        let event = MediaEvent::Media {
            conversation: conversation.clone(),
            message_id: "v1".into(),
            thumbnail: true,
            whole: false,
            result,
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Media(event), cx);
        });
        draw(cx);
        cx.debug_bounds("blurred-video")
    };
    // One without them, or with none that can be read, is a file.
    assert!(shows(&film, &mut cx).is_none());
    film.attachment.as_mut().unwrap().blurhash = Some("no hash".into());
    assert!(shows(&film, &mut cx).is_none());

    film.attachment.as_mut().unwrap().blurhash = Some("LEHV6nWB2yk8pyo0adR*.7kCMdnj".into());
    let video = Rc::new(DummyVideo::default());
    let device = Rc::new(DummyDevice { video, early: true });
    app.update(&mut cx, |app, _| app.hooks.video = Some(device));
    // It has its shape at once, and stays that way without a picture.
    let at = shows(&film, &mut cx).expect("the colours of the video");
    assert_eq!(at.size, gpui::size(gpui::px(240.), gpui::px(160.)));
    assert!(arrives(Err("no thumbnail".into()), &mut cx).is_some());
    cx.simulate_click(at.center(), gpui::Modifiers::default());
    draw(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.viewing()));
    app.update(&mut cx, |app, cx| app.close_viewer(cx));
    // Its picture takes their place.
    assert!(arrives(Ok(std::sync::Arc::new(png(240, 160))), &mut cx).is_none());

    // One on its way does not play.
    film.id = "v2".into();
    film.state = MessageState::Sending;
    let at = shows(&film, &mut cx).expect("the colours of the video");
    cx.simulate_click(at.center(), gpui::Modifiers::default());
    draw(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.viewing()));
}

#[gpui::test]
fn a_video_plays_while_it_downloads(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let video = Rc::new(DummyVideo::default());
    let device = Rc::new(DummyDevice {
        video: video.clone(),
        early: true,
    });
    app.update(&mut cx, |app, _| app.hooks.video = Some(device));
    let clip = clip("v1");
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let reset = TimelineEvent::TimelineReset {
        conversation: ConversationId("!a:example.org".into()),
        messages: vec![clip.clone()],
    };
    apply(BackendEvent::Timeline(reset), &mut cx);
    while rx.try_recv().is_ok() {}
    app.update_in(&mut cx, |app, window, cx| {
        app.open_attachment(&clip, window, cx)
    });
    draw(&mut cx);
    let asked = std::iter::from_fn(|| rx.try_recv().ok()).find_map(|command| match command {
        BackendCommand::Media(MediaCommand::SaveMedia { path, early, .. }) => Some((path, early)),
        _ => None,
    });
    let (path, true) = asked.unwrap() else {
        panic!("not asked for early");
    };
    let (file, sender) = caelum_core::Arriving::new(None);
    let arriving = MediaEvent::Arriving {
        path: path.clone(),
        file,
    };
    apply(BackendEvent::Media(arriving), &mut cx);
    assert_eq!(video.asked(), ["open early video/mp4"]);
    // Once it is all here, it just goes on.
    std::fs::write(&path, &*sender.finish()).unwrap();
    apply(BackendEvent::Media(MediaEvent::Saved(path)), &mut cx);
    assert_eq!(video.asked(), Vec::<String>::new());
    assert!(app.read_with(&cx, |app, _| app.film_status()).is_some());
}

#[gpui::test]
fn a_video_plays_in_the_viewer(cx: &mut TestAppContext) {
    cx.update(bind_keys);
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let video = Rc::new(DummyVideo::default());
    let device = Rc::new(DummyDevice {
        video: video.clone(),
        early: false,
    });
    app.update(&mut cx, |app, _| app.hooks.video = Some(device));
    let conversation = ConversationId("!a:example.org".into());
    let clips = [clip("v1"), clip("v2")];
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::TimelineReset {
                conversation: conversation.clone(),
                messages: clips.to_vec(),
            }),
            cx,
        );
    });
    draw(&mut cx);
    while rx.try_recv().is_ok() {}

    app.update_in(&mut cx, |app, window, cx| {
        app.open_attachment(&clips[0], window, cx)
    });
    draw(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.viewing()));
    assert_eq!(app.read_with(&cx, |app, _| app.film_status()), None);
    let saved = saves(&rx);
    assert_eq!(saved.len(), 1, "{saved:?}");
    std::fs::write(&saved[0], b"a video").unwrap();
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Media(MediaEvent::Saved(saved[0].clone())),
            cx,
        )
    });
    draw(&mut cx);
    assert_eq!(video.asked(), ["open video/mp4"]);

    // The space bar and a click on the picture pause it and go on.
    cx.simulate_keystrokes("space");
    draw(&mut cx);
    let middle = app.update_in(&mut cx, |app, window, cx| app.viewer_middle(window, cx));
    cx.simulate_click(middle, gpui::Modifiers::default());
    draw(&mut cx);
    cx.simulate_keystrokes("m");
    assert_eq!(video.asked(), ["pause", "play", "mute true"]);

    // What the player says shows a tick later.
    video
        .state
        .borrow_mut()
        .as_mut()
        .unwrap()
        .playback
        .position_ms = 2500;
    cx.executor().advance_clock(Duration::from_millis(20));
    draw(&mut cx);
    let status = app.read_with(&cx, |app, _| app.film_status()).unwrap();
    assert_eq!(status.playback.position_ms, 2500);

    // Dragging the slider pauses, and lets it play on after.
    app.update(&mut cx, |app, cx| {
        app.drag_film(1., cx);
        app.drag_film(2., cx);
        app.drop_film(3., cx);
    });
    assert_eq!(
        video.asked(),
        ["pause", "seek 1000", "seek 2000", "seek 3000", "play"]
    );

    // One that turns out not to be playable stops, and stays so: its
    // sound would play alone.
    video.state.borrow_mut().as_mut().unwrap().error = Some("no decoder".into());
    cx.executor().advance_clock(Duration::from_millis(20));
    draw(&mut cx);
    cx.simulate_keystrokes("space");
    assert_eq!(video.asked(), ["pause"]);

    // The next one stops this one, and closing the viewer both.
    cx.simulate_keystrokes("right");
    draw(&mut cx);
    assert_eq!(Rc::strong_count(&video), 2, "the test's and the device's");
    assert_eq!(saves(&rx).len(), 1);
    cx.simulate_keystrokes("escape");
    draw(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.viewing()));
}

#[gpui::test]
fn a_video_opens_in_another_app_without_a_player(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_attachment(&clip("v1"), window, cx)
    });
    assert!(!app.read_with(&cx, |app, _| app.viewing()));
    assert_eq!(saves(&rx).len(), 1);
}

#[gpui::test]
fn the_viewer_answers_keys_the_wheel_pinches_drags_and_clicks(cx: &mut TestAppContext) {
    use gpui::{
        Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PinchEvent, ScrollDelta, ScrollEvent,
        TouchPhase, point, px,
    };
    let (mut cx, app, pictures, _dir) = viewing_two_pictures(cx);
    let state = |cx: &mut VisualTestContext| {
        app.read_with(cx, |app, _| app.viewer_state())
            .expect("viewing")
    };
    let zoom = |cx: &mut VisualTestContext| state(cx).1;
    let middle = app.update_in(&mut cx, |app, window, cx| app.viewer_middle(window, cx));

    cx.simulate_keystrokes("=");
    draw(&mut cx);
    assert!((zoom(&mut cx) - 1.5).abs() < 1e-4, "{:?}", state(&mut cx));
    cx.simulate_keystrokes("0");
    draw(&mut cx);
    assert_eq!(zoom(&mut cx), 1.);

    cx.simulate_event(ScrollEvent {
        position: middle,
        delta: ScrollDelta::Lines(point(0., 1.)),
        ..Default::default()
    });
    draw(&mut cx);
    assert_ne!(zoom(&mut cx), 1., "the wheel zooms");
    cx.simulate_keystrokes("0");
    draw(&mut cx);

    for (delta, phase) in [
        (0., TouchPhase::Started),
        (0.5, TouchPhase::Moved),
        (0., TouchPhase::Ended),
    ] {
        cx.simulate_event(PinchEvent {
            position: middle,
            delta,
            modifiers: Modifiers::default(),
            phase,
        });
    }
    draw(&mut cx);
    assert!((zoom(&mut cx) - 1.5).abs() < 1e-4, "{:?}", state(&mut cx));

    // The test window is 1920 wide at scale 2: zoomed in all the way,
    // two of its pixels to one of the picture's, it is 2400 wide.
    cx.simulate_keystrokes("0 = =");
    draw(&mut cx);
    assert_eq!(state(&mut cx).2, (0., 0.));
    let to = middle + point(px(-100.), px(-50.));
    cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    draw(&mut cx);
    assert_eq!(state(&mut cx).2, (-100., -50.));

    // A double click shows the whole picture again.
    for click_count in [1, 2] {
        cx.simulate_event(MouseDownEvent {
            position: middle,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            position: middle,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count,
        });
    }
    draw(&mut cx);
    assert_eq!((zoom(&mut cx), state(&mut cx).2), (1., (0., 0.)));

    cx.simulate_keystrokes("right");
    draw(&mut cx);
    assert_eq!(state(&mut cx).0, "p2");
    cx.simulate_keystrokes("right");
    draw(&mut cx);
    assert_eq!(state(&mut cx).0, "p2", "nothing after the last");
    cx.simulate_keystrokes("left");
    draw(&mut cx);
    assert_eq!(state(&mut cx).0, "p1");

    // A click on the picture leaves it; one beside it closes.
    cx.simulate_click(middle, Modifiers::default());
    draw(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.viewing()));
    cx.simulate_click(middle - point(px(700.), px(0.)), Modifiers::default());
    draw(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.viewing()));

    app.update_in(&mut cx, |app, window, cx| {
        app.view_media(&pictures[1], window, cx)
    });
    draw(&mut cx);
    cx.simulate_keystrokes("escape");
    draw(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.viewing()));
}

#[gpui::test]
fn the_viewer_follows_a_finger(cx: &mut TestAppContext) {
    use gpui::{Pixels, Point, TouchDragEvent, TouchPhase, point, px};
    let (mut cx, app, _pictures, _dir) = viewing_two_pictures(cx);
    let state = |cx: &mut VisualTestContext| app.read_with(cx, |app, _| app.viewer_state());
    let middle = app.update_in(&mut cx, |app, window, cx| app.viewer_middle(window, cx));
    // A finger from `from` moved by `by`, in four steps, then lifted.
    let slide = |cx: &mut VisualTestContext, from: Point<Pixels>, by: Point<Pixels>| {
        let event = |phase, position| TouchDragEvent {
            phase,
            start_position: from,
            position,
        };
        cx.simulate_event(event(TouchPhase::Started, from));
        for step in 1..=4 {
            cx.simulate_event(event(TouchPhase::Moved, from + by * (step as f32 / 4.)));
        }
        cx.simulate_event(event(TouchPhase::Ended, from + by));
        draw(cx);
    };

    // Past a fifth of the width, a swipe steps; at the end, nothing.
    slide(&mut cx, middle, point(px(-600.), px(0.)));
    assert_eq!(state(&mut cx).unwrap().0, "p2");
    slide(&mut cx, middle, point(px(-600.), px(0.)));
    assert_eq!(state(&mut cx).unwrap().0, "p2");
    slide(&mut cx, middle, point(px(200.), px(0.)));
    assert_eq!(state(&mut cx).unwrap().0, "p2", "too short to step");
    slide(&mut cx, middle, point(px(600.), px(0.)));
    assert_eq!(state(&mut cx).unwrap(), ("p1".into(), 1., (0., 0.)));

    // A double tap zooms in; then the finger moves the picture.
    slide(&mut cx, middle, Point::default());
    slide(&mut cx, middle, Point::default());
    assert_eq!(state(&mut cx).unwrap().1, 2.);
    slide(&mut cx, middle, point(px(-100.), px(-50.)));
    assert_eq!(state(&mut cx).unwrap().2, (-100., -50.));
    slide(&mut cx, middle, Point::default());
    slide(&mut cx, middle, Point::default());
    assert_eq!(state(&mut cx).unwrap().1, 1.);

    // Pulled a little, it stays; pulled further, it goes.
    slide(&mut cx, middle, point(px(0.), px(60.)));
    assert!(state(&mut cx).is_some());
    slide(&mut cx, middle, point(px(0.), px(200.)));
    assert_eq!(state(&mut cx), None);
}

#[gpui::test]
fn failed_history_request_can_be_retried(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::TimelineReset {
                conversation: room.clone(),
                messages: vec![Message::text("42", "@someone:example.org", "Hi", 42)],
            }),
            cx,
        );
        chat.load_older(cx);
        assert!(chat.active_timeline().unwrap().loading_older);
        while rx.try_recv().is_ok() {}
        chat.apply_test_event(
            id,
            BackendEvent::Timeline(TimelineEvent::HistoryPageFinished {
                conversation: room.clone(),
                thread: None,
                error: Some("Loading history failed: timeout".to_string()),
            }),
            cx,
        );
        chat.load_older(cx);
    });
    assert!(
        matches!(
            rx.try_recv(),
            Ok(BackendCommand::Conversation(
                ConversationCommand::LoadOlder(_)
            ))
        ),
        "cannot retry loading history after error"
    );
}

#[gpui::test]
fn history_completion_only_releases_its_own_timeline(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| {
        chat.open_thread("$current".into(), cx);
        while rx.try_recv().is_ok() {}
        for thread in [
            None,
            Some("$previous".to_string()),
            Some("$current".to_string()),
        ] {
            let current = thread.as_deref() == Some("$current");
            chat.apply_test_event(
                id.clone(),
                BackendEvent::Timeline(TimelineEvent::HistoryPageFinished {
                    conversation: room.clone(),
                    thread,
                    error: Some("timeout".into()),
                }),
                cx,
            );
            assert_eq!(chat.active_timeline().unwrap().loading_older, !current);
            chat.load_older(cx);
            if !current {
                assert!(rx.is_empty());
            }
        }
    });
    assert!(
        matches!(rx.try_recv(), Ok(BackendCommand::Thread(ThreadCommand::LoadOlderInThread(c))) if c == room)
    );
}

#[gpui::test]
fn reselecting_active_account_preserves_conversation(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(
            id.clone(),
            BackendEvent::Timeline(TimelineEvent::TimelineReset {
                conversation: room.clone(),
                messages: vec![Message::text("42", "@someone:example.org", "Hi", 42)],
            }),
            cx,
        );
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert!(window.viewport_size().width >= px(WIDE_LAYOUT));
        let _ = window.draw(cx);
    });
    assert_eq!(app.read_with(&cx, |app, _| app.messages.shown.len()), 1);
    cx.simulate_click(gpui::point(px(32.), px(36.)), gpui::Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    assert_eq!(
        chat.read_with(&cx, |chat, _| chat.active_timeline().map(|t| t.len())),
        Some(1)
    );
    assert_eq!(
        app.read_with(&cx, |app, _| app.messages.shown.len()),
        1,
        "reselecting active account hides the timeline"
    );
}

/// The messages the app asked to send, in order.
fn sent(rx: &async_channel::Receiver<BackendCommand>) -> Vec<MessageCommand> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|command| match command {
            BackendCommand::Message(command) => Some(command),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn an_attached_file_goes_with_the_text_as_its_caption(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, dir, _id) = chat_fixture(cx);
    let paths = ["one.txt", "two.txt"].map(|name| dir.path().join(name));
    for path in &paths {
        std::fs::write(path, "x").unwrap();
    }
    app.update_in(&mut cx, |app, window, cx| {
        app.attach_paths(&paths, cx);
        app.set_composer("both".into(), window, cx);
    });
    assert!(sent(&rx).is_empty(), "nothing goes before it is sent");
    app.update_in(&mut cx, |app, window, cx| app.send(window, cx));
    let captions: Vec<(PathBuf, String)> = sent(&rx)
        .into_iter()
        .map(|command| match command {
            MessageCommand::SendFile { path, caption, .. } => (path, caption),
            other => panic!("{other:?}"),
        })
        .collect();
    let [one, two] = paths;
    assert_eq!(captions, [(one, String::new()), (two, "both".into())]);
    app.read_with(&cx, |app, cx| {
        assert!(app.writing.along.attached.is_empty() && app.written(cx).is_empty());
    });
}

#[gpui::test]
fn an_encrypted_message_can_bring_a_link_preview(cx: &mut TestAppContext) {
    use caelum_core::{LinkPreview, LinkPreviewResult, MediaCommand, PreviewSource};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let url = "https://example.org/page";
    let room = ConversationId("!a:example.org".into());
    let commands = || std::iter::from_fn(|| rx.try_recv().ok());
    let write = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            app.set_composer(format!("see {url}."), window, cx)
        });
        draw(cx);
    };
    let send = |cx: &mut VisualTestContext| -> Option<String> {
        app.update_in(cx, |app, window, cx| app.send(window, cx));
        match &sent(&rx)[..] {
            [MessageCommand::SendText { preview, .. }] => preview.clone(),
            other => panic!("{other:?}"),
        }
    };
    write(&mut cx);
    let offer = cx.debug_bounds("preview-link");
    assert!(offer.is_none(), "everyone's server can read the link");
    chat.update(&mut cx, |chat, cx| {
        let mut conversation = Conversation::new(&room.0, "A", ConversationKind::Group);
        conversation.encrypted = true;
        let event = RoomEvent::ConversationUpserted(conversation);
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
    });
    // Nothing is loaded before the user asks.
    draw(&mut cx);
    assert!(commands().all(|c| !matches!(c, BackendCommand::Media(_))));
    assert_eq!(send(&mut cx), None);

    write(&mut cx);
    let offer = cx.debug_bounds("preview-link").expect("the offer");
    cx.simulate_click(offer.center(), gpui::Modifiers::default());
    let asked = commands().find_map(|command| match command {
        BackendCommand::Media(MediaCommand::FetchLinkPreview {
            url, source, asked, ..
        }) => Some((url, source, asked)),
        _ => None,
    });
    assert_eq!(asked, Some((url.to_owned(), PreviewSource::Draft, true)));
    chat.update(&mut cx, |chat, cx| {
        let event = BackendEvent::Media(MediaEvent::LinkPreview {
            conversation: room.clone(),
            url: url.into(),
            source: PreviewSource::Draft,
            result: LinkPreviewResult::Ready(LinkPreview {
                url: url.into(),
                title: Some("A page".into()),
                description: None,
                site: None,
                image: None,
            }),
        });
        chat.apply_test_event(id.clone(), event, cx);
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("preview-link").is_none());
    assert_eq!(send(&mut cx).as_deref(), Some(url));
    // The next one is on its own again, and so is one with another link.
    write(&mut cx);
    let offer = cx.debug_bounds("preview-link").expect("the offer");
    cx.simulate_click(offer.center(), gpui::Modifiers::default());
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("see https://example.org/other".into(), window, cx)
    });
    while rx.try_recv().is_ok() {}
    assert_eq!(send(&mut cx), None);
}

#[gpui::test]
fn attached_files_can_be_sent_hidden(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, dir, _id) = chat_fixture(cx);
    let paths = ["one.txt", "two.txt"].map(|name| dir.path().join(name));
    for path in &paths {
        std::fs::write(path, "x").unwrap();
    }
    let mut send = |reason: Option<&str>| -> Vec<Option<String>> {
        app.update(&mut cx, |app, cx| app.attach_paths(&paths, cx));
        draw(&mut cx);
        let button = cx.debug_bounds("hide-attached").expect("the choice");
        assert!(cx.debug_bounds("spoiler-reason").is_none());
        if let Some(reason) = reason {
            cx.simulate_click(button.center(), gpui::Modifiers::default());
            draw(&mut cx);
            let field = cx.debug_bounds("spoiler-reason").expect("the field");
            cx.simulate_click(field.center(), gpui::Modifiers::default());
            cx.simulate_input(reason);
            // Enter goes on to the text.
            cx.simulate_keystrokes("enter");
            assert!(sent(&rx).is_empty());
            app.update_in(&mut cx, |app, window, cx| {
                let composer = app.composer.read(cx).focus_handle(cx);
                assert!(composer.is_focused(window));
            });
        }
        app.update_in(&mut cx, |app, window, cx| app.send(window, cx));
        sent(&rx)
            .into_iter()
            .map(|command| match command {
                MessageCommand::SendFile { spoiler, .. } => spoiler,
                other => panic!("{other:?}"),
            })
            .collect()
    };
    let why = Some("the end".to_owned());
    assert_eq!(send(Some("the end ")), [why.clone(), why]);
    // The next ones are on their own again.
    assert_eq!(send(None), [None, None]);
    let no_reason = Some(String::new());
    assert_eq!(send(Some("")), [no_reason.clone(), no_reason]);
}

#[gpui::test]
fn several_files_are_picked_at_once_and_pictures_show(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, dir, _id) = chat_fixture(cx);
    let files = ["photo.bmp", "broken.png", "plan.pdf"].map(|name| dir.path().join(name));
    std::fs::write(&files[0], crate::demo::sample_image()).unwrap();
    std::fs::write(&files[1], "no picture").unwrap();
    std::fs::write(&files[2], "a plan").unwrap();
    let picked = files.to_vec();
    let pick: crate::FilePicker = std::sync::Arc::new(move |several| {
        assert!(several);
        let (tx, rx) = async_channel::bounded(1);
        let _ = tx.try_send(Ok(picked.clone()));
        rx
    });
    app.update(&mut cx, |app, cx| {
        app.hooks.pick_file = Some(pick);
        app.attach(cx);
    });
    cx.run_until_parked();
    app.read_with(&cx, |app, cx| {
        let shows = |file: &files::Attached| {
            let picture = file.picture.as_ref()?.read(cx).cover(files::TILE);
            Some(picture.is_some())
        };
        let shown: Vec<_> = app.writing.along.attached.iter().map(shows).collect();
        assert_eq!(shown, [Some(true), Some(false), None]);
        assert_eq!(app.writing.along.attached[2].size, Some(6));
    });
    press(&mut cx, "detach-1");
    app.update_in(&mut cx, |app, window, cx| app.send(window, cx));
    let sent: Vec<_> = sent(&rx)
        .into_iter()
        .map(|command| match command {
            MessageCommand::SendFile { path, .. } => path,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(sent, [files[0].clone(), files[2].clone()]);
}

#[gpui::test]
fn attached_files_can_go_as_one_message(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, dir, _id) = chat_fixture(cx);
    let files = ["one.txt", "two.txt"].map(|name| dir.path().join(name));
    for path in &files {
        std::fs::write(path, "x").unwrap();
    }
    app.update_in(&mut cx, |app, window, cx| {
        app.attach_paths(&files[..1], cx);
        app.set_composer("both".into(), window, cx);
    });
    draw(&mut cx);
    let choice = cx.debug_bounds("join-attached");
    assert!(choice.is_none(), "there is only one");
    app.update(&mut cx, |app, cx| app.attach_paths(&files[1..], cx));
    draw(&mut cx);
    let choice = cx.debug_bounds("join-attached").expect("the choice");
    cx.simulate_click(choice.center(), gpui::Modifiers::default());
    app.update_in(&mut cx, |app, window, cx| app.send(window, cx));
    let [MessageCommand::SendFiles { paths, caption, .. }] = &sent(&rx)[..] else {
        panic!("not one message");
    };
    assert_eq!((&paths[..], &caption[..]), (&files[..], "both"));
}

#[gpui::test]
fn the_send_button_leaves_the_composer_as_it_was(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    for typing in [true, false] {
        app.update_in(&mut cx, |app, window, cx| {
            app.set_composer("hello".into(), window, cx);
            if typing {
                app.composer.update(cx, |s, cx| s.focus(window, cx));
            } else {
                window.blur(cx);
            }
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        let button = cx.debug_bounds("send").expect("there is something to send");
        cx.simulate_click(button.center(), gpui::Modifiers::default());
        assert_eq!(sent(&rx).len(), 1);
        app.update_in(&mut cx, |app, window, cx| {
            let focus = app.composer.read(cx).focus_handle(cx);
            assert_eq!(focus.is_focused(window), typing);
        });
    }
}

#[gpui::test]
fn a_press_beside_the_composers_text_focuses_it(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.blur(cx);
        let _ = window.draw(cx);
    });
    // The row's padding, just above the buttons.
    let button = cx.debug_bounds("composer-emoji").unwrap();
    let beside = gpui::point(button.center().x, button.top() - gpui::px(2.));
    cx.simulate_click(beside, gpui::Modifiers::default());
    app.update_in(&mut cx, |app, window, cx| {
        assert!(app.composer.read(cx).focus_handle(cx).is_focused(window));
    });
}

#[gpui::test]
fn attached_files_stay_out_of_other_conversations(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, dir, id) = chat_fixture(cx);
    let path = dir.path().join("one.txt");
    std::fs::write(&path, "x").unwrap();
    cx.run_until_parked();
    app.update(&mut cx, |app, cx| app.attach_paths(&[path], cx));
    chat.update(&mut cx, |chat, cx| {
        chat.notification_opened(id, ConversationId("!b:example.org".into()), None, cx)
    });
    cx.run_until_parked();
    assert!(app.read_with(&cx, |app, _| app.writing.along.attached.is_empty()));
}

#[gpui::test]
fn a_conversation_asks_for_its_members_once_however_it_opens(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let asked = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|cmd| match cmd {
                BackendCommand::Room(RoomCommand::ListMembers(room)) => Some(room.0),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    chat.update(&mut cx, |chat, cx| {
        chat.notification_opened(id, ConversationId("!b:example.org".into()), None, cx)
    });
    cx.run_until_parked();
    assert_eq!(asked(), ["!b:example.org"]);
    app.update(&mut cx, |app, cx| {
        app.open_conversation(ConversationId("!a:example.org".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(asked(), ["!a:example.org"]);
}

#[gpui::test]
fn a_poll_starts_once_it_has_a_question_and_answers(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    let write = |cx: &mut VisualTestContext, field: usize, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let poll = app.open.poll.as_ref().unwrap();
            let field = match field {
                0 => poll.question.clone(),
                ix => poll.answers[ix - 1].clone(),
            };
            field.update(cx, |s, cx| s.set_value(text, window, cx));
        });
    };
    app.update_in(&mut cx, |app, window, cx| app.start_poll(window, cx));
    write(&mut cx, 0, "Lunch?");
    write(&mut cx, 1, "Soup");
    app.update(&mut cx, |app, cx| app.submit_poll(cx));
    assert!(sent(&rx).is_empty(), "one answer is not a choice");
    write(&mut cx, 2, "Rice");
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    app.update(&mut cx, |app, cx| app.submit_poll(cx));
    let sent = sent(&rx);
    let [MessageCommand::CreatePoll { poll, .. }] = &sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!(poll.answers, ["Soup", "Rice"]);
    assert!(poll.disclosed && poll.max_selections == 1);
    assert!(app.read_with(&cx, |app, _| app.open.poll.is_none()));
}

#[gpui::test]
fn a_poll_is_changed_from_what_it_was(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    let answer = |text: &str| caelum_core::PollAnswer {
        id: text.into(),
        text: text.into(),
        votes: 0,
        own: false,
    };
    let mut message = Message::text("m", "@me:example.org", "", 1);
    message.poll = Some(caelum_core::Poll {
        question: "Lunch?".into(),
        answers: ["Soup", "Rice", "Bread"].map(answer).to_vec(),
        max_selections: 2,
        disclosed: false,
        ended: false,
        voters: 0,
    });
    app.update_in(&mut cx, |app, window, cx| {
        app.change_poll(&message, window, cx);
        let question = app.open.poll.as_ref().unwrap().question.clone();
        question.update(cx, |s, cx| s.set_value("Dinner?", window, cx));
    });
    draw(&mut cx);
    app.update(&mut cx, |app, cx| app.submit_poll(cx));
    let sent = sent(&rx);
    let [
        MessageCommand::EditPoll {
            message_id, poll, ..
        },
    ] = &sent[..]
    else {
        panic!("{sent:?}");
    };
    assert_eq!(
        (message_id.as_str(), poll.question.as_str()),
        ("m", "Dinner?")
    );
    assert_eq!(poll.answers, ["Soup", "Rice", "Bread"]);
    assert!(!poll.disclosed && poll.max_selections == 2);
}

#[gpui::test]
fn a_place_is_shared_from_coordinates_or_the_device(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    app.update(&mut cx, |app, _| {
        app.hooks.locate = Some(std::sync::Arc::new(|| {
            let (sender, found) = async_channel::bounded(1);
            let here = Location::new(48.2, 16.37).map(|here| Location {
                accuracy: Some(12.),
                ..here
            });
            sender.try_send(Ok(here.unwrap())).unwrap();
            found
        }))
    });
    let write = |cx: &mut VisualTestContext, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let place = app.open.location.as_ref().unwrap().place.clone();
            place.update(cx, |s, cx| s.set_value(text, window, cx));
        });
    };
    app.update_in(&mut cx, |app, window, cx| app.start_location(window, cx));
    write(&mut cx, "Berlin");
    app.update(&mut cx, |app, cx| app.submit_location(cx));
    draw(&mut cx);
    assert!(sent(&rx).is_empty(), "nobody knows where that is");
    write(&mut cx, "52.5, 13.4");
    app.update(&mut cx, |app, cx| app.submit_location(cx));

    app.update_in(&mut cx, |app, window, cx| {
        app.start_location(window, cx);
        app.locate(window, cx);
    });
    cx.run_until_parked();
    app.update(&mut cx, |app, cx| app.submit_location(cx));
    let sent: Vec<_> = sent(&rx)
        .into_iter()
        .map(|command| match command {
            MessageCommand::SendLocation { location, own, .. } => (location.uri(), own),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        sent,
        [
            ("geo:52.5,13.4".to_owned(), false),
            ("geo:48.2,16.37;u=12".to_owned(), true)
        ]
    );
}

#[gpui::test]
fn a_message_is_written_now_and_sent_later(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let event = |cx: &mut VisualTestContext, event: TimelineEvent| {
        chat.update(cx, |chat, cx| chat.apply(id.clone(), event.into(), cx));
        cx.run_until_parked();
        draw(cx);
    };
    let text = |cx: &mut VisualTestContext| {
        app.read_with(cx, |app, cx| app.composer.read(cx).value().to_string())
    };
    assert!(!chat.read_with(&cx, |chat, _| chat.can_schedule()));
    event(&mut cx, TimelineEvent::Scheduled(Vec::new()));
    assert!(chat.read_with(&cx, |chat, _| chat.can_schedule()));

    // There has to be something to send.
    app.update_in(&mut cx, |app, window, cx| app.start_schedule(window, cx));
    assert!(app.read_with(&cx, |app, _| app.open.schedule.is_none()));
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("Happy birthday!".into(), window, cx);
        app.start_schedule(window, cx);
    });
    draw(&mut cx);
    let set_time = |cx: &mut VisualTestContext, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let time = app.open.schedule.as_ref().unwrap().time.clone();
            time.update(cx, |s, cx| s.set_value(text, window, cx));
            app.submit_schedule(cx);
        });
    };
    sent(&rx);
    set_time(&mut cx, "noon");
    assert!(sent(&rx).is_empty(), "that is not a time");
    let asked = |cx: &mut VisualTestContext| {
        set_time(cx, "12:30");
        // Not twice.
        app.update(cx, |app, cx| app.submit_schedule(cx));
        let sent = sent(&rx);
        let [MessageCommand::ScheduleText { body, at_ms, .. }] = &sent[..] else {
            panic!("{sent:?}");
        };
        assert_eq!(body, "Happy birthday!");
        let at = crate::times::local(*at_ms).unwrap();
        let tomorrow = chrono::Local::now().date_naive() + chrono::Days::new(1);
        assert_eq!(at.date_naive(), tomorrow);
        assert_eq!(at.format("%H:%M").to_string(), "12:30");
        *at_ms
    };
    let answer = |error: Option<&str>| TimelineEvent::ScheduleAnswer {
        conversation: conversation.clone(),
        error: error.map(str::to_owned),
    };

    // What the server refuses stays in the composer.
    asked(&mut cx);
    event(&mut cx, answer(Some("too late")));
    assert!(app.read_with(&cx, |app, _| app.open.schedule.is_some()));
    assert_eq!(text(&mut cx), "Happy birthday!");
    let at_ms = asked(&mut cx);
    event(&mut cx, answer(None));
    assert!(app.read_with(&cx, |app, _| app.open.schedule.is_none()));
    assert_eq!(text(&mut cx), "");

    let waiting = |id: &str, conversation: &str| caelum_core::ScheduledMessage {
        id: id.into(),
        conversation: ConversationId(conversation.into()),
        thread: None,
        text: Some("Happy birthday!".into()),
        at_ms,
    };
    let list = vec![
        waiting("one", "!a:example.org"),
        waiting("two", "!b:example.org"),
    ];
    event(&mut cx, TimelineEvent::Scheduled(list));
    let here = chat.read_with(&cx, |chat, _| {
        let messages = chat.open_scheduled();
        messages.iter().map(|m| m.id.clone()).collect::<Vec<_>>()
    });
    assert_eq!(here, ["one"]);
    // Taken back, it can be sent some other time.
    app.update_in(&mut cx, |app, window, cx| {
        app.unschedule(&waiting("one", "!a:example.org"), window, cx)
    });
    assert!(matches!(&sent(&rx)[..], [MessageCommand::CancelScheduled(id)] if id == "one"));
    assert_eq!(text(&mut cx), "Happy birthday!");
}

#[gpui::test]
fn a_live_location_is_shared_for_a_while_and_stopped(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    app.update(&mut cx, |app, _| {
        app.hooks.follow_location = Some(std::sync::Arc::new(|| {
            let (_, places) = async_channel::bounded(1);
            caelum_core::Following::new(places, || {})
        }))
    });
    app.update_in(&mut cx, |app, window, cx| app.start_location(window, cx));
    draw(&mut cx);
    app.update(&mut cx, |app, cx| app.start_live_location(900_000, cx));
    assert!(app.read_with(&cx, |app, _| app.open.location.is_none()));
    let conversation = ConversationId("!a:example.org".into());
    let shares = |cx: &mut VisualTestContext, shares| {
        chat.update(cx, |chat, cx| {
            chat.apply(id.clone(), TimelineEvent::LiveShares(shares).into(), cx)
        });
        draw(cx);
        chat.read_with(cx, |chat, _| chat.open_live_share().is_some())
    };
    let share = |conversation: &ConversationId| caelum_core::LiveShare {
        conversation: conversation.clone(),
        until_ms: Some(1_900_000_000_000),
    };
    assert!(shares(&mut cx, vec![share(&conversation)]));
    // Where the app can't look once closed, the notice offers to let it.
    let mut background = crate::BackgroundState::default();
    let mut begun = share(&conversation);
    let ends = super::location::ends_with_the_app;
    assert!(ends(&begun, &background));
    background.follows = true;
    assert!(!ends(&begun, &background));
    background.follows = false;
    begun.until_ms = None;
    assert!(
        !ends(&begun, &background),
        "asking before it is known where"
    );
    chat.update(&mut cx, |chat, _| chat.stop_live_location());
    assert!(!shares(
        &mut cx,
        vec![share(&ConversationId("!b:example.org".into()))]
    ));
    let sent = sent(&rx);
    assert!(
        matches!(
            &sent[..],
            [
                MessageCommand::StartLiveLocation { conversation: started, duration_ms: 900_000 },
                MessageCommand::StopLiveLocation(stopped),
            ] if *started == conversation && *stopped == conversation
        ),
        "{sent:?}"
    );
}

#[gpui::test]
fn an_older_message_is_loaded_to_be_shown(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let message = |event: &str| {
        let mut m = Message::text(event, "@bo:example.org", "hi", 100);
        m.event_id = Some(event.into());
        m
    };
    let load = |cx: &mut VisualTestContext, mut messages: Vec<Message>, end: bool| {
        let conversation = conversation.clone();
        messages.extend(enough_to_scroll(100));
        chat.update(cx, |chat, cx| {
            let reset = TimelineEvent::TimelineReset {
                conversation: conversation.clone(),
                messages,
            };
            let page = match end {
                true => TimelineEvent::HistoryExhausted(conversation),
                false => TimelineEvent::HistoryPageFinished {
                    conversation,
                    thread: None,
                    error: None,
                },
            };
            for event in [reset, page] {
                chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
            }
        });
        cx.run_until_parked();
    };
    let asked = |rx: &async_channel::Receiver<BackendCommand>| {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter(|command| {
                matches!(
                    command,
                    BackendCommand::Conversation(ConversationCommand::LoadOlder(_))
                )
            })
            .count()
    };
    load(&mut cx, vec![message("$3")], false);
    asked(&rx);
    app.update(&mut cx, |app, cx| app.go_to(&message("$1"), cx));
    assert_eq!(asked(&rx), 1);
    load(&mut cx, vec![message("$2"), message("$3")], false);
    assert_eq!(asked(&rx), 1, "goes on while the message is not there");
    load(&mut cx, ["$1", "$2", "$3"].map(message).to_vec(), false);
    assert_eq!(asked(&rx), 0);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.open.jumped.as_deref(), Some("$1"));
        assert!(app.open.seeking.is_none());
    });
    // One that is gone ends the search with the history.
    app.update(&mut cx, |app, cx| app.go_to(&message("$0"), cx));
    load(&mut cx, ["$1", "$2", "$3"].map(message).to_vec(), true);
    assert!(app.read_with(&cx, |app, _| app.open.seeking.is_none()));
}

#[gpui::test]
fn a_link_to_a_message_opens_its_room_and_thread(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!b:example.org".into());
    let link = ChatLink::Room {
        room: room.0.clone(),
        via: Vec::new(),
        message: Some("$reply".into()),
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.open_chat_link(link, window, cx)
    });
    chat.read_with(&cx, |chat, _| {
        assert_eq!(chat.active_conversation.as_ref(), Some(&room));
    });
    let sent = conversation_commands(&rx);
    assert!(
        sent.iter().any(|command| matches!(
            command,
            ConversationCommand::FindMessage { conversation, message }
                if *conversation == room && message == "$reply"
        )),
        "{sent:?}"
    );
    let found = |cx: &mut VisualTestContext, result| {
        chat.update(cx, |chat, cx| {
            let event = TimelineEvent::MessageFound {
                conversation: room.clone(),
                message: "$reply".into(),
                result,
            };
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
        });
        cx.run_until_parked();
    };
    found(&mut cx, Err("Gone.".into()));
    chat.read_with(&cx, |chat, _| {
        assert_eq!(chat.notice.as_deref(), Some("Gone."));
        assert!(chat.thread.is_none());
    });
    let place = FoundMessage {
        thread: Some("$root".into()),
        timestamp_ms: 10,
    };
    found(&mut cx, Ok(place));
    app.read_with(&cx, |app, cx| {
        let root = app.chat.read(cx).thread.as_ref().map(|t| t.root.as_str());
        assert_eq!(root, Some("$root"));
        assert_eq!(app.open.seeking.as_ref().unwrap().id, "$reply");
    });
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::ThreadReset {
            conversation: room.clone(),
            root: "$root".into(),
            messages: ["$root", "$reply"]
                .map(|id| Message::text(id, "@bo:example.org", "hi", 10))
                .into(),
        };
        let loaded = TimelineEvent::HistoryPageFinished {
            conversation: room.clone(),
            thread: Some("$root".into()),
            error: None,
        };
        for event in [event, loaded] {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
        }
    });
    cx.run_until_parked();
    app.read_with(&cx, |app, _| {
        assert_eq!(app.open.jumped.as_deref(), Some("$reply"));
        assert!(app.open.seeking.is_none());
    });
}

#[gpui::test]
fn the_messages_from_a_day_on_show_in_place_of_the_newest(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let message = |id: &str, sent: i64| {
        let mut m = Message::text(id, "@bo:example.org", format!("{id}\nof\nlines"), sent);
        m.event_id = Some(format!("${id}"));
        m
    };
    let apply = |cx: &mut VisualTestContext, event: TimelineEvent| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx)
        });
        draw(cx);
    };
    let reset = |from_ms, messages: Vec<Message>| TimelineEvent::PastReset {
        conversation: conversation.clone(),
        thread: None,
        from_ms,
        messages,
    };
    let go = |cx: &mut VisualTestContext, from_ms| {
        app.update_in(cx, |app, window, cx| app.go_to_day(from_ms, window, cx));
        draw(cx);
    };
    let top = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| {
            let top = app.messages.list.logical_scroll_top().item_ix;
            app.messages.shown.get(top).map(|m| m.id.clone())
        })
    };
    let run = |ids: std::ops::Range<i64>| ids.map(|n| message(&format!("m{n}"), n * 100));
    apply(
        &mut cx,
        TimelineEvent::TimelineReset {
            conversation: conversation.clone(),
            messages: run(70..100).collect(),
        },
    );
    conversation_commands(&rx);

    // Among the messages loaded already, there is nothing to load.
    go(&mut cx, 7450);
    assert_eq!(top(&cx).as_deref(), Some("m75"));
    assert!(conversation_commands(&rx).is_empty());
    go(&mut cx, 9950);
    chat.read_with(&cx, |chat, _| {
        assert!(chat.past.is_none());
        let notice = chat.notice.as_deref();
        assert_eq!(notice, Some("There are no messages from that day on."));
    });

    // Those from before are loaded, and start at the top.
    go(&mut cx, 2050);
    let asked = conversation_commands(&rx);
    assert!(
        matches!(
            asked[..],
            [ConversationCommand::OpenPast { from_ms: 2050, .. }]
        ),
        "{asked:?}"
    );
    // What comes for another day is not shown.
    apply(&mut cx, reset(100, run(1..9).collect()));
    assert_eq!(top(&cx), None);
    apply(&mut cx, reset(2050, run(10..60).collect()));
    assert_eq!(top(&cx).as_deref(), Some("m21"));
    // They say nothing about what is new, and leave no room to write.
    assert!(conversation_commands(&rx).is_empty());
    assert!(cx.debug_bounds("past-close").is_some());

    // More load at the end, and what the user reads stays where it is.
    app.update(&mut cx, |app, cx| {
        app.messages.list.scroll_to_end();
        cx.notify();
    });
    draw(&mut cx);
    let last = |cx: &mut VisualTestContext| cx.debug_bounds("msg-content-m59");
    let before = last(&mut cx).expect("the last one shows");
    chat.update(&mut cx, |chat, cx| {
        chat.load_newer(cx);
        chat.load_newer(cx);
    });
    let asked = conversation_commands(&rx);
    assert!(
        matches!(
            asked[..],
            [ConversationCommand::LoadPast { older: false, .. }]
        ),
        "{asked:?}"
    );
    apply(&mut cx, reset(2050, run(10..80).collect()));
    let after = last(&mut cx).expect("it still shows");
    assert!((after.top() - before.top()).abs() < px(20.));
    apply(
        &mut cx,
        TimelineEvent::PastPage {
            conversation: conversation.clone(),
            thread: None,
            older: false,
            end: true,
            error: None,
        },
    );
    chat.update(&mut cx, |chat, cx| chat.load_newer(cx));
    assert!(conversation_commands(&rx).is_empty(), "there are no more");

    // A message after them is with the newest.
    app.update(&mut cx, |app, cx| app.go_to(&message("m20", 2000), cx));
    assert!(chat.read_with(&cx, |chat, _| chat.past.is_some()));
    app.update(&mut cx, |app, cx| app.go_to(&message("m90", 9000), cx));
    app.read_with(&cx, |app, cx| {
        assert!(app.chat.read(cx).past.is_none());
        assert_eq!(app.open.jumped.as_deref(), Some("m90"));
    });
    let asked = conversation_commands(&rx);
    assert!(
        matches!(asked[0], ConversationCommand::ClosePast { .. }),
        "{asked:?}"
    );

    // So does the button go back there.
    go(&mut cx, 2050);
    apply(&mut cx, reset(2050, run(10..60).collect()));
    let back = cx.debug_bounds("past-close").unwrap();
    cx.simulate_click(back.center(), gpui::Modifiers::default());
    draw(&mut cx);
    app.read_with(&cx, |app, cx| {
        assert!(app.chat.read(cx).past.is_none());
        assert_eq!(app.messages.shown.last().unwrap().id, "m99");
        assert!(app.messages.list.is_following_tail());
    });
    assert!(cx.debug_bounds("past-close").is_none());

    // Where there are none, the newest stay.
    go(&mut cx, 2050);
    let why = "Your server cannot look up messages by their day.";
    apply(
        &mut cx,
        TimelineEvent::PastFailed {
            conversation: conversation.clone(),
            thread: None,
            from_ms: 2050,
            reason: why.into(),
        },
    );
    app.read_with(&cx, |app, cx| {
        let chat = app.chat.read(cx);
        assert!(chat.past.is_none());
        assert_eq!(chat.notice.as_deref(), Some(why));
        assert_eq!(app.messages.shown.last().unwrap().id, "m99");
    });
}

#[gpui::test]
fn a_thread_shows_what_is_new_and_goes_to_a_day(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let message = |id: &str, sent: i64| {
        let mut m = Message::text(id, "@bo:example.org", format!("{id}\nof\nlines"), sent);
        m.event_id = Some(format!("${id}"));
        m
    };
    let run = |ids: std::ops::Range<i64>| {
        ids.map(|n| message(&format!("m{n}"), n * 100))
            .collect::<Vec<_>>()
    };
    let apply = |cx: &mut VisualTestContext, event: TimelineEvent| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx)
        });
        draw(cx);
    };
    let read = |thread: Option<&str>, event: &str| TimelineEvent::ReadUpTo {
        conversation: conversation.clone(),
        thread: thread.map(str::to_owned),
        event_id: Some(event.into()),
    };
    let starts = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| {
            let mut shown = app.messages.shown.iter();
            let first = shown.find(|m| app.messages.starts_unread(m));
            first.map(|m| m.id.clone())
        })
    };
    let root = "$m1".to_owned();
    let thread = Some(root.clone());
    app.update_in(&mut cx, |app, window, cx| {
        app.close_open(window, cx);
        app.open_conversation(conversation.clone(), cx);
    });
    apply(&mut cx, read(None, "$m2"));
    apply(
        &mut cx,
        TimelineEvent::TimelineReset {
            conversation: conversation.clone(),
            messages: run(1..5),
        },
    );
    assert_eq!(starts(&cx).as_deref(), Some("m3"));

    // The thread has a line of its own.
    app.update_in(&mut cx, |app, window, cx| {
        app.open_thread(root.clone(), window, cx)
    });
    draw(&mut cx);
    let in_thread = |messages| TimelineEvent::ThreadReset {
        conversation: conversation.clone(),
        root: root.clone(),
        messages,
    };
    apply(&mut cx, read(thread.as_deref(), "$m75"));
    apply(&mut cx, in_thread(run(70..100)));
    assert_eq!(starts(&cx).as_deref(), Some("m76"));

    // It goes to a day, too.
    conversation_commands(&rx);
    assert!(cx.debug_bounds("thread-days").is_some());
    app.update_in(&mut cx, |app, window, cx| app.go_to_day(2050, window, cx));
    draw(&mut cx);
    let asked = conversation_commands(&rx);
    assert!(
        matches!(
            &asked[..],
            [ConversationCommand::OpenPast { from_ms: 2050, thread: of, .. }] if *of == thread
        ),
        "{asked:?}"
    );
    let reset = |thread: Option<String>, messages| TimelineEvent::PastReset {
        conversation: conversation.clone(),
        thread,
        from_ms: 2050,
        messages,
    };
    // What comes for the room is not shown there.
    apply(&mut cx, reset(None, run(1..9)));
    assert!(app.read_with(&cx, |app, _| app.messages.shown.is_empty()));
    apply(&mut cx, reset(thread.clone(), run(10..60)));
    app.read_with(&cx, |app, _| {
        let top = app.messages.list.logical_scroll_top().item_ix;
        assert_eq!(app.messages.shown[top].id, "m21");
    });
    assert!(cx.debug_bounds("past-close").is_some());
    chat.update(&mut cx, |chat, cx| chat.load_older(cx));
    let asked = conversation_commands(&rx);
    assert!(
        matches!(
            &asked[..],
            [ConversationCommand::LoadPast { older: true, thread: of, .. }] if *of == thread
        ),
        "{asked:?}"
    );

    // Back to its newest, and then to the room, whose line is still there.
    app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
    draw(&mut cx);
    app.read_with(&cx, |app, cx| {
        assert!(app.chat.read(cx).thread.is_some());
        assert_eq!(app.messages.shown.last().unwrap().id, "m99");
    });
    let asked = conversation_commands(&rx);
    assert!(
        matches!(&asked[0], ConversationCommand::ClosePast { thread: of, .. } if *of == thread),
        "{asked:?}"
    );
    app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
    draw(&mut cx);
    assert!(chat.read_with(&cx, |chat, _| chat.thread.is_none()));
    assert_eq!(starts(&cx).as_deref(), Some("m3"));
}

#[gpui::test]
fn a_day_is_picked_in_the_calendar(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, _id) = chat_fixture(cx);
    draw(&mut cx);
    conversation_commands(&rx);
    app.update_in(&mut cx, |app, window, cx| app.pick_day(window, cx));
    draw(&mut cx);
    assert!(cx.debug_bounds("days-panel").is_some());
    // Yesterday is the day before the one that starts out marked.
    cx.simulate_keystrokes("left enter");
    draw(&mut cx);
    assert!(cx.debug_bounds("days-panel").is_none());
    let from = chat.read_with(&cx, |chat, _| chat.past.as_ref().map(|p| p.from_ms));
    let from = crate::times::local(from.expect("the messages from then on show")).unwrap();
    let yesterday = chrono::Local::now().date_naive().pred_opt().unwrap();
    assert_eq!(from.date_naive(), yesterday);
}

#[gpui::test]
fn a_run_of_changes_opens_when_pressed(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let change = |id: &str| Message {
        event_id: Some(format!("${id}")),
        kind: MessageKind::Change,
        ..Message::text(id, "@bo:example.org", format!("{id} happened"), 100)
    };
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::TimelineReset {
            conversation: ConversationId("!a:example.org".into()),
            messages: vec![change("one"), change("two")],
        };
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
    });
    let shown = |cx: &mut VisualTestContext| -> Vec<String> {
        draw(cx);
        app.read_with(cx, |app, _| {
            app.messages.shown.iter().map(|m| m.id.clone()).collect()
        })
    };
    assert_eq!(shown(&mut cx), ["changes-one"]);
    for expected in [&["changes-one", "one", "two"][..], &["changes-one"]] {
        let line = cx.debug_bounds("change-changes-one").unwrap();
        cx.simulate_click(line.center(), gpui::Modifiers::default());
        assert_eq!(shown(&mut cx), expected);
    }
    // A link to one of them opens the run.
    app.update(&mut cx, |app, cx| {
        let to = super::open::Seeking {
            id: "$two".into(),
            ..Default::default()
        };
        app.go_to_message(to, cx);
        assert_eq!(app.open.jumped.as_deref(), Some("two"));
    });
    assert_eq!(shown(&mut cx), ["changes-one", "one", "two"]);
}

#[gpui::test]
fn a_link_to_a_room_shows_it_first_unless_the_user_is_in_it(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let follow = |cx: &mut VisualTestContext| {
        let link = ChatLink::Room {
            room: "#b:example.org".into(),
            via: vec!["a.example".into()],
            message: Some("$1".into()),
        };
        app.update_in(cx, |app, window, cx| app.open_chat_link(link, window, cx));
    };
    let answer = |cx: &mut VisualTestContext, joined| {
        chat.update(cx, |chat, cx| {
            let event = RoomEvent::RoomPreview {
                target: "#b:example.org".into(),
                result: Ok(RoomPreview {
                    room: SpaceChild {
                        id: ConversationId(
                            if joined { "!b" } else { "!c" }.to_owned() + ":example.org",
                        ),
                        name: "B".into(),
                        topic: None,
                        avatar: None,
                        members: 3,
                        joined,
                        space: false,
                        suggested: false,
                        alias: None,
                    },
                    join_rule: Some(JoinRule::Public),
                    world_readable: false,
                    warning: None,
                }),
            };
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        });
        cx.run_until_parked();
    };
    let a = ConversationId("!a:example.org".into());
    let b = ConversationId("!b:example.org".into());

    follow(&mut cx);
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::PreviewRoom { target, via }]
            if target == "#b:example.org" && *via == ["a.example"]
    ));
    answer(&mut cx, false);
    draw(&mut cx);
    assert!(
        room_commands(&rx).is_empty(),
        "nobody joins by a link alone"
    );
    chat.update(&mut cx, |chat, cx| {
        assert_eq!(chat.active_conversation.as_ref(), Some(&a));
        chat.join_previewed(None, cx);
        assert!(chat.pages.previewed.is_none());
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Join { target, via, .. }]
            if target == "#b:example.org" && *via == ["a.example"]
    ));
    // The message it is to shows once the user is in.
    chat.update(&mut cx, |chat, cx| {
        let event = RoomEvent::ConversationReady(b.clone());
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        assert_eq!(chat.active_conversation.as_ref(), Some(&b));
    });
    let finds = |rx| {
        conversation_commands(rx)
            .into_iter()
            .filter(|c| matches!(c, ConversationCommand::FindMessage { conversation, .. } if *conversation == b))
            .count()
    };
    assert_eq!(finds(&rx), 1);

    app.update(&mut cx, |app, cx| app.open_conversation(a, cx));
    follow(&mut cx);
    answer(&mut cx, true);
    chat.read_with(&cx, |chat, _| {
        assert!(chat.pages.previewed.is_none());
        assert_eq!(chat.active_conversation.as_ref(), Some(&b));
    });
    assert_eq!(finds(&rx), 1);
}

#[gpui::test]
fn a_link_to_a_person_shows_them_before_a_chat_starts(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, _id) = chat_fixture(cx);
    let press_message = |cx: &mut VisualTestContext| {
        draw(cx);
        cx.debug_bounds("person-message")
    };
    for (person, writes) in [("@bo:example.org", true), ("@me:example.org", false)] {
        app.update_in(&mut cx, |app, window, cx| {
            app.open_chat_link(ChatLink::Person(person.into()), window, cx)
        });
        assert_eq!(press_message(&mut cx).is_some(), writes, "{person}");
        // All it asks is what they say about themselves.
        let asked = rx.try_recv();
        assert!(
            matches!(
                &asked,
                Ok(BackendCommand::Account(caelum_core::AccountCommand::LookUpPresence(user)))
                    if user == person
            ),
            "{asked:?}"
        );
        assert_eq!(rx.len(), 0);
        app.read_with(&cx, |app, cx| {
            assert_eq!(app.back_target(cx), Some(BackTarget::Preview));
        });
    }
    app.update_in(&mut cx, |app, window, cx| app.system_back(window, cx));
    assert!(chat.read_with(&cx, |chat, _| chat.pages.previewed_person.is_none()));
}

#[gpui::test]
fn links_to_messages_rooms_and_people_are_copied(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let apply = |event: BackendEvent, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let copied = |cx: &mut VisualTestContext| {
        assert_eq!(
            chat.update(cx, |chat, _| chat.notice.take()).as_deref(),
            Some("Link copied")
        );
        cx.read_from_clipboard().unwrap().text().unwrap()
    };
    let mut sent = Message::text("m1", "@bo:example.org", "hello", 1);
    sent.event_id = Some("$m1".into());
    let mut sending = Message::text("m2", "@me:example.org", "hello", 2);
    sending.own = true;
    sending.state = MessageState::Sending;
    let mut deleted = Message::text("m3", "@bo:example.org", "", 3);
    deleted.event_id = Some("$m3".into());
    deleted.kind = MessageKind::Redacted;
    let reset = TimelineEvent::TimelineReset {
        conversation: conversation.clone(),
        messages: vec![sent, sending, deleted],
    };
    apply(BackendEvent::Timeline(reset), &mut cx);
    let menu = |message: &str, cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            app.open_message_menu(message.into(), gpui::Point::default(), cx);
            app.message_menu(cx)
        })
    };
    for message in ["m2", "m3"] {
        let offered = labels(menu(message, &mut cx));
        assert!(!offered.contains(&"Copy link".to_owned()), "{offered:?}");
    }
    let items = menu("m1", &mut cx);
    pick(items, "Copy link", &mut cx);
    assert_eq!(copied(&mut cx), "https://example.org/!a:example.org/$m1");

    // A room by its address, where it has one.
    let room_link = |cx: &mut VisualTestContext| {
        let items = app.update(cx, |app, cx| app.room_menu(false, cx));
        pick(items, "Copy link", cx);
        copied(cx)
    };
    assert_eq!(room_link(&mut cx), "https://example.org/!a:example.org");
    let mut details = changeable_room();
    details.conversation = conversation.clone();
    details.room = Some(caelum_core::RoomSettings {
        main_alias: Some("#a:example.org".into()),
        ..Default::default()
    });
    let event = RoomEvent::Details(Box::new(details));
    apply(BackendEvent::Room(event), &mut cx);
    assert_eq!(room_link(&mut cx), "https://example.org/#a:example.org");

    // A person, from the dialog about them and from their direct chat.
    chat.update(&mut cx, |chat, cx| {
        chat.preview_person("@me:example.org".into(), cx)
    });
    draw(&mut cx);
    let button = cx.debug_bounds("person-link").expect("a button");
    cx.simulate_click(button.center(), gpui::Modifiers::default());
    assert_eq!(copied(&mut cx), "https://example.org/@me:example.org");
    chat.update(&mut cx, |chat, cx| chat.close_preview(cx));
    let mut direct = Conversation::new("!bo:example.org", "Bo", ConversationKind::Direct);
    direct.peer = Some(caelum_core::PeerIdentity {
        user_id: "@bo:example.org".into(),
        trust: caelum_core::IdentityTrust::Unverified,
    });
    let direct_id = direct.id.clone();
    let event = RoomEvent::ConversationUpserted(direct);
    apply(BackendEvent::Room(event), &mut cx);
    app.update(&mut cx, |app, cx| app.open_conversation(direct_id, cx));
    draw(&mut cx);
    assert_eq!(room_link(&mut cx), "https://example.org/@bo:example.org");
}

#[gpui::test]
fn an_edited_message_shows_what_it_said_before(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let conversation = ConversationId("!a:example.org".into());
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx)
        });
        draw(cx);
    };
    let asked = || -> Vec<String> {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|command| match command {
                BackendCommand::Message(MessageCommand::ListRevisions { event_id, .. }) => {
                    Some(event_id)
                }
                _ => None,
            })
            .collect()
    };
    let mut edited = Message::text("m1", "@bo:example.org", "hello", 1);
    edited.event_id = Some("$m1".into());
    edited.edited = true;
    let mut plain = Message::text("m2", "@bo:example.org", "hello", 2);
    plain.event_id = Some("$m2".into());
    let reset = TimelineEvent::TimelineReset {
        conversation: conversation.clone(),
        messages: vec![edited, plain],
    };
    apply(reset, &mut cx);
    let menu = |message: &str, cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            app.open_message_menu(message.into(), gpui::Point::default(), cx);
            app.message_menu(cx)
        })
    };
    assert!(!labels(menu("m2", &mut cx)).contains(&"Edit history".to_owned()));
    let items = menu("m1", &mut cx);
    pick(items, "Edit history", &mut cx);
    assert_eq!(asked(), ["$m1"]);
    assert!(cx.debug_bounds("revisions-close").is_some());
    app.update_in(&mut cx, |app, window, cx| {
        assert_eq!(app.back_target(cx), Some(BackTarget::Revisions));
        app.system_back(window, cx);
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("revisions-close").is_none());

    // The mark after its text shows them too.
    let mark = cx.debug_bounds("edited-m1").expect("a mark");
    cx.simulate_click(mark.center(), gpui::Modifiers::default());
    draw(&mut cx);
    assert_eq!(asked(), ["$m1"]);
    let said = |text: Option<&str>, at| Revision {
        timestamp_ms: at,
        body: text.map(Into::into),
        formatted: None,
    };
    let answer = |message: &str, result| TimelineEvent::Revisions {
        conversation: conversation.clone(),
        message: message.into(),
        result,
    };
    let listed = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            let shown = chat.open_revisions().unwrap();
            shown
                .listed
                .as_ref()
                .map(|r| r.as_ref().map(Vec::len))
                .map(|r| r.map_err(Clone::clone))
        })
    };
    apply(answer("$other", Ok(Vec::new())), &mut cx);
    assert_eq!(listed(&cx), None, "it is about another message");
    apply(answer("$m1", Err("no network".into())), &mut cx);
    assert_eq!(listed(&cx), Some(Err("no network".into())));
    let versions = vec![said(Some("helo"), 1), said(None, 2), said(Some("hello"), 3)];
    apply(answer("$m1", Ok(versions)), &mut cx);
    assert_eq!(listed(&cx), Some(Ok(3)));
    let close = cx.debug_bounds("revisions-close").unwrap();
    cx.simulate_click(close.center(), gpui::Modifiers::default());
    draw(&mut cx);
    assert!(chat.read_with(&cx, |chat, _| chat.open_revisions().is_none()));
}

#[gpui::test]
fn the_link_the_app_was_opened_with_waits_for_an_account(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let shown = |cx: &mut VisualTestContext, event| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        cx.run_until_parked();
        chat.read_with(cx, |chat, _| chat.pages.previewed_person.clone())
    };
    shown(&mut cx, BackendEvent::Disconnected("no network".into()));
    app.update_in(&mut cx, |app, window, cx| {
        app.from_outside.link = Some(ChatLink::Person("@bo:example.org".into()));
        app.follow_waiting_link(window, cx);
    });
    let trying = BackendEvent::Status("Connecting…".into());
    assert_eq!(shown(&mut cx, trying), None);
    let connected = shown(&mut cx, BackendEvent::Status(String::new()));
    assert_eq!(connected.as_deref(), Some("@bo:example.org"));
}

/// What another app shared goes to the conversation the user picks, after
/// what they wrote there, and is not sent.
#[gpui::test]
fn what_is_shared_goes_into_the_composer_of_a_conversation(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    let file = dir.path().join("notes.txt");
    std::fs::write(&file, "notes").unwrap();
    let there = ConversationId("!b:example.org".into());
    chat.update(&mut cx, |chat, _| {
        chat.set_draft((id.clone(), there.clone(), None), "Look: ")
    });
    let shared = crate::Shared {
        text: " https://example.org/page\n".into(),
        files: vec![file.clone()],
        unread: 0,
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.shared_with(shared.clone(), window, cx)
    });
    draw(&mut cx);
    app.update_in(&mut cx, |app, window, cx| {
        assert!(app.switcher.shown);
        let input = app.switcher.input.clone();
        input.update(cx, |input, cx| input.set_value("B", window, cx));
        app.switcher_open_chosen(window, cx);
    });
    draw(&mut cx);
    let holds = |app: &CaelumApp, cx: &gpui::App| {
        let files: Vec<_> = app
            .writing
            .along
            .attached
            .iter()
            .map(|f| f.path.clone())
            .collect();
        (app.composer.read(cx).value().to_string(), files)
    };
    app.read_with(&cx, |app, cx| {
        assert!(!app.switcher.shown);
        assert_eq!(app.chat.read(cx).active_conversation, Some(there.clone()));
        let text = "Look:\nhttps://example.org/page".to_owned();
        assert_eq!(holds(app, cx), (text, vec![file.clone()]));
    });
    let sent = std::iter::from_fn(|| rx.try_recv().ok())
        .any(|c| matches!(c, BackendCommand::Message(_) | BackendCommand::Media(_)));
    assert!(!sent, "the user sends it");

    // The dialog goes with Back, and nothing is left of what was shared.
    app.update_in(&mut cx, |app, window, cx| {
        let another = crate::Shared {
            text: "more".into(),
            ..Default::default()
        };
        app.shared_with(another, window, cx);
        assert_eq!(app.back_target(cx), Some(BackTarget::Switcher));
        app.system_back(window, cx);
        assert!(!app.switcher.shown && app.from_outside.shared.is_none());
        assert_eq!(app.back_target(cx), Some(BackTarget::Chat));
    });
}

/// Without an account, what was shared waits for one.
#[gpui::test]
fn what_is_shared_waits_for_an_account(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    chat.update(&mut cx, |chat, _| chat.accounts[0].signing_in = true);
    let shared = crate::Shared {
        text: "hello".into(),
        ..Default::default()
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.shared_with(shared, window, cx)
    });
    draw(&mut cx);
    assert!(!app.read_with(&cx, |app, _| app.switcher.shown));
    assert!(chat.read_with(&cx, |chat, _| chat.notice.is_some()));
    chat.update(&mut cx, |chat, cx| {
        chat.accounts[0].signing_in = false;
        cx.notify();
    });
    draw(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.switcher.shown));
}

/// The commands about rooms the app sent, in order.
fn room_commands(rx: &async_channel::Receiver<BackendCommand>) -> Vec<RoomCommand> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|command| match command {
            BackendCommand::Room(command) => Some(command),
            _ => None,
        })
        .collect()
}

/// A space the user may change, holding `rooms`.
fn own_space(rooms: &[&str]) -> Space {
    Space {
        id: ConversationId("!space:example.org".into()),
        name: "Space".into(),
        rooms: rooms.iter().map(|r| ConversationId((*r).into())).collect(),
        can_edit: true,
        can_rename: true,
        can_invite: true,
        can_set_topic: true,
        can_set_avatar: true,
        ..Default::default()
    }
}

#[gpui::test]
fn a_room_is_shown_before_it_is_joined(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let target = "#cats:example.org".to_owned();
    app.update_in(&mut cx, |app, window, cx| {
        app.open_add_box(AddBox::Room, window, cx);
        app.fields
            .join
            .update(cx, |s, cx| s.set_value(target.clone(), window, cx));
        app.submit_add_box(window, cx);
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::PreviewRoom { target: asked, .. }] if *asked == target
    ));
    let answer = |cx: &mut VisualTestContext, target: &str| {
        let preview = RoomPreview {
            room: SpaceChild {
                id: ConversationId("!cats:example.org".into()),
                name: "Cats".into(),
                topic: Some("Pictures".into()),
                avatar: None,
                members: 3,
                joined: false,
                space: false,
                suggested: false,
                alias: Some(target.to_owned()),
            },
            join_rule: Some(JoinRule::Public),
            world_readable: true,
            ..Default::default()
        };
        chat.update(cx, |chat, cx| {
            let event = RoomEvent::RoomPreview {
                target: target.to_owned(),
                result: Ok(preview),
            };
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        });
    };
    let answered = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            chat.pages
                .previewed
                .as_ref()
                .is_some_and(|p| p.result.is_some())
        })
    };
    answer(&mut cx, "#dogs:example.org");
    assert!(!answered(&cx), "an answer about another room is not shown");
    answer(&mut cx, &target);
    assert!(answered(&cx));
    draw(&mut cx);
    assert!(room_commands(&rx).is_empty(), "looking does not join");
}

#[gpui::test]
fn a_room_can_be_read_before_it_is_joined(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let cats = ConversationId("!cats:example.org".into());
    let preview = |world_readable, space| RoomPreview {
        room: SpaceChild {
            id: cats.clone(),
            name: "Cats".into(),
            topic: None,
            avatar: None,
            members: 3,
            joined: false,
            space,
            suggested: false,
            alias: None,
        },
        join_rule: Some(JoinRule::Public),
        world_readable,
        warning: None,
    };
    let apply = |cx: &mut VisualTestContext, event| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx)
        });
        cx.run_until_parked();
        draw(cx);
    };
    let look = |cx: &mut VisualTestContext, preview| {
        chat.update(cx, |chat, cx| chat.look_at(cats.0.clone(), cx));
        let event = RoomEvent::RoomPreview {
            target: cats.0.clone(),
            result: Ok(preview),
        };
        apply(cx, event);
        cx.debug_bounds("preview-read").is_some()
    };
    assert!(!look(&mut cx, preview(false, false)), "its members' only");
    assert!(
        !look(&mut cx, preview(true, true)),
        "spaces have no messages"
    );
    assert!(look(&mut cx, preview(true, false)));
    room_commands(&rx);
    chat.update(&mut cx, |chat, cx| chat.visit_previewed(cx));
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Visit(asked)] if **asked == preview(true, false)
    ));

    // Its messages show, and nothing that takes being in it.
    let mut visited = Conversation::new(cats.0.clone(), "Cats", ConversationKind::Group);
    visited.visit = Some(Visit {
        join_rule: Some(JoinRule::Public),
    });
    apply(&mut cx, RoomEvent::ConversationUpserted(visited));
    apply(&mut cx, RoomEvent::ConversationReady(cats.clone()));
    let mut message = Message::text("m1", "@bo:example.org", "Meow", 1);
    message.event_id = Some("$m1".into());
    message.thread = Some(ThreadSummary {
        replies: 1,
        latest: None,
    });
    let mut alone = Message::text("m2", "@bo:example.org", "Purr", 2);
    alone.event_id = Some("$m2".into());
    chat.update(&mut cx, |chat, cx| {
        assert_eq!(chat.active_conversation.as_ref(), Some(&cats));
        assert!(chat.visits());
        let event = TimelineEvent::TimelineReset {
            conversation: cats.clone(),
            messages: vec![message, alone],
        };
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
    });
    cx.run_until_parked();
    draw(&mut cx);
    assert!(cx.debug_bounds("visit-join").is_some());
    for absent in ["search", "room-menu", "threads"] {
        assert!(cx.debug_bounds(absent).is_none(), "{absent}");
    }
    let menu = |cx: &mut VisualTestContext, message: &str| {
        app.update(cx, |app, cx| {
            app.open_message_menu(message.into(), gpui::Point::default(), cx)
        });
        menu_labels(&app, cx)
    };
    assert_eq!(
        menu(&mut cx, "m1"),
        [
            "Open thread",
            "Copy text",
            "Translate",
            "Copy link",
            "Forward"
        ]
    );
    assert_eq!(
        menu(&mut cx, "m2"),
        ["Copy text", "Translate", "Copy link", "Forward"]
    );
    app.update(&mut cx, |app, cx| app.close_message_menu(cx));

    // It is there while it is open, whatever the server lists.
    let listed = |ids: &[&str]| {
        let rooms = ids.iter();
        let rooms = rooms.map(|id| Conversation::new(*id, "Room", ConversationKind::Group));
        RoomEvent::ConversationsReset(rooms.collect())
    };
    apply(&mut cx, listed(&["!a:example.org"]));
    assert!(chat.read_with(&cx, |chat, _| chat.visits()));
    conversation_commands(&rx);
    chat.update(&mut cx, |chat, _| chat.join_visited(None));
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Join { target, .. }] if *target == cats.0
    ));
    apply(&mut cx, listed(&["!a:example.org", &cats.0]));
    assert!(!chat.read_with(&cx, |chat, _| chat.visits()));
    assert!(
        conversation_commands(&rx)
            .iter()
            .any(|c| matches!(c, ConversationCommand::LoadOlder(room) if *room == cats)),
        "its live messages load"
    );
    assert!(cx.debug_bounds("visit-join").is_none());
    assert!(cx.debug_bounds("search").is_some());
}

#[gpui::test]
fn a_room_read_without_joining_is_gone_once_closed(cx: &mut TestAppContext) {
    use super::sidebar::SidebarRow;
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let cats = ConversationId("!cats:example.org".into());
    let sections = |cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            let rows = app.sidebar_rows(cx).into_iter();
            let rows = rows.filter_map(|row| match row {
                SidebarRow::Section { label, .. } => Some(label),
                _ => None,
            });
            rows.collect::<Vec<_>>()
        })
    };
    chat.update(&mut cx, |chat, cx| {
        let mut visited = Conversation::new(cats.0.clone(), "Cats", ConversationKind::Group);
        visited.visit = Some(Visit::default());
        for event in [
            RoomEvent::ConversationUpserted(visited),
            RoomEvent::ConversationReady(cats.clone()),
        ] {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        }
    });
    assert_eq!(
        sections(&mut cx),
        ["Not joined", "Direct messages", "Rooms"]
    );
    chat.update(&mut cx, |chat, cx| {
        chat.open_conversation(ConversationId("!a:example.org".into()), cx);
        let account = chat.active().unwrap();
        assert!(account.conversations.get(&cats).is_none());
        assert!(account.timelines.get(&cats).is_none());
    });
    assert_eq!(sections(&mut cx), ["Direct messages", "Rooms"]);
}

#[gpui::test]
fn the_room_of_a_list_offers_to_follow_it(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent, ConversationDetails, PolicyList};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let list = ConversationId("!list:example.org".into());
    let offers = |cx: &mut VisualTestContext, followed: &[&ConversationId]| {
        let followed = followed.iter().map(|id| PolicyList {
            id: (*id).clone(),
            name: "Pests".into(),
            people: 1,
            ..Default::default()
        });
        let followed = AccountEvent::PolicyLists(followed.collect());
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Account(followed), cx)
        });
        cx.run_until_parked();
        draw(cx);
        cx.debug_bounds("follow-list")
    };
    let mut room = Conversation::new(list.0.clone(), "Pests", ConversationKind::Group);
    room.policy_list = true;
    let details = |room: &str| {
        RoomEvent::Details(Box::new(ConversationDetails {
            conversation: ConversationId(room.into()),
            room: Some(Default::default()),
            ..Default::default()
        }))
    };
    chat.update(&mut cx, |chat, cx| {
        for event in [
            RoomEvent::ConversationUpserted(room),
            details(&list.0),
            details("!a:example.org"),
        ] {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        }
    });
    assert!(offers(&mut cx, &[]).is_none(), "an ordinary room");
    app.update(&mut cx, |app, cx| app.open_conversation(list.clone(), cx));
    let follow = offers(&mut cx, &[]).expect("a button to follow it");
    while rx.try_recv().is_ok() {}
    cx.simulate_click(follow.center(), gpui::Modifiers::default());
    assert!(matches!(
        rx.try_recv(),
        Ok(BackendCommand::Account(AccountCommand::FollowPolicyList { list: followed, follow: true }))
            if followed == list.0
    ));
    assert!(offers(&mut cx, &[&list]).is_none(), "followed already");
}

#[gpui::test]
fn people_on_a_list_are_banned_once_the_user_says_so(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent, ListedPeople, ListedPerson, PolicyList};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let tell = |event: AccountEvent, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Account(event), cx)
        });
        cx.run_until_parked();
        draw(cx);
    };
    let pest = |name: &str| ListedPerson {
        user: format!("@{name}:example.org"),
        list: "Pests".into(),
        reason: "spam".into(),
        rooms: vec![(ConversationId("!b:example.org".into()), "Square".into())],
        ..Default::default()
    };
    let there = |people: &[ListedPerson]| {
        AccountEvent::ListedPeople(Some(ListedPeople {
            people: people.to_vec(),
            ..Default::default()
        }))
    };
    let press = |button: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(button).expect(button).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        cx.run_until_parked();
        draw(cx);
    };
    let sent = || {
        let sent = std::iter::from_fn(|| rx.try_recv().ok());
        let accounts = sent.filter_map(|command| match command {
            BackendCommand::Account(command) => Some(command),
            _ => None,
        });
        accounts.collect::<Vec<_>>()
    };
    let list = PolicyList {
        name: "Pests".into(),
        people: 2,
        ..Default::default()
    };
    tell(AccountEvent::PolicyLists(vec![list]), &mut cx);
    tell(AccountEvent::ListedPeople(None), &mut cx);
    assert!(cx.debug_bounds("listed-news").is_none(), "nobody asked");

    // Those the user was told of are not news again; others are.
    let (one, two) = (pest("one"), pest("two"));
    // The whole page fits.
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(2400.)));
    tell(there(std::slice::from_ref(&one)), &mut cx);
    press("listed-hide", &mut cx);
    assert!(cx.debug_bounds("listed-news").is_none());
    tell(there(&[]), &mut cx);
    tell(there(std::slice::from_ref(&one)), &mut cx);
    assert!(cx.debug_bounds("listed-news").is_none());
    tell(there(&[one.clone(), two.clone()]), &mut cx);
    sent();
    press("listed-show", &mut cx);
    assert!(cx.debug_bounds("listed-news").is_none());
    assert!(cx.debug_bounds("tell-of-listed").is_some(), "the settings");

    // Nobody is banned before the user confirmed it, and then those they saw.
    let settings = app.read_with(&cx, |app, _| app.settings.clone());
    settings.update(&mut cx, |panel, cx| panel.try_ban(vec![two.clone()], cx));
    cx.run_until_parked();
    tell(there(&[one, two.clone(), pest("three")]), &mut cx);
    let bans = |sent: Vec<AccountCommand>| {
        let bans = sent.into_iter().filter_map(|command| match command {
            AccountCommand::BanListedPeople(people) => Some(people),
            _ => None,
        });
        bans.collect::<Vec<_>>()
    };
    assert!(bans(sent()).is_empty());
    press("ban-listed-confirm", &mut cx);
    assert_eq!(bans(sent()), [vec![two]]);
    assert!(cx.debug_bounds("ban-listed-confirm").is_none());
}

#[gpui::test]
fn rules_of_a_list_are_written_in_its_settings(cx: &mut TestAppContext) {
    use caelum_core::{PolicyRule, PolicyRules};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    let room = ConversationId("!a:example.org".into());
    let event = |cx: &mut VisualTestContext, event: RoomEvent| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx)
        });
        cx.run_until_parked();
        draw(cx);
    };
    let rules = |can_change, entities: &[&str]| RoomEvent::PolicyRules {
        conversation: room.clone(),
        result: Ok(PolicyRules {
            rules: entities
                .iter()
                .map(|entity| PolicyRule {
                    entity: (*entity).into(),
                    reason: "spam".into(),
                })
                .collect(),
            can_change,
        }),
    };
    event(&mut cx, RoomEvent::Details(Box::new(changeable_room())));
    let has_rules = |cx: &mut VisualTestContext| {
        app.read_with(cx, |app, cx| {
            app.room_pages(cx).iter().any(|e| e.page == RoomPage::Rules)
        })
    };
    assert!(!has_rules(&mut cx), "an ordinary room");
    let mut list = Conversation::new(room.0.clone(), "Pests", ConversationKind::Group);
    list.policy_list = true;
    event(&mut cx, RoomEvent::ConversationUpserted(list));
    assert!(has_rules(&mut cx));
    room_commands(&rx);
    // The composer has the name that came after the room opened.
    let hint = app.read_with(&cx, |app, _| app.writing.hint.clone());
    assert!(hint.contains("Pests"), "{hint}");
    let followed = |id: &ConversationId| caelum_core::PolicyList {
        id: id.clone(),
        name: "Pests".into(),
        ..Default::default()
    };
    chat.update(&mut cx, |chat, cx| {
        let lists = caelum_core::AccountEvent::PolicyLists(vec![followed(&room)]);
        chat.apply_test_event(id.clone(), BackendEvent::Account(lists), cx)
    });
    cx.run_until_parked();
    draw(&mut cx);
    assert!(cx.debug_bounds("follow-list").is_none());
    press(&mut cx, "list-rules");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::FetchPolicyRules(_)]
    ));

    // Who may not write rules sees them.
    event(&mut cx, rules(false, &["@pest:bad.example"]));
    assert!(cx.debug_bounds("rule-reason-submit").is_none());
    assert!(cx.debug_bounds("rule-remove-@pest:bad.example").is_none());
    event(&mut cx, rules(true, &["@pest:bad.example"]));
    let entity = app.read_with(&cx, |app, _| app.rooms.rule_entity.clone());
    let typed = |cx: &mut VisualTestContext| entity.read_with(cx, |s, _| s.value().to_string());
    entity.update_in(&mut cx, |s, window, cx| {
        s.set_value(" bad.example ", window, cx)
    });
    press(&mut cx, "rule-reason-submit");
    // Not twice.
    press(&mut cx, "rule-reason-submit");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::AddPolicyRule { rule, .. }] if rule.entity == "bad.example"
    ));
    // What did not take can be corrected.
    let refused = RoomEvent::PolicyRules {
        conversation: room.clone(),
        result: Err("not today".into()),
    };
    event(&mut cx, refused);
    assert_eq!(typed(&mut cx), " bad.example ");
    press(&mut cx, "rule-reason-submit");
    room_commands(&rx);
    event(&mut cx, rules(true, &["@pest:bad.example", "bad.example"]));
    assert_eq!(typed(&mut cx), "");
    press(&mut cx, "rule-remove-@pest:bad.example");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::RemovePolicyRule { entity, .. }] if entity == "@pest:bad.example"
    ));

    // A list of the user's own starts in their settings.
    let settings = app.read_with(&cx, |app, _| app.settings.clone());
    for typed in [" ", " Pests "] {
        settings.update_in(&mut cx, |panel, window, cx| {
            panel.open(&id, window, cx);
            panel.try_new_list(typed, window, cx)
        });
    }
    let sent = room_commands(&rx);
    assert!(matches!(&sent[..], [RoomCommand::CreatePolicyList { name }] if name == "Pests"));
}

#[gpui::test]
fn a_profile_says_something_about_the_user(cx: &mut TestAppContext) {
    use caelum_core::{About, AccountCommand, AccountEvent};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(2000.)));
    let settings = app.read_with(&cx, |app, _| app.settings.clone());
    settings.update_in(&mut cx, |panel, window, cx| panel.open(&id, window, cx));
    draw(&mut cx);
    press(&mut cx, "settings-page-Profile");
    assert!(
        cx.debug_bounds("settings-about-save").is_none(),
        "no place for it"
    );
    let about = |biography: &str| About {
        pronouns: Some("they/them".into()),
        biography: Some(biography.into()),
    };
    let says = |cx: &mut VisualTestContext, about: About| {
        chat.update(cx, |chat, cx| {
            let event = BackendEvent::Account(AccountEvent::About(about));
            chat.apply_test_event(id.clone(), event, cx);
        });
        cx.run_until_parked();
        draw(cx);
    };
    // Known only after the settings opened, and then changed elsewhere.
    says(&mut cx, about("Hello"));
    assert_eq!(
        settings.read_with(&cx, |s, cx| s.about_typed(cx)),
        ["they/them", "Hello"]
    );
    settings.update_in(&mut cx, |s, window, cx| {
        s.type_pronouns("she/her, it/its", window, cx)
    });
    says(&mut cx, about("Hello world"));
    assert_eq!(
        settings.read_with(&cx, |s, cx| s.about_typed(cx)),
        ["she/her, it/its", "Hello world"]
    );
    while rx.try_recv().is_ok() {}
    press(&mut cx, "settings-about-save");
    let Ok(BackendCommand::Account(AccountCommand::SetAbout(sent))) = rx.try_recv() else {
        panic!("nothing was saved");
    };
    assert_eq!(sent.pronouns.as_deref(), Some("she/her, it/its"));
    assert_eq!(sent.biography.as_deref(), Some("Hello world"));
}

#[gpui::test]
fn who_may_join_can_go_by_a_space(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let spaces = |cx: &mut VisualTestContext, rooms: &[&str]| {
        chat.update(cx, |chat, cx| {
            let event = RoomEvent::Spaces(vec![own_space(rooms)]);
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        });
    };
    // The room is in no space, so the user has to say which.
    spaces(&mut cx, &[]);
    app.update(&mut cx, |app, cx| {
        app.pick_join_rule(JoinRule::Restricted, cx);
        assert_eq!(app.open.restricting, Some(JoinRule::Restricted));
    });
    assert!(room_commands(&rx).is_empty());
    // In one, that one is taken.
    spaces(&mut cx, &["!a:example.org"]);
    app.update(&mut cx, |app, cx| {
        app.pick_join_rule(JoinRule::Restricted, cx);
        assert_eq!(app.open.restricting, None);
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::SetJoinRule { rule: JoinRule::Restricted, spaces, .. }]
            if *spaces == [own_space(&[]).id]
    ));
}

#[gpui::test]
fn a_space_takes_new_rooms_and_changes(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let space = own_space(&["!a:example.org"]);
    chat.update(&mut cx, |chat, cx| {
        let event = RoomEvent::Spaces(vec![space.clone()]);
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        chat.select_space(Some(space.id.clone()), cx);
        chat.browse_space(space.id.clone(), cx);
        let event = RoomEvent::SpaceRooms {
            space: space.id.clone(),
            rooms: vec![SpaceChild {
                id: ConversationId("!a:example.org".into()),
                name: "A".into(),
                topic: None,
                avatar: None,
                members: 1,
                joined: true,
                space: false,
                suggested: false,
                alias: None,
            }],
            more: false,
            error: None,
        };
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        let outside = chat.rooms_outside_space();
        assert_eq!(
            outside,
            [(ConversationId("!b:example.org".into()), "B".into())]
        );
    });
    room_commands(&rx);
    app.update_in(&mut cx, |app, window, cx| {
        app.start_space_edit(crate::state::SpaceEdit::Settings, window, cx);
        assert_eq!(app.rooms.space_name.read(cx).value().as_ref(), "Space");
        app.rooms
            .space_name
            .update(cx, |s, cx| s.set_value("Garden", window, cx));
        app.rooms
            .space_topic
            .update(cx, |s, cx| s.set_value("What grows", window, cx));
    });
    draw(&mut cx);
    app.update(&mut cx, |app, cx| {
        app.submit_space_change(SpaceChange::Name, cx)
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Rename { conversation, name }]
            if *conversation == space.id && name == "Garden"
    ));
    // The rest that was typed is still there to save.
    draw(&mut cx);
    app.update(&mut cx, |app, cx| {
        app.submit_space_change(SpaceChange::Topic, cx)
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::SetTopic { conversation, topic }]
            if *conversation == space.id && topic == "What grows"
    ));
    // Its rooms move past each other, and not past the ends.
    let [a, b] = ["!a:example.org", "!b:example.org"].map(|id| ConversationId(id.into()));
    app.update_in(&mut cx, |app, window, cx| {
        app.start_space_edit(crate::state::SpaceEdit::Order, window, cx);
    });
    chat.update(&mut cx, |chat, cx| {
        let listing = chat.pages.space_rooms.as_mut().unwrap();
        listing.rooms.push(SpaceChild {
            id: b.clone(),
            name: "B".into(),
            ..Default::default()
        });
        chat.move_space_room(&b, false, cx);
        chat.move_space_room(&b, true, cx);
        chat.move_space_room(&b, true, cx);
        chat.move_space_room(&b, false, cx);
        chat.suggest_space_room(&b, true, cx);
        let listing = chat.pages.space_rooms.as_ref().unwrap();
        assert!(listing.rooms[1].id == b && listing.rooms[1].suggested);
    });
    draw(&mut cx);
    assert!(matches!(
        &room_commands(&rx)[..],
        [
            RoomCommand::MoveInSpace { room: first, after: None, .. },
            RoomCommand::MoveInSpace { room: second, after: Some(after), .. },
            RoomCommand::SetSuggested { room: third, suggested: true, .. },
        ] if [first, second, third] == [&b; 3] && *after == a
    ));
    // A group chat created while the space shows goes in it, unless unticked.
    for (ticked, expected) in [(true, Some(space.id.clone())), (false, None)] {
        app.update_in(&mut cx, |app, window, cx| {
            app.open_add_box(AddBox::Create, window, cx);
            app.add.in_space = ticked;
            app.fields
                .create_name
                .update(cx, |s, cx| s.set_value("New", window, cx));
            app.submit_create(window, cx);
        });
        assert!(matches!(
            &room_commands(&rx)[..],
            [RoomCommand::CreateRoom { space, .. }] if *space == expected
        ));
    }
    // A subspace always goes in the space being browsed, a space in none.
    for (kind, expected) in [
        (AddBox::Subspace, Some(space.id.clone())),
        (AddBox::Space, None),
    ] {
        app.update_in(&mut cx, |app, window, cx| {
            app.open_add_box(kind, window, cx);
            app.add.in_space = false;
        });
        draw(&mut cx);
        app.update_in(&mut cx, |app, window, cx| {
            app.fields
                .create_name
                .update(cx, |s, cx| s.set_value("Beds", window, cx));
            app.submit_create(window, cx);
        });
        assert!(matches!(
            &room_commands(&rx)[..],
            [RoomCommand::CreateSpace { name, space, .. }]
                if name == "Beds" && *space == expected
        ));
    }
}

#[gpui::test]
fn each_space_inside_the_open_one_has_a_heading_that_opens_it(cx: &mut TestAppContext) {
    use super::sidebar::SidebarRow;

    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let nested = |name: &str, level, rooms: &[&str]| Space {
        id: ConversationId(format!("!{name}:example.org")),
        name: name.into(),
        level,
        ..own_space(rooms)
    };
    let deep = nested("deep", 2, &["!deep:example.org", "!a:example.org"]);
    let spaces = vec![
        nested("top", 0, &["!inner:example.org", "!other:example.org"]),
        nested(
            "inner",
            1,
            &[
                "!inner:example.org",
                "!b:example.org",
                "!deep:example.org",
                "!a:example.org",
            ],
        ),
        nested("other", 1, &["!other:example.org"]),
        deep.clone(),
        // Inside none of them.
        nested("bare", 2, &["!bare:example.org"]),
    ];
    chat.update(&mut cx, |chat, cx| {
        let top = spaces[0].id.clone();
        let event = RoomEvent::Spaces(spaces);
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        chat.select_space(Some(top), cx);
    });
    let rows = |cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            app.sidebar_rows(cx)
                .into_iter()
                .map(|row| match row {
                    SidebarRow::Space { name, within, .. } => within
                        .into_iter()
                        .chain([name])
                        .collect::<Vec<_>>()
                        .join("/"),
                    SidebarRow::Section { label, .. } => label,
                    SidebarRow::Folder { id, .. } => format!("folder {id}"),
                    SidebarRow::Conversation(id) => id.0,
                })
                .collect::<Vec<_>>()
        })
    };
    // Each room is under the innermost space that holds it, and one without
    // rooms has its heading too. A space of
    // another tree has no heading here.
    assert_eq!(
        rows(&mut cx),
        [
            "inner",
            "!b:example.org",
            "inner/deep",
            "!a:example.org",
            "other"
        ]
    );
    draw(&mut cx);
    room_commands(&rx);
    let heading = shown(&mut cx, "section-!deep:example.org").expect("a heading");
    cx.simulate_click(heading.center(), gpui::Modifiers::none());
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::ListSpaceRooms { space, .. }] if *space == deep.id
    ));
    // Only the headings over what matches stay while something is typed.
    app.update_in(&mut cx, |app, window, cx| {
        let filter = app.fields.list_filter.clone();
        filter.update(cx, |s, cx| s.set_value("!a:", window, cx));
    });
    assert_eq!(rows(&mut cx), ["inner/deep", "!a:example.org"]);
}

#[gpui::test]
fn a_space_three_levels_down_opens_as_a_space(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let nested = |name: &str, level, rooms: &[&str]| Space {
        id: ConversationId(format!("!{name}:example.org")),
        name: name.into(),
        level,
        ..own_space(rooms)
    };
    let top = nested("top", 0, &["!inner:example.org"]);
    let below = ["!inner:example.org", "!deep:example.org", "!a:example.org"];
    let inner = nested("inner", 1, &below);
    let deep = nested("deep", 2, &["!deep:example.org", "!a:example.org"]);
    chat.update(&mut cx, |chat, cx| {
        let event = RoomEvent::Spaces(vec![top, inner, deep.clone()]);
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        chat.select_space(Some(deep.id.clone()), cx);
    });
    room_commands(&rx);
    app.update_in(&mut cx, |app, window, cx| {
        // The sidebar shows the space at the top that it is in: its room is
        // there, once, and the room outside it is not.
        let shown = app.shown_conversations(cx);
        assert_eq!(shown, [ConversationId("!a:example.org".into())]);
        app.open_known(deep.id.clone(), window, cx);
        let chat = app.chat.read(cx);
        assert_eq!(chat.pages.space_rooms.as_ref().unwrap().space, deep.id);
        assert_eq!(chat.active_conversation, None);
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::ListSpaceRooms { space, .. }] if *space == deep.id
    ));
    draw(&mut cx);
}

#[gpui::test]
fn only_changed_room_settings_are_saved(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    let event = |cx: &mut VisualTestContext, event: RoomEvent| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        });
        draw(cx);
    };
    let field = |name: &str, input: SettingsInput| SettingsField {
        name: name.into(),
        label: name.into(),
        help: Some("What it does".into()),
        input,
    };
    let form = SettingsForm {
        instructions: Some("Set the room up".into()),
        fields: vec![
            field("heading", SettingsInput::Note),
            field("listed", SettingsInput::Switch(true)),
            field("invite", SettingsInput::Level(0)),
            field("admins", SettingsInput::Lines(vec!["ana".into()])),
        ],
    };
    chat.update(&mut cx, |chat, cx| chat.open_room_form(cx));
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::FetchSettingsForm(asked)] if *asked == room
    ));
    event(
        &mut cx,
        RoomEvent::SettingsForm {
            conversation: room.clone(),
            result: Ok(form),
        },
    );
    app.update_in(&mut cx, |app, window, cx| {
        app.set_room_test_text(2, "25", window, cx);
        app.save_room_form(cx);
    });
    let sent = room_commands(&rx);
    let [RoomCommand::SaveSettingsForm { changes, .. }] = &sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!(changes[..], [("invite".to_owned(), vec!["25".to_owned()])]);

    // Refused, they stay to be corrected; taken, the dialog goes.
    let saved = |result: Result<(), String>| RoomEvent::SettingsSaved {
        conversation: room.clone(),
        result,
    };
    event(&mut cx, saved(Err("Too long".into())));
    app.update(&mut cx, |app, cx| app.save_room_form(cx));
    assert_eq!(room_commands(&rx).len(), 1);
    event(&mut cx, saved(Ok(())));
    assert!(chat.read_with(&cx, |chat, _| chat.pages.room_form.is_none()));
    assert!(app.read_with(&cx, |app, _| app.rooms.form.is_none()));
}

#[gpui::test]
fn levels_are_set_up_to_ones_own(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    let ana = "@ana:example.org";
    let event = |cx: &mut VisualTestContext, event: RoomEvent| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
        });
        draw(cx);
    };
    // The room's levels: what the user may not change has no field.
    let field = |name: &str, input: SettingsInput| SettingsField {
        name: name.into(),
        label: name.into(),
        help: None,
        input,
    };
    let form = |fields| RoomEvent::SettingsForm {
        conversation: room.clone(),
        result: Ok(SettingsForm {
            instructions: None,
            fields,
        }),
    };
    chat.update(&mut cx, |chat, cx| chat.open_room_form(cx));
    event(
        &mut cx,
        form(vec![
            field("ban", SettingsInput::Fixed("100".into())),
            field("kick", SettingsInput::Level(50)),
            field("invite", SettingsInput::Level(0)),
        ]),
    );
    room_commands(&rx);
    app.update_in(&mut cx, |app, window, cx| {
        app.set_room_test_text(1, " 50 ", window, cx);
        app.set_room_test_text(2, "25", window, cx);
        app.save_room_form(cx);
    });
    let sent = room_commands(&rx);
    let [RoomCommand::SaveSettingsForm { changes, .. }] = &sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!(changes[..], [("invite".to_owned(), vec!["25".to_owned()])]);
    chat.update(&mut cx, |chat, cx| chat.close_room_form(cx));

    // A member's own level.
    event(
        &mut cx,
        RoomEvent::Details(Box::new(caelum_core::ConversationDetails {
            conversation: room.clone(),
            topic: None,
            formatted_topic: None,
            can_rename: true,
            can_set_topic: true,
            can_set_avatar: true,
            can_invite: true,
            can_configure: true,
            room: Some(caelum_core::RoomSettings {
                own_power: 50,
                change_power: 50,
                ..Default::default()
            }),
            ..Default::default()
        })),
    );
    let mut type_level = |level: &'static str| {
        app.update_in(&mut cx, |app, window, cx| {
            app.open.confirm = Some(rooms::Confirm::SetLevel { user: ana.into() });
            app.rooms
                .level
                .update(cx, |input, cx| input.set_value(level, window, cx));
            app.set_member_level(cx);
            app.open.confirm.is_none()
        })
    };
    for wrong in ["", "some", "51"] {
        assert!(!type_level(wrong), "{wrong}");
    }
    assert!(type_level("30"));
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::SetPowerLevel { user, level: 30, .. }] if user == ana
    ));
}

/// Staying connected is asked about once, and only where nothing else wakes
/// the app.
#[gpui::test]
fn staying_connected_is_asked_once(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let state = std::sync::Arc::new(std::sync::Mutex::new(crate::BackgroundState::default()));
    let (read, write) = (state.clone(), state.clone());
    let hooks = PlatformHooks {
        background: Some(crate::BackgroundHooks {
            state: std::sync::Arc::new(move || read.lock().unwrap().clone()),
            set: std::sync::Arc::new(move |on| {
                let mut state = write.lock().unwrap();
                state.stay_connected = on;
                state.decided = true;
            }),
            ask_unrestricted: std::sync::Arc::new(|| {}),
            ask_to_follow: std::sync::Arc::new(|| {}),
        }),
        ..Default::default()
    };
    let window = cx.add_window(|window, cx| {
        let app = cx.new(|cx| CaelumApp::new(chat.clone(), hooks.clone(), window, cx));
        gpui_base::Root::new(app, window, cx)
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    chat.update(&mut cx, |chat, cx| {
        chat.add_demo_account(Protocol::Matrix, "@me:example.org", Vec::new(), cx);
    });
    draw(&mut cx);
    let asks = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            chat.background
                .as_ref()
                .is_some_and(crate::app::sidebar::asks_to_stay_connected)
        })
    };
    assert!(asks(&cx));
    // A push service on the device wakes the app instead.
    state.lock().unwrap().push = true;
    cx.update(|_, cx| hooks.update_background(&chat, cx));
    assert!(!asks(&cx));
    state.lock().unwrap().push = false;
    cx.update(|_, cx| hooks.stay_connected(false, &chat, cx));
    draw(&mut cx);
    assert!(!asks(&cx), "the user said no");
}

/// Deleting someone else's message asks for a reason, which may be left out.
#[gpui::test]
fn a_moderator_says_why_a_message_is_deleted(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    app.update(&mut cx, |app, cx| app.open_conversation(room.clone(), cx));
    let spam = Message::text("m1", "@bo:example.org", "Cheap watches!", 1);
    let events: [BackendEvent; 2] = [
        TimelineEvent::MessagesUpserted {
            conversation: room.clone(),
            messages: vec![spam.clone()],
        }
        .into(),
        RoomEvent::Details(Box::new(caelum_core::ConversationDetails {
            conversation: room.clone(),
            room: Some(caelum_core::RoomSettings {
                own_power: 50,
                redact_power: Some(50),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .into(),
    ];
    chat.update(&mut cx, |chat, cx| {
        for event in events {
            chat.apply_test_event(id.clone(), event, cx);
        }
    });
    draw(&mut cx);
    app.update(&mut cx, |app, cx| {
        app.open_message_menu("m1".into(), gpui::Point::default(), cx)
    });
    assert!(menu_labels(&app, &mut cx).contains(&"Delete…".to_owned()));
    app.update(&mut cx, |app, cx| app.close_message_menu(cx));
    for (typed, sent) in [("  off topic ", Some("off topic")), (" ", None)] {
        app.update_in(&mut cx, |app, window, cx| {
            app.start_deleting(&spam, window, cx);
            app.rooms
                .why_reason
                .update(cx, |s, cx| s.set_value(typed, window, cx));
        });
        draw(&mut cx);
        while rx.try_recv().is_ok() {}
        app.update_in(&mut cx, |app, window, cx| {
            assert_eq!(app.back_target(cx), Some(BackTarget::Why));
            app.submit_why(window, cx);
            assert!(app.rooms.why.is_none());
        });
        assert!(matches!(
            rx.try_recv(),
            Ok(BackendCommand::Message(MessageCommand::DeleteMessage {
                conversation, message_id, reason,
            })) if conversation == room && message_id == "m1" && reason.as_deref() == sent
        ));
    }
}

/// A poll goes on as a poll, and a sticker as a sticker.
#[gpui::test]
fn stickers_and_polls_are_forwarded(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let mut sticker = Message::text("sticker", "@ana:example.net", "", 1);
    sticker.attachment = Some(Attachment {
        kind: AttachmentKind::Image,
        name: "A wave".into(),
        sticker: true,
        ..Default::default()
    });
    let mut poll = Message::text("poll", "@ana:example.net", "Lunch?", 2);
    poll.poll = Some(caelum_core::Poll {
        question: "Lunch?".into(),
        answers: Vec::new(),
        max_selections: 1,
        disclosed: true,
        ended: false,
        voters: 0,
    });
    let room = Conversation::new("!ana:example.net", "Ana", ConversationKind::Direct);
    let conversation = room.id.clone();
    let events = [
        BackendEvent::Room(RoomEvent::ConversationUpserted(room)),
        BackendEvent::Timeline(TimelineEvent::MessagesUpserted {
            conversation: conversation.clone(),
            messages: vec![sticker, poll],
        }),
    ];
    app.update(&mut cx, |app, cx| app.open_conversation(conversation, cx));
    chat.update(&mut cx, |chat, cx| {
        for event in events {
            chat.apply_test_event(id.clone(), event, cx);
        }
    });
    draw(&mut cx);
    for id in ["sticker", "poll"] {
        app.update(&mut cx, |app, cx| {
            app.open_message_menu(id.into(), gpui::Point::default(), cx)
        });
        assert!(
            menu_labels(&app, &mut cx).contains(&"Forward".to_owned()),
            "{id}"
        );
        app.update(&mut cx, |app, cx| app.close_message_menu(cx));
    }
}

/// Lines stay short enough to read, however wide the window is.
#[gpui::test]
fn a_long_message_does_not_fill_a_wide_window(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(2000.), gpui::px(800.)));
    let long = "a few words ".repeat(100);
    let reset = TimelineEvent::TimelineReset {
        conversation: ConversationId("!a:example.org".into()),
        messages: vec![Message::text("m1", "@bo:example.org", &long, 1)],
    };
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id, reset.into(), cx)
    });
    draw(&mut cx);
    let widest = gpui::px(super::message::LINE);
    let text = cx.debug_bounds("msg-text-m1").unwrap();
    assert!(text.size.width <= widest);
    assert!(text.size.width > widest * 0.9);
    let row = cx.debug_bounds("msg-content-m1").unwrap();
    assert!(row.size.width > widest);
}

/// The menu lists who reacted, and leads back to what can be done.
#[gpui::test]
fn the_menu_says_who_reacted(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let person = |name: &str| caelum_core::Reader {
        id: format!("@{}:example.org", name.to_lowercase()),
        name: name.into(),
        avatar: None,
    };
    let mut message = Message::text("m1", "@bo:example.org", "hello", 1);
    let show = |message: &Message, cx: &mut VisualTestContext| {
        let reset = TimelineEvent::TimelineReset {
            conversation: ConversationId("!a:example.org".into()),
            messages: vec![message.clone()],
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), reset.into(), cx)
        });
        cx.run_until_parked();
        app.update(cx, |app, cx| {
            app.open_message_menu("m1".into(), gpui::Point::default(), cx)
        });
        draw(cx);
    };
    show(&message, &mut cx);
    let who = "Who reacted".to_owned();
    assert!(!menu_labels(&app, &mut cx).contains(&who));

    message.reactions = vec![caelum_core::Reaction {
        key: "🎉".into(),
        own: true,
        others: vec![person("Bo"), person("Cy")],
    }];
    show(&message, &mut cx);
    app.read_with(&cx, |app, cx| {
        let names = app.names_of_reacted(&message.reactions[0], cx);
        assert_eq!(names, ["You", "Bo", "Cy"]);
    });
    assert!(menu_labels(&app, &mut cx).contains(&who));
    let choose = |label: &str, cx: &mut VisualTestContext| {
        let items = app.update(cx, |app, cx| app.message_menu(cx));
        let chosen = items.into_iter().find_map(|item| match item {
            crate::widgets::MenuItem::Action {
                label: l, on_click, ..
            } if l == label => Some(on_click),
            _ => None,
        });
        let chosen = chosen.expect("the choice");
        cx.update(|window, cx| chosen(window, cx));
        draw(cx);
    };
    choose("Who reacted", &mut cx);
    assert_eq!(menu_labels(&app, &mut cx), ["Back"]);
    app.update(&mut cx, |app, cx| {
        let rows = app.message_menu(cx).into_iter();
        let people = rows.filter(|r| matches!(r, crate::widgets::MenuItem::Element(_)));
        assert_eq!(people.count(), 3);
    });
    choose("Back", &mut cx);
    assert!(menu_labels(&app, &mut cx).contains(&who));
}

/// Another language shows at once, and the next start keeps it.
#[gpui::test]
fn the_app_speaks_another_language(cx: &mut TestAppContext) {
    use crate::i18n::{Language, language, set_language};
    let (mut cx, app, _chat, _rx, dir, _id) = chat_fixture(cx);
    let kind = |app: &CaelumApp, cx: &gpui::App| {
        let room = &app.chat.read(cx).active().unwrap().conversations.items()[0];
        super::row_menu::leave_label(room)
    };
    assert_eq!(app.read_with(&cx, |app, cx| kind(app, cx)), "Leave A…");
    press(&mut cx, "open-settings");
    press(&mut cx, "settings-page-Appearance");
    press(&mut cx, "settings-language");
    press(&mut cx, "language-de");
    assert_eq!(app.read_with(&cx, |app, cx| kind(app, cx)), "A verlassen …");
    assert!(shown(&mut cx, "settings-page-Profil").is_some());
    set_language(Language::En);
    let storage = Storage::new(dir.path(), false).unwrap();
    let _again = cx.new(|cx| ChatState::new(storage, cx));
    assert_eq!(language(), Language::De);
}

/// The button in the settings leads to the languages, and Back to the button.
#[gpui::test]
fn the_languages_are_one_step_inside_the_settings(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    for width in [1200., 390.] {
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(800.)));
        if width < 1000. {
            app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
        }
        press(&mut cx, "open-settings");
        press(&mut cx, "settings-page-Appearance");
        assert!(shown(&mut cx, "language-en").is_none());
        press(&mut cx, "settings-language");
        assert!(shown(&mut cx, "language-en").is_some());
        assert!(shown(&mut cx, "settings-language").is_none());
        press(&mut cx, "settings-back");
        assert!(shown(&mut cx, "settings-language").is_some());
        // The system's Back does the same.
        press(&mut cx, "settings-language");
        app.update_in(&mut cx, |app, window, cx| app.system_back(window, cx));
        draw(&mut cx);
        assert!(shown(&mut cx, "settings-language").is_some());
        app.update(&mut cx, |app, cx| {
            app.settings.update(cx, |panel, cx| panel.close(cx))
        });
        draw(&mut cx);
    }
}

/// The menu offers to translate a message. The translation is under it until
/// it is hidden, or the message says something else.
#[gpui::test]
fn a_translation_shows_under_its_message(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let mut message = Message::text("m1", "@ana:example.net", "Bis morgen", 1);
    let room = ConversationId("!a:example.org".into());
    app.update(&mut cx, |app, cx| app.open_conversation(room.clone(), cx));
    let send = |message: &Message, cx: &mut VisualTestContext| {
        let event = TimelineEvent::MessagesUpserted {
            conversation: room.clone(),
            messages: vec![message.clone()],
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), event.into(), cx)
        });
        draw(cx);
    };
    send(&message, &mut cx);
    app.update(&mut cx, |app, cx| {
        app.open_message_menu("m1".into(), gpui::Point::default(), cx)
    });
    assert!(menu_labels(&app, &mut cx).contains(&"Translate".to_owned()));
    app.update(&mut cx, |app, cx| {
        app.close_message_menu(cx);
        app.show_translation("m1", "Bis morgen", "See you tomorrow");
        cx.notify();
    });
    draw(&mut cx);
    assert!(shown(&mut cx, "translation").is_some());
    message.body = "Bis übermorgen".into();
    send(&message, &mut cx);
    assert!(shown(&mut cx, "translation").is_none());
    app.update(&mut cx, |app, cx| {
        app.show_translation("m1", "Bis übermorgen", "See you the day after");
        cx.notify();
    });
    draw(&mut cx);
    press(&mut cx, "dismiss-translation");
    assert!(shown(&mut cx, "translation").is_none());
}

/// The labels of the open message menu.
fn menu_labels(app: &Entity<CaelumApp>, cx: &mut VisualTestContext) -> Vec<String> {
    app.update(cx, |app, cx| labels(app.message_menu(cx)))
}

/// Picks the item of a menu that is called `label`.
fn pick(items: Vec<crate::widgets::MenuItem>, label: &str, cx: &mut VisualTestContext) {
    let action = items.into_iter().find_map(|item| match item {
        crate::widgets::MenuItem::Action {
            label: called,
            on_click,
            ..
        } if called == label => Some(on_click),
        _ => None,
    });
    let action = action.unwrap_or_else(|| panic!("no {label}"));
    cx.update(|window, cx| action(window, cx));
    draw(cx);
}

fn labels(items: Vec<crate::widgets::MenuItem>) -> Vec<String> {
    items
        .into_iter()
        .filter_map(|item| match item {
            crate::widgets::MenuItem::Action { label, .. } => Some(label.to_string()),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn a_message_that_failed_says_why_and_can_be_sent_again(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let room = Conversation::new("!room:example.org", "Room", ConversationKind::Group);
    let conversation = room.id.clone();
    let mut message = Message::text("m1", "@me:example.org", "hello", 1);
    message.own = true;
    message.state = MessageState::Failed;
    message.failure = Some("Verify this device first.".into());
    let (account, rx) = chat.update(&mut cx, |chat, cx| {
        let upserted = BackendEvent::Room(RoomEvent::ConversationUpserted(room));
        chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![upserted], cx)
    });
    let shows = |message: &Message, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(
                account.clone(),
                BackendEvent::Timeline(TimelineEvent::MessagesUpserted {
                    conversation: conversation.clone(),
                    messages: vec![message.clone()],
                }),
                cx,
            )
        });
        draw(cx);
        app.update(cx, |app, cx| {
            app.open_message_menu("m1".into(), gpui::Point::default(), cx)
        });
        draw(cx);
        // What it says stands above what can be done.
        app.update(cx, |app, cx| {
            let items = app.message_menu(cx);
            matches!(items.first(), Some(crate::widgets::MenuItem::Element(_)))
                && !matches!(items.get(1), Some(crate::widgets::MenuItem::Separator))
        })
    };
    chat.update(&mut cx, |chat, cx| chat.select_account(account.clone(), cx));
    app.update(&mut cx, |app, cx| {
        app.open_conversation(conversation.clone(), cx)
    });
    assert!(shows(&message, &mut cx));
    assert!(menu_labels(&app, &mut cx).contains(&"Try again".to_owned()));
    app.update(&mut cx, |app, cx| app.close_message_menu(cx));
    // It is beside the message too.
    press(&mut cx, "send-again-m1");
    assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|c| matches!(
        c,
        BackendCommand::Message(MessageCommand::ResendMessage { message_id, .. })
            if message_id == "m1"
    )));

    message.state = MessageState::Sent;
    message.failure = None;
    message.doubt = Some(caelum_core::Doubt::UnverifiedDevice);
    shows(&message, &mut cx);
    assert!(!menu_labels(&app, &mut cx).contains(&"Try again".to_owned()));
}

#[gpui::test]
fn the_call_button_offers_what_works_there(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let modern = ["Voice call", "Video call"];
    let all = [
        "Voice call",
        "Video call",
        "Legacy voice call",
        "Legacy video call",
    ];
    use ConversationKind::{Direct, Group};
    for (address, id, kind, offered) in [
        ("@ann:example.org", "!bob:example.org", Direct, &all[..]),
        ("@cat:example.org", "!all:example.org", Group, &modern),
    ] {
        let with = Conversation::new(id, "Bob", kind);
        let open = with.id.clone();
        let upserted = BackendEvent::Room(RoomEvent::ConversationUpserted(with));
        chat.update(&mut cx, |chat, cx| {
            let (account, _) =
                chat.add_offline_account(Protocol::Matrix, address, vec![upserted], cx);
            chat.select_account(account, cx);
        });
        app.update(&mut cx, |app, cx| {
            app.open_conversation(open, cx);
            assert_eq!(labels(app.call_menu(cx)), offered);
        });
    }

    // Who may address everyone in a group at once may also ring them all.
    let mut details = changeable_room();
    details.conversation = ConversationId("!all:example.org".into());
    details.room = Some(caelum_core::RoomSettings {
        can_notify_all: true,
        ..Default::default()
    });
    chat.update(&mut cx, |chat, cx| {
        let group = &details.conversation;
        let account = (chat.accounts.iter()).find(|a| a.conversations.get(group).is_some());
        let account = account.expect("the account").id.clone();
        let event = BackendEvent::Room(RoomEvent::Details(Box::new(details.clone())));
        chat.apply(account.clone(), event, cx);
        chat.select_account(account, cx);
    });
    app.update(&mut cx, |app, cx| {
        app.open_conversation(details.conversation.clone(), cx);
        let ring = ["Voice call, ring everyone", "Video call, ring everyone"];
        assert_eq!(labels(app.call_menu(cx)), [modern, ring].concat());
    });
}

#[gpui::test]
fn a_rooms_pack_gets_a_picture_and_a_use(cx: &mut TestAppContext) {
    use caelum_core::{ImagePack, PackImage, PackUsage};
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(900.)));
    let picture = dir.path().join("cats.png");
    let picked = picture.clone();
    let pick: crate::FilePicker = std::sync::Arc::new(move |several| {
        assert!(!several);
        let (tx, rx) = async_channel::bounded(1);
        let _ = tx.try_send(Ok(vec![picked.clone()]));
        rx
    });
    app.update(&mut cx, |app, _| app.hooks.pick_file = Some(pick));
    let list = |cx: &mut VisualTestContext, own_avatar: bool, usage| {
        let pack = ImagePack {
            id: "p".into(),
            name: "Cats".into(),
            avatar: own_avatar.then(|| "mxc://example.org/cats".to_owned()),
            own_avatar,
            usage,
            images: vec![PackImage {
                shortcode: "wave".into(),
                body: "wave".into(),
                key: "mxc://example.org/wave".into(),
                emoticon: true,
                sticker: true,
            }],
            can_edit: true,
            everywhere: false,
        };
        let event = BackendEvent::Media(MediaEvent::ImagePacks {
            conversation: ConversationId("!a:example.org".into()),
            packs: vec![pack],
            can_create: true,
        });
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.toggle_emoji(super::emoji::EmojiTarget::Composer, window, cx)
    });
    list(&mut cx, false, PackUsage::Both);
    app.update_in(&mut cx, |app, window, cx| {
        let packs = app.picker.packs.clone();
        app.edit_pack(packs.first(), window, cx);
    });
    draw(&mut cx);
    let press = |cx: &mut VisualTestContext, button: &'static str| {
        let at = cx.debug_bounds(button).expect(button).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        draw(cx);
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|command| match command {
                BackendCommand::Media(MediaCommand::ChangePack { change, .. }) => Some(change),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    // The picture it shows is the room's, which is not to remove.
    assert!(cx.debug_bounds("pack-avatar-remove").is_none());
    assert_eq!(
        press(&mut cx, "pack-avatar"),
        [PackChange::SetAvatar(Some(picture))]
    );
    // It is for both now.
    assert_eq!(press(&mut cx, "pack-usage-0"), []);
    assert_eq!(
        press(&mut cx, "pack-usage-2"),
        [PackChange::SetUsage(PackUsage::Stickers)]
    );
    list(&mut cx, true, PackUsage::Stickers);
    assert_eq!(
        press(&mut cx, "pack-avatar-remove"),
        [PackChange::SetAvatar(None)]
    );
}

#[gpui::test]
fn sticker_packs_are_changed_sent_and_removed(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let packs = |cx: &mut VisualTestContext, packs: Vec<caelum_core::ImagePack>| {
        let event = BackendEvent::Media(MediaEvent::ImagePacks {
            conversation: ConversationId("!a:example.org".into()),
            packs,
            can_create: true,
        });
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let pack = caelum_core::ImagePack {
        id: "p1".into(),
        name: "Cats".into(),
        avatar: None,
        own_avatar: false,
        usage: caelum_core::PackUsage::Stickers,
        images: vec![caelum_core::PackImage {
            shortcode: "hello".into(),
            body: "👋".into(),
            key: "mxc://example.org/hello".into(),
            emoticon: false,
            sticker: true,
        }],
        can_edit: true,
        everywhere: false,
    };
    packs(&mut cx, vec![pack.clone()]);
    app.update_in(&mut cx, |app, window, cx| {
        app.toggle_emoji(super::emoji::EmojiTarget::Composer, window, cx);
        app.toggle_stickers(window, cx);
        assert_eq!(app.picker.rows.len(), 2);
        let packs = app.picker.packs.clone();
        app.edit_pack(packs.first(), window, cx);
    });
    draw(&mut cx);
    // The editor stays with the pack as its name changes.
    let renamed = caelum_core::ImagePack {
        name: "Dogs".into(),
        ..pack
    };
    packs(&mut cx, vec![renamed]);
    app.update_in(&mut cx, |app, window, cx| {
        let editor = app.picker.editor.as_ref().expect("still open");
        assert_eq!(editor.pack.as_deref(), Some("p1"));
        app.start_renaming_picture("hello".into(), window, cx);
        let editor = app.picker.editor.as_ref().unwrap();
        let (_, field) = editor.renaming.clone().unwrap();
        field.update(cx, |field, cx| field.set_value("wave", window, cx));
    });
    draw(&mut cx);
    app.update(&mut cx, |app, cx| app.rename_picture(cx));
    draw(&mut cx);
    chat.update(&mut cx, |chat, _| {
        chat.send_sticker("p1".into(), "hello".into(), None);
    });
    let sent: Vec<BackendCommand> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert!(sent.iter().any(|c| matches!(
        c,
        BackendCommand::Message(MessageCommand::SendSticker { pack, .. }) if pack == "p1"
    )));
    assert!(sent.iter().any(|c| matches!(
        c,
        BackendCommand::Media(MediaCommand::ChangePack {
            pack,
            change: PackChange::RenamePicture { shortcode, to },
            ..
        }) if pack == "p1" && shortcode == "hello" && to == "wave"
    )));
    // Without packs the tab stays, to add some.
    packs(&mut cx, Vec::new());
    app.update(&mut cx, |app, _| {
        assert!(app.picker.stickers && app.picker.rows.is_empty());
        assert!(app.picker.editor.is_none(), "its pack is gone");
    });
    app.update_in(&mut cx, |app, window, cx| app.edit_pack(None, window, cx));
    draw(&mut cx);
}

#[gpui::test]
fn a_passphrase_locks_the_accounts_from_the_settings(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage.clone(), cx));
    let told = Rc::new(std::cell::Cell::new(0));
    let hooks = PlatformHooks {
        passphrase_changed: Some(Rc::new({
            let told = told.clone();
            move || told.set(told.get() + 1)
        })),
        ..Default::default()
    };
    let (account, _rx) = chat.update(cx, |chat, cx| {
        chat.add_offline_account(Protocol::Matrix, "@me:example.net", Vec::new(), cx)
    });
    let mut panel = None;
    let window = cx.add_window(|window, cx| {
        let settings = cx.new(|cx| crate::settings::SettingsPanel::new(chat, hooks, window, cx));
        panel = Some(settings.clone());
        gpui_base::Root::new(settings, window, cx)
    });
    let panel = panel.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.open(&account, window, cx)
    });
    draw(&mut cx);
    let mut set = |on: bool, fields: [&str; 3]| {
        panel.update_in(&mut cx, |panel, window, cx| {
            panel.try_passphrase(on, fields, window, cx)
        })
    };
    assert!(set(true, ["", "short", "short"]).is_err());
    assert!(set(true, ["", "long enough", "but different"]).is_err());
    assert!(!storage.has_passphrase() && told.get() == 0);
    assert!(set(true, ["", "long enough", "long enough"]).is_ok());
    assert!(storage.has_passphrase() && told.get() == 1);
    assert!(set(false, ["a wrong guess", "", ""]).is_err());
    assert!(storage.has_passphrase() && told.get() == 1);
    assert!(set(false, ["long enough", "", ""]).is_ok());
    assert!(!storage.has_passphrase() && told.get() == 2);
    draw(&mut cx);
}

#[gpui::test]
fn keywords_and_notification_defaults_are_set_from_the_settings(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let (account, rx) = chat.update(cx, |chat, cx| {
        let defaults = caelum_core::NotifyDefaults {
            direct: Some(caelum_core::NotifyLevel::All),
            groups: None,
            keywords: vec!["garden".into()],
            all_off: false,
            alerts: vec![(
                caelum_core::NotifyAbout::Mention,
                caelum_core::Alert {
                    on: true,
                    sound: true,
                    highlight: true,
                },
            )],
            people: vec![(
                "@ana:example.org".into(),
                caelum_core::NotifyLevel::Mentions,
            )],
            others: vec![caelum_core::NotifyRule {
                id: "override/no stickers".into(),
                name: "no stickers".into(),
                meaning: "Does not notify you".into(),
                on: true,
            }],
        };
        let defaults = BackendEvent::Account(caelum_core::AccountEvent::NotifyDefaults(defaults));
        chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![defaults], cx)
    });
    let mut panel = None;
    let window = cx.add_window(|window, cx| {
        let settings = cx.new(|cx| {
            crate::settings::SettingsPanel::new(chat.clone(), Default::default(), window, cx)
        });
        panel = Some(settings.clone());
        gpui_base::Root::new(settings, window, cx)
    });
    let panel = panel.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.open(&account, window, cx)
    });
    draw(&mut cx);
    let keywords = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|c| match c {
                BackendCommand::Account(caelum_core::AccountCommand::SetKeyword {
                    keyword,
                    on,
                }) => Some((keyword, on)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for typed in ["  ", " sea anemone "] {
        panel.update_in(&mut cx, |panel, window, cx| {
            panel.try_keyword(typed, window, cx)
        });
    }
    assert_eq!(keywords(), [("sea anemone".to_owned(), true)]);

    // The rules of people, and those that other apps made.
    use caelum_core::{AccountCommand, NotifyAbout, NotifyLevel};
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.try_person(" @bo:example.org ", window, cx);
    });
    press(&mut cx, "settings-page-Notifications");
    // On a phone the page is as high as the screen: all of it is in sight.
    cx.simulate_resize(gpui::size(gpui::px(500.), gpui::px(2000.)));
    let sent = || match rx.try_recv() {
        Ok(BackendCommand::Account(command)) => command,
        other => panic!("{other:?}"),
    };
    let person = |command| match command {
        AccountCommand::SetPersonLevel { user, level } => (user, level),
        other => panic!("{other:?}"),
    };
    let ana = "@ana:example.org".to_owned();
    assert_eq!(person(sent()), ("@bo:example.org".into(), NotifyLevel::All));
    press(&mut cx, "person-@ana:example.org-All");
    assert_eq!(person(sent()), (ana.clone(), NotifyLevel::All));
    press(&mut cx, "person-remove-@ana:example.org");
    assert_eq!(person(sent()), (ana, NotifyLevel::Default));
    press(&mut cx, "rule-override/no stickers");
    assert!(matches!(
        sent(),
        AccountCommand::ChangeRule { id, on: Some(false) } if id == "override/no stickers"
    ));
    press(&mut cx, "rule-remove-override/no stickers");
    assert!(matches!(
        sent(),
        AccountCommand::ChangeRule { on: None, .. }
    ));
    press(&mut cx, "alert-Mention-Notify");
    assert!(matches!(
        sent(),
        AccountCommand::SetAlert { about: NotifyAbout::Mention, alert } if !alert.on && alert.sound
    ));
}

#[gpui::test]
fn an_address_is_linked_from_the_settings(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent, AddressKind, AddressStep, LinkedAddress};
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let (account, rx) = chat.update(cx, |chat, cx| {
        let page = BackendEvent::Account(AccountEvent::AccountPage(None));
        chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![page], cx)
    });
    let mut panel = None;
    let window = cx.add_window(|window, cx| {
        let settings = cx.new(|cx| {
            crate::settings::SettingsPanel::new(chat.clone(), Default::default(), window, cx)
        });
        panel = Some(settings.clone());
        gpui_base::Root::new(settings, window, cx)
    });
    let panel = panel.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.open(&account, window, cx)
    });
    let sent = || std::iter::from_fn(|| rx.try_recv().ok()).collect::<Vec<_>>();
    assert!(
        sent()
            .iter()
            .any(|c| matches!(c, BackendCommand::Account(AccountCommand::ListAddresses)))
    );
    let enter = |cx: &mut VisualTestContext, typed: &str| {
        panel.update_in(cx, |panel, window, cx| panel.try_address(typed, window, cx));
        draw(cx);
    };
    enter(&mut cx, "0301234567");
    assert!(sent().is_empty());
    let linking = |cx: &mut VisualTestContext| {
        chat.update(cx, |chat, _| {
            chat.account(&account).unwrap().login.linking.clone()
        })
    };
    assert!(linking(&mut cx).error().is_some());
    enter(&mut cx, "me@example.org");
    let mail = LinkedAddress {
        kind: AddressKind::Email,
        address: "me@example.org".into(),
    };
    assert!(matches!(
        &sent()[..],
        [BackendCommand::Account(AccountCommand::AddAddress(a))] if *a == mail
    ));
    assert!(linking(&mut cx).is_working());
    for (event, done) in [
        (
            AccountEvent::AddressStep(AddressStep::Confirm {
                address: mail.clone(),
                code: false,
            }),
            false,
        ),
        (
            AccountEvent::AddressStep(AddressStep::Failed("Not yet.".into())),
            false,
        ),
        (AccountEvent::Addresses(Ok(vec![mail.clone()])), false),
        (AccountEvent::AddressStep(AddressStep::Done), true),
    ] {
        chat.update(&mut cx, |chat, cx| {
            chat.apply_test_event(account.clone(), BackendEvent::Account(event), cx)
        });
        draw(&mut cx);
        assert_eq!(linking(&mut cx) == crate::state::Linking::default(), done);
    }
}

#[gpui::test]
fn an_open_thread_is_followed_where_the_server_can(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_thread("$one".into(), window, cx)
    });
    let followed = |chat: &ChatState| chat.thread.as_ref().unwrap().followed;
    assert_eq!(chat.update(&mut cx, |chat, _| followed(chat)), None);
    for (root, now) in [("$one", Some(true)), ("$other", Some(true))] {
        chat.update(&mut cx, |chat, cx| {
            chat.apply_test_event(
                id.clone(),
                BackendEvent::Timeline(TimelineEvent::ThreadFollowed {
                    conversation: ConversationId("!a:example.org".into()),
                    root: root.into(),
                    followed: root == "$one",
                }),
                cx,
            );
            assert_eq!(followed(chat), now);
        });
        draw(&mut cx);
    }
    chat.update(&mut cx, |chat, _| chat.follow_thread(false));
    assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|c| matches!(
        c,
        BackendCommand::Thread(ThreadCommand::FollowThread { root, follow: false, .. })
            if root == "$one"
    )));
}

#[gpui::test]
fn message_keys_are_saved_under_a_passphrase_typed_twice(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    // As on Android, files are written aside and then moved.
    let moved = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let hooks = PlatformHooks {
        save_download: Some(std::sync::Arc::new({
            let moved = moved.clone();
            move |path: &std::path::Path, name: &str| {
                moved
                    .lock()
                    .unwrap()
                    .push((path.to_owned(), name.to_owned()));
                Ok("Downloads".to_owned())
            }
        })),
        ..Default::default()
    };
    let (account, rx) = chat.update(cx, |chat, cx| {
        let status = BackendEvent::Encryption(caelum_core::EncryptionEvent::Encryption(
            caelum_core::EncryptionStatus {
                device: caelum_core::DeviceTrust::Verified,
                recovery: caelum_core::RecoveryStatus::Enabled,
            },
        ));
        chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![status], cx)
    });
    let mut panel = None;
    let window = cx.add_window(|window, cx| {
        let settings =
            cx.new(|cx| crate::settings::SettingsPanel::new(chat.clone(), hooks, window, cx));
        panel = Some(settings.clone());
        gpui_base::Root::new(settings, window, cx)
    });
    let panel = panel.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.open(&account, window, cx)
    });
    let exports = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|c| match c {
                BackendCommand::Encryption(caelum_core::EncryptionCommand::ExportKeys {
                    path,
                    passphrase,
                }) => Some((path, passphrase)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let try_export = |cx: &mut VisualTestContext, first: &str, again: &str| {
        panel.update_in(cx, |panel, window, cx| {
            panel.try_export(first, again, window, cx)
        });
        draw(cx);
    };
    try_export(&mut cx, "long enough", "but different");
    try_export(&mut cx, "short", "short");
    assert!(exports().is_empty());
    try_export(&mut cx, "long enough", "long enough");
    let [(path, passphrase)] = &exports()[..] else {
        panic!("one export")
    };
    assert_eq!(passphrase, "long enough");
    chat.update(&mut cx, |chat, cx| {
        let done = caelum_core::EncryptionEvent::KeysExported(Ok(path.clone()));
        chat.apply_test_event(account.clone(), BackendEvent::Encryption(done), cx)
    });
    draw(&mut cx);
    assert_eq!(
        *moved.lock().unwrap(),
        [(path.clone(), "anemo-keys.txt".to_owned())]
    );
}

/// Keeping messages readable that come while the user is signed out takes the
/// recovery key, and says so until it is on.
#[gpui::test]
fn messages_from_while_signed_out_are_kept_with_the_recovery_key(cx: &mut TestAppContext) {
    use crate::state::WhileAway;
    use caelum_core::{EncryptionCommand, EncryptionEvent, KeysWhileAway};

    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let (account, rx) = chat.update(cx, |chat, cx| {
        chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![], cx)
    });
    let mut panel = None;
    let window = cx.add_window(|window, cx| {
        let hooks = PlatformHooks::default();
        let settings =
            cx.new(|cx| crate::settings::SettingsPanel::new(chat.clone(), hooks, window, cx));
        panel = Some(settings.clone());
        gpui_base::Root::new(settings, window, cx)
    });
    let panel = panel.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.open(&account, window, cx);
        panel.demo_page("Sessions", cx);
    });
    let now = |cx: &mut VisualTestContext| {
        draw(cx);
        chat.read_with(cx, |chat, _| {
            chat.account(&account).unwrap().crypto.while_away.clone()
        })
    };
    let hear = |cx: &mut VisualTestContext, state| {
        chat.update(cx, |chat, cx| {
            let event = EncryptionEvent::KeysWhileAway(state);
            chat.apply_test_event(account.clone(), BackendEvent::Encryption(event), cx);
        });
    };
    let try_key = |cx: &mut VisualTestContext, key: &str| {
        panel.update_in(cx, |panel, window, cx| {
            panel.try_keeping_messages(key, window, cx)
        });
        std::iter::from_fn(|| rx.try_recv().ok()).find_map(|c| match c {
            BackendCommand::Encryption(EncryptionCommand::TakeKeysWhileAway { recovery_key }) => {
                Some(recovery_key)
            }
            _ => None,
        })
    };
    // Not where the server has nothing for it.
    assert_eq!(now(&mut cx), None);
    assert_eq!(try_key(&mut cx, "EsTx"), None);

    let off = WhileAway::default();
    hear(&mut cx, KeysWhileAway::Off);
    assert_eq!(now(&mut cx), Some(off.clone()));
    assert_eq!(try_key(&mut cx, "  "), None);
    assert_eq!(now(&mut cx), Some(off.clone()));
    assert_eq!(try_key(&mut cx, " EsTx ").as_deref(), Some("EsTx"));
    let busy = WhileAway {
        busy: true,
        ..off.clone()
    };
    assert_eq!(now(&mut cx), Some(busy.clone()));

    // Refused, and then not.
    hear(&mut cx, KeysWhileAway::Failed("Not correct.".into()));
    let failed = WhileAway {
        failed: Some("Not correct.".into()),
        ..off
    };
    assert_eq!(now(&mut cx), Some(failed));
    assert!(try_key(&mut cx, "EsTy").is_some());
    assert_eq!(now(&mut cx), Some(busy));
    hear(&mut cx, KeysWhileAway::On);
    let on = WhileAway {
        on: true,
        ..WhileAway::default()
    };
    assert_eq!(now(&mut cx), Some(on.clone()));

    // What goes wrong later leaves it on.
    hear(&mut cx, KeysWhileAway::Failed("No network.".into()));
    let failed = WhileAway {
        failed: Some("No network.".into()),
        ..on
    };
    assert_eq!(now(&mut cx), Some(failed));
}

/// How often each pane was drawn: the window, the list beside it, the
/// messages and the members.
fn drawn(app: &Entity<CaelumApp>, cx: &mut VisualTestContext) -> [usize; 4] {
    app.read_with(cx, |app, cx| {
        let panes = &app.panes;
        [
            &panes.window,
            &panes.wide_side,
            &panes.timeline,
            &panes.members,
        ]
        .map(|pane| pane.read(cx).drawn)
    })
}

/// A wide window on a room of `count` members, with one's picture each.
fn crowded_room(
    count: usize,
    chat: &Entity<ChatState>,
    id: &AccountId,
    cx: &mut VisualTestContext,
) {
    cx.simulate_resize(gpui::size(gpui::px(1400.), gpui::px(800.)));
    chat.update(cx, |chat, cx| {
        let members = (0..count)
            .map(|n| caelum_core::Member {
                avatar: Some(format!("mxc://example.org/{n}")),
                ..caelum_core::Member::new(format!("@m{n}:example.org"), format!("Member {n}"))
            })
            .collect();
        let event = BackendEvent::Room(RoomEvent::Members {
            conversation: ConversationId("!a:example.org".into()),
            members,
        });
        chat.apply_test_event(id.clone(), event, cx);
    });
    draw(cx);
}

#[gpui::test]
fn members_are_found_by_name_or_address(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let open = |cx: &mut VisualTestContext, room: &str| {
        let room = ConversationId(room.into());
        chat.update(cx, |chat, cx| chat.open_conversation(room, cx));
        draw(cx);
    };
    open(&mut cx, "!a:example.org");
    // A few can be seen at once.
    crowded_room(3, &chat, &id, &mut cx);
    assert!(shown(&mut cx, "member-filter").is_none());
    crowded_room(40, &chat, &id, &mut cx);
    assert!(shown(&mut cx, "member-filter").is_some());
    let look_for = |cx: &mut VisualTestContext, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let filter = app.fields.member_filter.clone();
            filter.update(cx, |s, cx| s.set_value(text, window, cx));
        });
        draw(cx);
    };
    look_for(&mut cx, "nobody");
    assert!(shown(&mut cx, "members-none").is_some());
    look_for(&mut cx, "MEMBER 39");
    assert!(shown(&mut cx, "members-none").is_none());
    // In the next conversation nobody is looked for.
    open(&mut cx, "!b:example.org");
    let looked_for = app.read_with(&cx, |app, cx| app.fields.member_filter.read(cx).value());
    assert_eq!(looked_for, "");
}

/// Lets the fades and slides that opening the room began come to rest, by
/// the test's clock and the system's.
fn settle(cx: &mut VisualTestContext) {
    std::thread::sleep(Duration::from_millis(400));
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    draw(cx);
    draw(cx);
}

/// Draws the next frame of what is animating.
fn frame(cx: &mut VisualTestContext) {
    std::thread::sleep(Duration::from_millis(5));
    cx.update(|window, cx| assert!(window.simulate_next_frame(cx) > 0));
    draw(cx);
}

#[gpui::test]
fn what_moves_by_itself_leaves_the_other_panes_alone(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    crowded_room(20, &chat, &id, &mut cx);
    // What holds the place of messages on their way moves as well.
    chat.update(&mut cx, |chat, cx| {
        let room = ConversationId("!a:example.org".into());
        let event = BackendEvent::Timeline(TimelineEvent::HistoryExhausted(room));
        chat.apply_test_event(id.clone(), event, cx);
    });
    settle(&mut cx);

    let before = drawn(&app, &mut cx);
    chat.update(&mut cx, |chat, cx| {
        let event = BackendEvent::Timeline(TimelineEvent::Typing {
            conversation: ConversationId("!a:example.org".into()),
            users: vec!["Ana".into()],
        });
        chat.apply_test_event(id.clone(), event, cx);
    });
    draw(&mut cx);
    let changed = drawn(&app, &mut cx);
    for (before, now) in before.iter().zip(changed) {
        assert!(now > *before, "a change draws every pane");
    }
    for _ in 0..3 {
        frame(&mut cx);
    }
    let after = drawn(&app, &mut cx);
    assert!(after[0] >= changed[0] + 3, "the dots move");
    assert_eq!(after[1..], changed[1..]);
}

#[gpui::test]
fn a_hovered_row_draws_only_its_pane(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    crowded_room(20, &chat, &id, &mut cx);
    settle(&mut cx);
    let before = drawn(&app, &mut cx);
    // Down the conversation list.
    for y in (100..260).step_by(10) {
        cx.simulate_mouse_move(
            gpui::point(gpui::px(200.), gpui::px(y as f32)),
            None,
            gpui::Modifiers::default(),
        );
        draw(&mut cx);
    }
    let after = drawn(&app, &mut cx);
    assert!(after[1] > before[1], "the row lights up");
    assert_eq!(after[2..], before[2..]);
}

#[gpui::test]
fn only_members_in_sight_are_built_and_pictured(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    crowded_room(5000, &chat, &id, &mut cx);
    draw(&mut cx);
    let asked = |rx: &async_channel::Receiver<BackendCommand>| {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|cmd| match cmd {
                BackendCommand::Media(MediaCommand::FetchAvatar(key)) => Some(key),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let first = asked(&rx);
    assert!((10..60).contains(&first.len()), "{}", first.len());
    assert!(first.contains(&"mxc://example.org/0".to_owned()));
    // Each once.
    app.update(&mut cx, |_, cx| cx.notify());
    draw(&mut cx);
    assert_eq!(asked(&rx), Vec::<String>::new());

    // Nor are they while one's actions show between them.
    app.update(&mut cx, |app, cx| {
        app.open.member = Some("@m4000:example.org".into());
        cx.notify();
    });
    draw(&mut cx);
    assert!(asked(&rx).len() < 60);
    let handle = app.read_with(&cx, |app, _| app.keeps.members.handle.clone());
    assert!(
        handle.max_offset().y > gpui::px(4900. * 44.),
        "room for all"
    );
    let scroll_to = |row: f32, cx: &mut VisualTestContext| {
        handle.set_offset(gpui::point(gpui::px(0.), gpui::px(-row * 44.)));
        app.update(cx, |_, cx| cx.notify());
        draw(cx);
    };
    scroll_to(3000., &mut cx);
    let there = asked(&rx);
    assert!((10..60).contains(&there.len()), "{}", there.len());
    let near = |key: &String| {
        let n: usize = key.rsplit('/').next().unwrap().parse().unwrap();
        (2950..3050).contains(&n)
    };
    assert!(there.iter().all(near), "{there:?}");
}

/// The server is asked how available a member is once the user picks them.
#[gpui::test]
fn a_chosen_member_shows_how_available_they_are(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent, Presence};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    crowded_room(3, &chat, &id, &mut cx);
    while rx.try_recv().is_ok() {}
    let user = "@m1:example.org";
    app.update(&mut cx, |app, cx| app.choose_member(user, cx));
    draw(&mut cx);
    let asked = std::iter::from_fn(|| rx.try_recv().ok()).any(|command| {
        matches!(command, BackendCommand::Account(AccountCommand::LookUpPresence(u)) if u == user)
    });
    assert!(asked);
    assert!(cx.debug_bounds("member-presence").is_none());
    let mut answer = |presence, status: Option<&str>, follows| {
        let event = AccountEvent::PersonPresence {
            user: user.into(),
            presence,
            status: status.map(str::to_owned),
            follows,
        };
        chat.update(&mut cx, |chat, cx| {
            chat.apply_test_event(id.clone(), event.into(), cx)
        });
        draw(&mut cx);
        let mut shows = |id| cx.debug_bounds(id).is_some();
        (shows("member-presence"), shows("member-available"))
    };
    assert_eq!(
        answer(Some(Presence::Online), Some("At lunch"), false),
        (true, false)
    );
    assert_eq!(answer(None, Some("At lunch"), false), (true, false));
    // The server does not say, or no longer.
    assert_eq!(answer(None, None, false), (false, false));
    // Where it tells of each change, the list shows who is there.
    assert_eq!(answer(Some(Presence::Away), None, true), (true, true));
    assert_eq!(answer(Some(Presence::Offline), None, true), (true, false));
    // Beginning anew, it leaves out those who went offline.
    assert_eq!(answer(Some(Presence::Online), None, true), (true, true));
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id.clone(), AccountEvent::PresenceAnew.into(), cx)
    });
    draw(&mut cx);
    assert!(cx.debug_bounds("member-presence").is_some());
    assert!(cx.debug_bounds("member-available").is_none());
}

/// Where the server shows the user's availability only to those they choose,
/// the settings and the info of a room or a chat choose them.
#[gpui::test]
fn the_user_chooses_who_sees_their_availability(cx: &mut TestAppContext) {
    use caelum_core::{
        AccountCommand, AccountEvent, ConversationDetails, PresenceAudience, PresenceSharing,
        RoomSettings,
    };
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let tell = |event: BackendEvent, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        cx.run_until_parked();
        draw(cx);
    };
    let sharing = |sharing: PresenceSharing| AccountEvent::PresenceSharing(sharing).into();
    let sent = || {
        let sent = std::iter::from_fn(|| rx.try_recv().ok());
        let choices = sent.filter_map(|command| match command {
            BackendCommand::Account(AccountCommand::SharePresence { with, share }) => {
                Some((with, share))
            }
            _ => None,
        });
        choices.collect::<Vec<_>>()
    };
    let settings = app.read_with(&cx, |app, _| app.settings.clone());
    let open_profile = |cx: &mut VisualTestContext| {
        settings.update_in(cx, |panel, window, cx| {
            panel.open(&id, window, cx);
            panel.demo_page("Profile", cx);
        });
        app.update(cx, |_, cx| cx.notify());
        draw(cx);
    };
    // The whole page fits.
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(2400.)));

    // Most servers do not ask.
    open_profile(&mut cx);
    assert!(shown(&mut cx, "settings-who-sees").is_none());

    // The profile says that nobody sees it, and leads to the choice.
    tell(sharing(PresenceSharing::default()), &mut cx);
    press(&mut cx, "settings-who-sees");
    assert!(shown(&mut cx, "shares-with-nobody").is_some());
    sent();
    press(&mut cx, "share-own-server");
    assert_eq!(sent(), [(PresenceAudience::OwnServer, Some(true))]);
    settings.update_in(&mut cx, |panel, window, cx| {
        panel.try_share(true, " @ana:example.org ", window, cx);
        panel.try_share(false, "spam.example", window, cx);
        panel.try_share(false, " ", window, cx);
    });
    let ana = PresenceAudience::Address("@ana:example.org".into());
    let spam = PresenceAudience::Address("spam.example".into());
    assert_eq!(sent(), [(ana.clone(), Some(true)), (spam, Some(false))]);
    let own_server = PresenceSharing {
        own_server: true,
        ..Default::default()
    };
    tell(sharing(own_server.clone()), &mut cx);
    assert!(shown(&mut cx, "shares-with-nobody").is_none());
    press(&mut cx, "share-own-server");
    assert_eq!(sent(), [(PresenceAudience::OwnServer, Some(false))]);
    settings.update(&mut cx, |panel, cx| panel.close(cx));

    // A room, if it lets its members share it.
    let room = ConversationId("!a:example.org".into());
    let details = |suggests_presence| {
        BackendEvent::Room(RoomEvent::Details(Box::new(ConversationDetails {
            conversation: room.clone(),
            room: Some(RoomSettings {
                suggests_presence,
                ..Default::default()
            }),
            ..Default::default()
        })))
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.open_conversation(room.clone(), cx);
        app.open_side(SideTab::Info, window, cx);
    });
    tell(details(false), &mut cx);
    assert!(shown(&mut cx, "info-share-presence").is_none());
    tell(details(true), &mut cx);
    sent();
    press(&mut cx, "info-share-presence");
    let here = PresenceAudience::Room(room.clone());
    assert_eq!(sent(), [(here.clone(), Some(true))]);
    // It can be turned off although the room changed its mind.
    let with_room = PresenceSharing {
        rooms: vec![room.clone()],
        ..own_server
    };
    tell(sharing(with_room.clone()), &mut cx);
    tell(details(false), &mut cx);
    press(&mut cx, "info-share-presence");
    assert_eq!(sent(), [(here, None)]);

    // The person in a direct chat.
    let mut direct = Conversation::new("!ana:example.org", "Ana", ConversationKind::Direct);
    direct.peer = Some(caelum_core::PeerIdentity {
        user_id: "@ana:example.org".into(),
        trust: caelum_core::IdentityTrust::Unverified,
    });
    let chat_with_ana = direct.id.clone();
    tell(
        BackendEvent::Room(RoomEvent::ConversationUpserted(direct)),
        &mut cx,
    );
    app.update_in(&mut cx, |app, window, cx| {
        app.open_conversation(chat_with_ana, cx);
        app.open_side(SideTab::Info, window, cx);
    });
    draw(&mut cx);
    sent();
    press(&mut cx, "share-presence-Hide");
    assert_eq!(sent(), [(ana.clone(), Some(false))]);
    let hidden = PresenceSharing {
        hidden: vec!["@ana:example.org".into()],
        ..with_room
    };
    tell(sharing(hidden), &mut cx);
    press(&mut cx, "share-presence-Default");
    assert_eq!(sent(), [(ana, None)]);
}

/// An administrator of the server is asked before they suspend someone's
/// account on it, but not to lift that. Others see nothing of it.
#[gpui::test]
fn an_administrator_suspends_the_account_of_a_member(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent, SeenFrom, ServerAccount};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    crowded_room(3, &chat, &id, &mut cx);
    let user = "@m1:example.org";
    let commands = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|command| match command {
                BackendCommand::Account(command) => Some(command),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    commands();
    app.update(&mut cx, |app, cx| app.choose_member(user, cx));
    assert!(matches!(
        &commands()[..],
        [AccountCommand::LookUpPresence(_), AccountCommand::LookUpServerAccount(of)]
            if of == user
    ));
    draw(&mut cx);
    assert!(cx.debug_bounds("account-suspend").is_none());

    let tell = |suspended, cx: &mut VisualTestContext| {
        let account = ServerAccount {
            suspended: Some(suspended),
            locked: None,
            seen: Some(vec![SeenFrom::default()]),
        };
        let user = user.to_owned();
        let event = BackendEvent::Account(AccountEvent::ServerAccount { user, account });
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let click = |button: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(button).expect(button).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        draw(cx);
    };
    tell(false, &mut cx);
    assert!(
        cx.debug_bounds("account-lock").is_none(),
        "not theirs to do"
    );
    click("account-suspend", &mut cx);
    assert!(commands().is_empty(), "asks first");
    click("account-cancel", &mut cx);
    click("account-suspend", &mut cx);
    click("account-confirm", &mut cx);
    assert!(matches!(
        &commands()[..],
        [AccountCommand::SetSuspended { user: of, suspended: true }] if of == user
    ));
    tell(true, &mut cx);
    click("account-suspend", &mut cx);
    assert!(matches!(
        &commands()[..],
        [AccountCommand::SetSuspended { user: of, suspended: false }] if of == user
    ));
}

/// Where the platform leaves showing the camera to the UI, a layer over
/// everything has it, until the platform says it closed.
#[gpui::test]
fn the_camera_shows_over_the_window_until_it_closes(cx: &mut TestAppContext) {
    use crate::CameraShows;
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let (_scanned, scanned) = async_channel::unbounded();
    let (show, shows) = async_channel::unbounded();
    let closes = Rc::new(std::cell::Cell::new(0));
    let counted = closes.clone();
    let hooks = PlatformHooks {
        qr_scanner: Some(crate::QrScanner {
            open: std::sync::Arc::new(|| Ok(())),
            scanned,
            view: Some(crate::CameraView {
                shows,
                close: Rc::new(move || counted.set(counted.get() + 1)),
            }),
            is_there: None,
        }),
        ..Default::default()
    };
    let mut view = None;
    let window = cx.add_window(|window, cx| {
        let app = cx.new(|cx| CaelumApp::new(chat.clone(), hooks, window, cx));
        view = Some(app.clone());
        gpui_base::Root::new(app, window, cx)
    });
    let app = view.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let tell = |cx: &mut VisualTestContext, what: CameraShows| {
        show.try_send(what).unwrap();
        cx.run_until_parked();
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        app.read_with(cx, |app, _| app.camera.is_some())
    };
    let picture = || {
        CameraShows::Picture(crate::VideoFrame {
            width: 2,
            height: 1,
            bgra: vec![255; 8],
        })
    };
    // A late picture opens nothing.
    assert!(!tell(&mut cx, picture()));
    assert!(tell(&mut cx, CameraShows::Starting));
    for _ in 0..3 {
        assert!(tell(&mut cx, picture()));
    }
    cx.dispatch_action(super::Dismiss);
    assert_eq!(closes.get(), 1);
    assert!(tell(&mut cx, CameraShows::Problem("It broke.".into())));
    assert!(!tell(&mut cx, CameraShows::Closed));
}

/// The window closes and opens again while the accounts go on, and what the
/// user does with notifications meanwhile counts.
#[gpui::test]
fn the_app_goes_on_without_its_window(cx: &mut TestAppContext) {
    use crate::{NotificationAction, Notifier, RunningHooks, RunningState};

    #[derive(Default)]
    struct Shown(std::cell::RefCell<Vec<String>>);
    impl Notifier for Shown {
        fn show(&self, _: &str, notification: &caelum_core::Notification, _: &mut gpui::App) {
            self.0.borrow_mut().push(notification.title.clone());
        }
        fn dismiss(&self, tag: &str, _: &mut gpui::App) {
            self.0
                .borrow_mut()
                .push(format!("no {}", tag.replace('\n', " ")));
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let notifier = Rc::new(Shown::default());
    let (answer, answers) = async_channel::unbounded();
    let told = Rc::new(std::cell::Cell::new(false));
    let hooks = PlatformHooks {
        notifier: Some(notifier.clone()),
        notification_actions: Some(answers),
        running: Some(RunningHooks {
            state: Rc::new(|| RunningState {
                after_close: true,
                ..Default::default()
            }),
            set_after_close: Rc::new(|_| Ok(())),
            set_at_login: Rc::new(|_| Ok(())),
            closed: Rc::new(move || !told.replace(true)),
        }),
        ..Default::default()
    };
    cx.update(|cx| {
        crate::init(cx);
        crate::open_main_window(storage, hooks, false, cx).detach();
    });
    cx.run_until_parked();
    let window = cx.windows()[0];
    let chat = cx.update(|cx| crate::main_window::chat(cx));
    let bo = Conversation::new("!bo:example.net", "Bo", ConversationKind::Direct);
    let bo_id = bo.id.clone();
    let (account, commands) = chat.update(cx, |chat, cx| {
        chat.add_offline_account(
            Protocol::Matrix,
            "@me:example.net",
            vec![BackendEvent::Room(RoomEvent::ConversationUpserted(bo))],
            cx,
        )
    });
    let notify = |cx: &mut TestAppContext| {
        let said =
            caelum_core::Notification::new(bo_id.clone(), "Bo", None, "Are you there?", false);
        chat.update(cx, |_, cx| {
            cx.emit(crate::state::ChatEvent::Notify(account.clone(), said))
        });
        cx.run_until_parked();
        std::mem::take(&mut *notifier.0.borrow_mut())
    };
    cx.run_until_parked();
    notifier.0.borrow_mut().clear();
    assert_eq!(notify(cx), ["Bo"]);

    chat.update(cx, |chat, cx| chat.set_window_active(true, cx));
    window
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
    assert_eq!(
        std::mem::take(&mut *notifier.0.borrow_mut()),
        ["Anemo is still running"]
    );
    let alone = std::iter::from_fn(|| commands.try_recv().ok())
        .any(|c| matches!(c, BackendCommand::SetInForeground(false)));
    assert!(alone, "nobody sees the messages");
    assert_eq!(notify(cx), ["Bo"]);

    let tag = caelum_core::notification_tag(&account, &bo_id, None);
    answer
        .try_send((tag.clone(), NotificationAction::MarkRead))
        .unwrap();
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
    let read = std::iter::from_fn(|| commands.try_recv().ok()).any(|c| {
        matches!(
            c,
            BackendCommand::Conversation(ConversationCommand::MarkNotificationRead { .. })
        )
    });
    assert!(read);

    // Opening it brings the window back with the conversation.
    answer.try_send((tag, NotificationAction::Open)).unwrap();
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
    chat.read_with(cx, |chat, _| assert!(chat.is_open(&account, &bo_id)));
    notifier.0.borrow_mut().clear();
    assert_eq!(notify(cx), ["Bo"], "once, not from the old window too");

    // The second time the user knows.
    let window = cx.windows()[0];
    window
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert!(notifier.0.borrow().is_empty());

    // The one notification for all hidden messages opens the app, and goes.
    chat.update(cx, |chat, cx| {
        chat.set_hide_notifications(true, cx);
        let said = caelum_core::Notification::new(bo_id.clone(), "Bo", None, "Hello?", false);
        chat.apply(account.clone(), BackendEvent::Notify(said), cx);
    });
    cx.run_until_parked();
    assert_eq!(
        std::mem::take(&mut *notifier.0.borrow_mut()),
        [caelum_core::app().name]
    );
    answer
        .try_send((caelum_core::HIDDEN_TAG.into(), NotificationAction::Open))
        .unwrap();
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
    assert_eq!(*notifier.0.borrow(), ["no runs-on", "no new-messages"]);
}

/// Draws the window and clicks the button `id`.
#[track_caller]
fn press(cx: &mut VisualTestContext, id: &str) {
    draw(cx);
    let at = shown(cx, id).unwrap_or_else(|| panic!("{id} is not on the screen"));
    cx.simulate_click(at.center(), gpui::Modifiers::default());
    draw(cx);
}

/// Where the button `id` was drawn, if it was.
fn shown(cx: &mut VisualTestContext, id: &str) -> Option<Bounds<Pixels>> {
    // GPUI takes names that live as long as the program.
    cx.debug_bounds(id.to_owned().leak())
}

fn conversation_commands(rx: &async_channel::Receiver<BackendCommand>) -> Vec<ConversationCommand> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|command| match command {
            BackendCommand::Conversation(command) => Some(command),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn a_rows_menu_acts_on_it_without_opening_it(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, _id) = chat_fixture(cx);
    let [a, b] = ["!a:example.org", "!b:example.org"].map(|id| ConversationId(id.into()));
    let open = |cx: &mut VisualTestContext, id: &ConversationId| {
        let at = gpui::point(gpui::px(120.), gpui::px(200.));
        app.update(cx, |app, cx| app.open_row_menu(id.clone(), at, cx));
    };
    let menu =
        |cx: &VisualTestContext| app.read_with(cx, |app, _| app.open.menu.map(|(kind, _)| kind));
    open(&mut cx, &b);
    press(&mut cx, "row-unread");
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::SetMarkedUnread { conversation, unread: true }]
            if *conversation == b
    ));
    assert_eq!(menu(&cx), None);
    open(&mut cx, &b);
    press(&mut cx, "row-favourite");
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::SetTag { conversation, tag: caelum_core::ConversationTag::Favourite, on: true }]
            if *conversation == b
    ));

    // Two of its lines lead further in the same menu, and back.
    open(&mut cx, &b);
    press(&mut cx, "row-notify");
    assert_eq!(menu(&cx), Some(MenuKind::RowNotify));
    press(&mut cx, "row-notify-back");
    assert_eq!(menu(&cx), Some(MenuKind::Row));
    press(&mut cx, "row-notify");
    press(&mut cx, "row-notify-Off");
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::SetNotify { conversation, level: caelum_core::NotifyLevel::Off }]
            if *conversation == b
    ));
    open(&mut cx, &b);
    press(&mut cx, "row-leave");
    assert!(conversation_commands(&rx).is_empty(), "it asks first");
    let room = Conversation::new("!b:example.org", "B", ConversationKind::Group);
    let asks = app.read_with(&cx, |app, cx| app.leave_question(&room, cx));
    assert!(asks.contains("The earlier ones go too"), "{asks}");
    press(&mut cx, "row-leave-confirm");
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::LeaveConversation { conversation, reason: None }]
            if *conversation == b
    ));
    assert_eq!(
        chat.read_with(&cx, |chat, _| chat.active_conversation.clone()),
        Some(a.clone())
    );

    // The open one would be read again at once, so it closes.
    open(&mut cx, &a);
    press(&mut cx, "row-unread");
    assert_eq!(
        chat.read_with(&cx, |chat, _| chat.active_conversation.clone()),
        None
    );
}

#[gpui::test]
fn a_right_click_or_a_held_touch_opens_a_rows_menu(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    draw(&mut cx);
    let open = chat.read_with(&cx, |chat, _| chat.active_conversation.clone());
    let menus = |cx: &mut VisualTestContext,
                 ask: &dyn Fn(&mut VisualTestContext, gpui::Point<Pixels>)| {
        let mut rows = Vec::new();
        // Down the conversation list.
        for y in (60..400).step_by(10) {
            ask(cx, gpui::point(gpui::px(200.), gpui::px(y as f32)));
            draw(cx);
            app.update(cx, |app, cx| {
                if let Some((MenuKind::Row, _)) = app.open.menu.take() {
                    rows.extend(app.menus.row.clone().map(|id| id.0));
                }
                cx.notify();
            });
            draw(cx);
        }
        rows.dedup();
        rows
    };
    let both = ["!a:example.org", "!b:example.org"];
    let clicked = menus(&mut cx, &|cx, position| {
        let button = gpui::MouseButton::Right;
        cx.simulate_mouse_down(position, button, gpui::Modifiers::default());
        cx.simulate_mouse_up(position, button, gpui::Modifiers::default());
    });
    assert_eq!(clicked, both);
    let held = menus(&mut cx, &|cx, position| {
        cx.simulate_mouse_move(position, None, gpui::Modifiers::default());
        cx.simulate_event(gpui::LongPressEvent {
            phase: gpui::TouchPhase::Started,
            start_position: position,
            position,
        });
    });
    assert_eq!(held, both);
    // Neither opened a conversation.
    chat.read_with(&cx, |chat, _| assert_eq!(chat.active_conversation, open));
}

#[gpui::test]
fn the_top_level_spaces_move_past_each_other(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let space = |name: &str, level| Space {
        id: ConversationId(format!("!{name}:example.org")),
        name: name.into(),
        level,
        ..Default::default()
    };
    let list = |cx: &mut VisualTestContext, spaces| {
        let event = BackendEvent::Room(RoomEvent::Spaces(spaces));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let right_click = |cx: &mut VisualTestContext, tile: &str| {
        let at = cx
            .debug_bounds(tile.to_owned().leak())
            .expect("the space's tile")
            .center();
        let button = gpui::MouseButton::Right;
        cx.simulate_mouse_down(at, button, gpui::Modifiers::default());
        cx.simulate_mouse_up(at, button, gpui::Modifiers::default());
        draw(cx);
        let items = app.update(cx, |app, cx| {
            let items = match app.open.menu.take() {
                Some((MenuKind::Space, _)) => app.space_menu(cx).len(),
                _ => 0,
            };
            cx.notify();
            items
        });
        draw(cx);
        items
    };
    // The only one has nowhere to go, and one inside it is not a top one.
    list(&mut cx, vec![space("a", 0), space("inner", 1)]);
    assert_eq!(right_click(&mut cx, "rail-space-!a:example.org"), 0);
    list(
        &mut cx,
        vec![
            space("a", 0),
            space("inner", 1),
            space("b", 0),
            space("c", 0),
        ],
    );
    assert_eq!(right_click(&mut cx, "rail-space-!a:example.org"), 1);
    assert_eq!(right_click(&mut cx, "rail-space-!b:example.org"), 2);
    let _ = room_commands(&rx);
    let [a, b, c] = ["a", "b", "c"].map(|name| space(name, 0).id);
    chat.update(&mut cx, |chat, cx| {
        chat.move_space(&a, true, cx);
        chat.move_space(&a, false, cx);
        chat.move_space(&a, false, cx);
        chat.move_space(&c, true, cx);
        let tops = chat.active().unwrap().spaces.iter();
        let tops: Vec<_> = tops
            .filter(|s| s.level == 0)
            .map(|s| s.id.clone())
            .collect();
        assert_eq!(tops, [&c, &b, &a].map(Clone::clone));
    });
    let sent: Vec<_> = room_commands(&rx)
        .into_iter()
        .filter_map(|command| match command {
            RoomCommand::MoveSpace { space, after } => Some((space, after)),
            _ => None,
        })
        .collect();
    assert_eq!(
        sent,
        [
            (a.clone(), Some(b.clone())),
            (a.clone(), Some(c.clone())),
            (c, None),
        ]
    );
}

#[gpui::test]
fn a_page_of_rooms_gives_the_conversation_back(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let [a, b] = ["!a:example.org", "!b:example.org"].map(|id| ConversationId(id.into()));
    let state = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            (chat.active_conversation.clone(), chat.page_open())
        })
    };
    let browse = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| app.open_directory(window, cx));
        draw(cx);
    };
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    browse(&mut cx);
    assert_eq!(state(&cx), (None, true));
    press(&mut cx, "page-close");
    assert_eq!(state(&cx), (Some(a.clone()), false));

    // Beside the list, choosing another conversation ends the page.
    browse(&mut cx);
    app.update(&mut cx, |app, cx| app.open_conversation(b.clone(), cx));
    draw(&mut cx);
    assert_eq!(state(&cx), (Some(b.clone()), false));

    // On a phone, one opened from the page leads back to it, and the page
    // to the list.
    cx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(800.)));
    app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
    browse(&mut cx);
    app.update(&mut cx, |app, cx| app.open_conversation(b.clone(), cx));
    draw(&mut cx);
    assert_eq!(state(&cx), (Some(b), true));
    for left in [(None, true), (None, false)] {
        app.update_in(&mut cx, |app, window, cx| app.system_back(window, cx));
        draw(&mut cx);
        assert_eq!(state(&cx), left);
    }
}

#[gpui::test]
fn details_and_members_are_tabs_of_one_panel(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    crowded_room(3, &chat, &id, &mut cx);
    let side = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            app.side_shown(crate::zoom::viewport_width(window), cx)
        })
    };
    // Where there is room, the members show without being asked for.
    assert_eq!(side(&mut cx), Some(SideTab::Members));
    press(&mut cx, "side-info");
    assert_eq!(side(&mut cx), Some(SideTab::Info));
    press(&mut cx, "side-members");
    assert_eq!(side(&mut cx), Some(SideTab::Members));
    press(&mut cx, "info-close");
    assert_eq!(side(&mut cx), None);

    // On a phone, the panel is a screen of its own, only when asked for.
    cx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(800.)));
    draw(&mut cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.show_members = true;
        assert_eq!(
            app.side_shown(crate::zoom::viewport_width(window), cx),
            None
        );
        app.toggle_details(window, cx);
    });
    press(&mut cx, "side-members");
    assert_eq!(side(&mut cx), Some(SideTab::Members));
    press(&mut cx, "info-back");
    assert_eq!(side(&mut cx), None);
    assert!(chat.read_with(&cx, |chat, _| chat.active_conversation.is_some()));
}

/// The details of the open room, for someone who may change all of it.
fn changeable_room() -> caelum_core::ConversationDetails {
    caelum_core::ConversationDetails {
        conversation: ConversationId("!a:example.org".into()),
        can_rename: true,
        can_set_topic: true,
        room: Some(caelum_core::RoomSettings {
            can_change_aliases: true,
            can_change_join_rule: true,
            can_upgrade: true,
            version: "10".into(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[gpui::test]
fn room_settings_are_left_page_by_page_on_a_phone(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let event = BackendEvent::Room(RoomEvent::Details(Box::new(changeable_room())));
    chat.update(&mut cx, |chat, cx| chat.apply_test_event(id, event, cx));
    let state = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| {
            (app.open.show_settings, app.open.settings_page)
        })
    };
    for (width, steps) in [(1200., 1), (390., 2)] {
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(800.)));
        app.update_in(&mut cx, |app, window, cx| {
            app.open_room_settings(window, cx)
        });
        press(&mut cx, "room-settings-page-Advanced");
        assert_eq!(state(&cx), (true, Some(RoomPage::Advanced)));
        for step in 1..=steps {
            app.update_in(&mut cx, |app, window, cx| app.system_back(window, cx));
            draw(&mut cx);
            assert_eq!(state(&cx).0, step < steps, "step {step} at {width}");
        }
    }

    // The name is there to change, and saved from its page.
    app.update_in(&mut cx, |app, window, cx| {
        app.open_room_settings(window, cx);
        app.show_room_page(Some(RoomPage::General), cx);
        assert_eq!(app.fields.rename.read(cx).value().as_ref(), "A");
        app.fields
            .rename
            .update(cx, |s, cx| s.set_value("Garden", window, cx));
    });
    room_commands(&rx);
    press(&mut cx, "rename-submit");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Rename { name, .. }] if name == "Garden"
    ));
}

#[gpui::test]
fn a_shorter_message_lifetime_is_asked_about_first(cx: &mut TestAppContext) {
    const DAY: u64 = 24 * 3_600_000;
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    let has = |cx: &mut VisualTestContext, limits, days: Option<u64>| {
        let mut details = changeable_room();
        let room = details.room.as_mut().unwrap();
        room.lifetime_limits = limits;
        room.message_lifetime = days.map(|days| caelum_core::MessageLifetime {
            max_ms: days * DAY,
            enforced: true,
        });
        let event = BackendEvent::Room(RoomEvent::Details(Box::new(details)));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
        cx.debug_bounds("lifetime-0").is_some()
    };
    let limits = Some(caelum_core::LifetimeLimits {
        unlimited: true,
        enforced: true,
        ..Default::default()
    });
    has(&mut cx, None, None);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_room_settings(window, cx);
        app.show_room_page(Some(RoomPage::Access), cx);
    });
    // Others only read it.
    assert!(!has(&mut cx, None, Some(7)));
    assert!(has(&mut cx, limits, Some(7)));
    room_commands(&rx);
    let sent = |cx: &mut VisualTestContext, press: &'static str| {
        let handle = app.read_with(cx, |app, _| app.keeps.settings.handle.clone());
        let find = |cx: &mut VisualTestContext| cx.debug_bounds(press).expect(press).center();
        let mut at = find(cx);
        if press.starts_with("lifetime") {
            // By hand, as the user would; the question comes by itself.
            let offset = handle.offset();
            let y = offset.y + handle.bounds().center().y - at.y;
            handle.set_offset(gpui::point(offset.x, y));
            app.update(cx, |_, cx| cx.notify());
            draw(cx);
            at = find(cx);
        }
        assert!(handle.bounds().contains(&at), "{press} is in sight");
        cx.simulate_click(at, gpui::Modifiers::default());
        draw(cx);
        let commands = room_commands(&rx).into_iter();
        let set = commands.filter_map(|command| match command {
            RoomCommand::SetMessageLifetime { max_ms, .. } => Some(max_ms),
            _ => None,
        });
        set.collect::<Vec<_>>()
    };
    // No limit, 1, 7, 30, 90 and 365 days. A shorter time deletes messages.
    assert_eq!(sent(&mut cx, "lifetime-1"), []);
    assert_eq!(sent(&mut cx, "Delete old messages-cancel"), []);
    assert_eq!(sent(&mut cx, "lifetime-1"), []);
    assert_eq!(sent(&mut cx, "Delete old messages-confirm"), [Some(DAY)]);
    assert_eq!(sent(&mut cx, "lifetime-3"), [Some(30 * DAY)]);
    assert_eq!(sent(&mut cx, "lifetime-0"), [None]);
    // What it is already changes nothing.
    assert_eq!(sent(&mut cx, "lifetime-2"), []);
    // With no limit, any deletes some.
    has(&mut cx, limits, None);
    assert_eq!(sent(&mut cx, "lifetime-5"), []);
    assert_eq!(
        sent(&mut cx, "Delete old messages-confirm"),
        [Some(365 * DAY)]
    );
}

#[gpui::test]
fn a_policy_server_is_chosen_and_given_up(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    let has = |cx: &mut VisualTestContext, can: bool, server: Option<&str>| {
        let mut details = changeable_room();
        let room = details.room.as_mut().unwrap();
        room.can_set_policy_server = can;
        room.policy_server = server.map(str::to_owned);
        let event = BackendEvent::Room(RoomEvent::Details(Box::new(details)));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
        ["policy-server-submit", "policy-server-stop"].map(|id| cx.debug_bounds(id).is_some())
    };
    has(&mut cx, false, None);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_room_settings(window, cx);
        app.show_room_page(Some(RoomPage::Advanced), cx);
    });
    assert_eq!(has(&mut cx, false, None), [false, false]);
    assert_eq!(has(&mut cx, false, Some("p.example")), [false, false]);
    assert_eq!(has(&mut cx, true, None), [true, false]);
    app.update_in(&mut cx, |app, window, cx| {
        let field = app.rooms.policy_server.clone();
        field.update(cx, |s, cx| s.set_value(" p.example ", window, cx));
    });
    room_commands(&rx);
    press(&mut cx, "policy-server-submit");
    // The field is empty now.
    press(&mut cx, "policy-server-submit");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::SetPolicyServer { server: Some(server), .. }] if server == "p.example"
    ));
    assert_eq!(has(&mut cx, true, Some("p.example")), [false, true]);
    press(&mut cx, "policy-server-stop");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::SetPolicyServer { server: None, .. }]
    ));
}

#[gpui::test]
fn settings_open_from_the_gear_and_lead_on(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    let target = |cx: &VisualTestContext| app.read_with(cx, |app, cx| app.back_target(cx));
    press(&mut cx, "open-settings");
    assert_eq!(target(&cx), Some(BackTarget::Settings));
    for page in ["Privacy and security", "Sessions", "Account", "Profile"] {
        press(&mut cx, &format!("settings-page-{page}"));
    }
    press(&mut cx, "settings-close");
    assert_ne!(target(&cx), Some(BackTarget::Settings));

    // On a phone they open with the list of pages, which Back returns to.
    cx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(800.)));
    app.update_in(&mut cx, |app, window, cx| app.back(window, cx));
    press(&mut cx, "open-settings");
    press(&mut cx, "settings-page-Sessions");
    assert!(shown(&mut cx, "settings-page-Profile").is_none());
    press(&mut cx, "settings-back");
    assert!(shown(&mut cx, "settings-page-Profile").is_some());
    press(&mut cx, "settings-back");
    assert_ne!(target(&cx), Some(BackTarget::Settings));
}

#[gpui::test]
fn every_new_conversation_starts_at_the_pencil(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let target = |cx: &VisualTestContext| app.read_with(cx, |app, cx| app.back_target(cx));
    for item in [
        "menu-contact",
        "menu-join",
        "menu-create",
        "menu-create-space",
    ] {
        press(&mut cx, "new-chat");
        press(&mut cx, item);
        assert_eq!(target(&cx), Some(BackTarget::AddBox), "{item}");
        app.update_in(&mut cx, |app, window, cx| app.system_back(window, cx));
        draw(&mut cx);
        assert_ne!(target(&cx), Some(BackTarget::AddBox), "{item}");
    }
    press(&mut cx, "new-chat");
    press(&mut cx, "menu-directory");
    assert!(chat.read_with(&cx, |chat, _| chat.pages.directory.is_some()));
    // Whoever has no address to join is shown there, too.
    press(&mut cx, "page-close");
    press(&mut cx, "new-chat");
    press(&mut cx, "menu-join");
    press(&mut cx, "add-box-browse");
    assert!(chat.read_with(&cx, |chat, _| chat.pages.directory.is_some()));
    assert_ne!(target(&cx), Some(BackTarget::AddBox));
}

#[gpui::test]
fn all_conversations_can_be_searched(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    let searches = || {
        conversation_commands(&rx)
            .into_iter()
            .filter_map(|command| match command {
                ConversationCommand::SearchEverywhere { query } => Some(query),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = ("!a:example.org", "!b:example.org");
    let found = |cx: &mut VisualTestContext, query: &str, done| {
        let said = |room: &str, id: &str, at| {
            let mut message = Message::text(id, "@bo:example.org", "Soup for lunch", at);
            message.event_id = Some(id.into());
            (ConversationId(room.into()), message)
        };
        let event = TimelineEvent::FoundEverywhere {
            query: query.into(),
            messages: vec![said(b, "$new", 9), said(a, "$old", 4)],
            reach: caelum_core::SearchReach::Months,
            done,
            error: None,
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx)
        });
        draw(cx);
    };
    chat.update(&mut cx, |chat, cx| {
        chat.open_conversation(ConversationId(a.into()), cx)
    });
    let look_for = |cx: &mut VisualTestContext, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let filter = app.fields.list_filter.clone();
            filter.update(cx, |s, cx| s.set_value(text, window, cx));
        });
        draw(cx);
    };

    // From a list narrowed to the names with it.
    draw(&mut cx);
    assert!(shown(&mut cx, "list-search-messages").is_none());
    look_for(&mut cx, "soup");
    press(&mut cx, "list-search-messages");
    assert_eq!(searches(), ["soup"]);
    look_for(&mut cx, "");
    chat.read_with(&cx, |chat, _| {
        assert!(chat.page_open() && chat.active_conversation.is_none());
    });
    // What belongs to another search is not its answer.
    found(&mut cx, "salad", true);
    assert!(shown(&mut cx, "found-0").is_none());
    // What it has found so far shows while it goes on.
    found(&mut cx, "soup", false);
    assert!(shown(&mut cx, "found-1").is_some());
    found(&mut cx, "soup", true);

    // Closed, it makes place for what was open. Opened again, it knows what
    // was searched for.
    press(&mut cx, "page-close");
    chat.read_with(&cx, |chat, _| {
        assert_eq!(chat.active_conversation.as_ref().unwrap().0, a);
    });
    assert!(searches().is_empty());
    cx.simulate_keystrokes("ctrl-shift-f");
    draw(&mut cx);
    assert_eq!(searches(), ["soup"]);

    // A message leads to where it was said.
    found(&mut cx, "soup", true);
    press(&mut cx, "found-0");
    assert!(conversation_commands(&rx).iter().any(|command| matches!(
        command,
        ConversationCommand::FindMessage { conversation, message }
            if conversation.0 == b && message == "$new"
    )));
    chat.read_with(&cx, |chat, _| {
        assert_eq!(chat.active_conversation.as_ref().unwrap().0, b);
        assert!(!chat.page_open());
    });
    // So does one of its files, by the message's id while it is being sent.
    app.update(&mut cx, |app, cx| {
        let id = caelum_core::file_id("own", 2);
        app.go_to(&Message::text(id, "@me:example.org", "", 10), cx);
        assert_eq!(app.open.seeking.as_ref().unwrap().id, "own");
        app.open.seeking = None;
    });

    // The search of one conversation goes on in all of them, and closing
    // the page ends it.
    app.update_in(&mut cx, |app, window, cx| {
        app.open_search(window, cx);
        let field = app.fields.search.clone();
        field.update(cx, |s, cx| s.set_value("salad", window, cx));
    });
    press(&mut cx, "search-everywhere");
    press(&mut cx, "page-close");
    assert_eq!(searches(), ["salad", ""]);
}

#[gpui::test]
fn the_switcher_leads_to_messages(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, _id) = chat_fixture(cx);
    let searched = |cx: &mut VisualTestContext, text: &'static str, keys: &str| {
        app.update_in(cx, |app, window, cx| {
            app.open_switcher(window, cx);
            let input = app.switcher_field();
            input.update(cx, |s, cx| s.set_value(text, window, cx));
        });
        draw(cx);
        cx.simulate_keystrokes(keys);
        draw(cx);
        conversation_commands(&rx)
            .into_iter()
            .find_map(|c| match c {
                ConversationCommand::SearchEverywhere { query } => Some(query),
                _ => None,
            })
    };
    // Where a conversation has that name, it comes first.
    assert_eq!(searched(&mut cx, "!b", "enter"), None);
    chat.read_with(&cx, |chat, _| {
        assert_eq!(
            chat.active_conversation.as_ref().unwrap().0,
            "!b:example.org"
        );
    });
    assert_eq!(searched(&mut cx, "!b", "down enter"), Some("!b".into()));
    assert_eq!(searched(&mut cx, "soup", "enter"), Some("soup".into()));
}

#[gpui::test]
fn the_rooms_of_a_bridged_network_are_listed_apart(cx: &mut TestAppContext) {
    use caelum_core::{DirectoryNetwork, Network};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let asked = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|command| match command {
                BackendCommand::Room(RoomCommand::ListPublicRooms { query, network, .. }) => {
                    Some((query, network))
                }
                _ => None,
            })
            .last()
    };
    press(&mut cx, "new-chat");
    press(&mut cx, "menu-directory");
    assert_eq!(asked(), Some((String::new(), DirectoryNetwork::Own)));
    // Most servers have no bridges.
    assert!(shown(&mut cx, "directory-network-0").is_none());
    let network = Network {
        id: "irc|libera".into(),
        name: "Libera Chat".into(),
        example: Some("#channel".into()),
    };
    chat.update(&mut cx, |chat, cx| {
        let networks = BackendEvent::Room(RoomEvent::Networks(vec![network]));
        chat.apply(id.clone(), networks, cx);
    });
    app.update_in(&mut cx, |app, window, cx| {
        let query = app.rooms.directory_query.clone();
        query.update(cx, |input, cx| input.set_value("#rust", window, cx));
    });
    press(&mut cx, "directory-network-1");
    let bridged = DirectoryNetwork::Bridged("irc|libera".into());
    assert_eq!(asked(), Some(("#rust".into(), bridged.clone())));
    // Another search stays with the network.
    press(&mut cx, "directory-search");
    assert_eq!(asked(), Some(("#rust".into(), bridged)));
    press(&mut cx, "directory-network-2");
    assert_eq!(asked(), Some(("#rust".into(), DirectoryNetwork::All)));
}

#[gpui::test]
fn an_invitation_is_declined_with_all_from_its_server(cx: &mut TestAppContext) {
    use caelum_core::{
        AccountCommand, AccountEvent, ConversationCommand, InviteFilter, InviteRules,
    };
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let invite = |inviter: &str| {
        let mut room = Conversation::new("!a:example.org", "A", ConversationKind::Group);
        room.invite = Some(caelum_core::Invite {
            inviter: Some("Bo".into()),
            inviter_address: Some(inviter.into()),
            reason: None,
        });
        BackendEvent::Room(RoomEvent::ConversationUpserted(room))
    };
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    chat.update(&mut cx, |chat, cx| {
        chat.open_conversation(ConversationId("!a:example.org".into()), cx)
    });
    apply(invite("@bo:spam.example"), &mut cx);
    let press = |button: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(button).expect(button).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        draw(cx);
    };
    // Not where the account takes all invitations.
    assert!(cx.debug_bounds("invite-refuse").is_none());
    let rules = BackendEvent::Account(AccountEvent::InviteRules(InviteRules::default()));
    apply(rules, &mut cx);
    press("invite-refuse", &mut cx);
    press("invite-refuse-cancel", &mut cx);
    press("invite-refuse", &mut cx);
    while rx.try_recv().is_ok() {}
    press("invite-refuse-server", &mut cx);
    assert!(matches!(
        rx.try_recv(),
        Ok(BackendCommand::Conversation(
            ConversationCommand::AnswerInvite { accept: false, .. }
        ))
    ));
    assert!(matches!(
        rx.try_recv(),
        Ok(BackendCommand::Account(AccountCommand::FilterInvites { from, filter: Some(InviteFilter::Block) }))
            if from == "spam.example"
    ));
    assert!(!app.read_with(&cx, |app, _| app.open.refusing));

    // Nobody would block their own server.
    apply(invite("@bo:example.org"), &mut cx);
    press("invite-refuse", &mut cx);
    assert!(cx.debug_bounds("invite-refuse-server").is_none());
    press("invite-refuse-person", &mut cx);
}

/// A reason goes along when the user invites someone, asks to join and
/// leaves, and is gone once another room is open. The one in an invitation
/// shows once the user asks for it.
#[gpui::test]
fn reasons_are_given_and_read(cx: &mut TestAppContext) {
    use caelum_core::{ConversationDetails, JoinRule, RoomPreview, SpaceChild};
    use gpui_base::input::InputState;
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let write = |field: fn(&CaelumApp) -> &Entity<InputState>,
                 text: &'static str,
                 cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            field(app).update(cx, |input, cx| input.set_value(text, window, cx))
        });
        draw(cx);
    };
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let (a, b) = (
        ConversationId("!a:example.org".into()),
        ConversationId("!b:example.org".into()),
    );

    // Inviting: the field is there once the address looks like one.
    app.update_in(&mut cx, |app, window, cx| {
        app.open_conversation(a.clone(), cx);
        app.open_side(SideTab::Members, window, cx);
    });
    apply(
        BackendEvent::Room(RoomEvent::Details(Box::new(ConversationDetails {
            conversation: a.clone(),
            can_invite: true,
            ..Default::default()
        }))),
        &mut cx,
    );
    write(|app| &app.fields.invite, "@an", &mut cx);
    assert!(shown(&mut cx, "invite-reason").is_none());
    write(|app| &app.fields.invite, "@ana:example.org", &mut cx);
    assert!(shown(&mut cx, "invite-reason").is_some());
    write(|app| &app.rooms.invite_reason, " For the party ", &mut cx);
    room_commands(&rx);
    app.update_in(&mut cx, |app, window, cx| {
        app.submit_detail(Detail::Invite, window, cx)
    });
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Invite { address, reason: Some(reason), .. }]
            if address == "@ana:example.org" && reason == "For the party"
    ));
    app.read_with(&cx, |app, cx| {
        assert_eq!(app.rooms.invite_reason.read(cx).value(), "");
    });

    // Leaving. What was typed about one room is not said in the next.
    app.update(&mut cx, |app, _| app.ask_to_leave());
    write(|app| &app.rooms.leave_reason, "Too loud", &mut cx);
    app.update(&mut cx, |app, cx| app.open_conversation(b.clone(), cx));
    draw(&mut cx);
    app.read_with(&cx, |app, cx| {
        assert_eq!(app.rooms.leave_reason.read(cx).value(), "");
    });
    app.update_in(&mut cx, |app, window, cx| {
        app.open_side(SideTab::Info, window, cx);
        app.open.show_details = false;
        app.ask_to_leave();
    });
    write(|app| &app.rooms.leave_reason, "Moving away", &mut cx);
    assert!(shown(&mut cx, "leave-reason").is_some());
    conversation_commands(&rx);
    press(&mut cx, "leave-confirm");
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::LeaveConversation { conversation, reason: Some(reason) }]
            if *conversation == b && reason == "Moving away"
    ));

    // Asking to join.
    chat.update(&mut cx, |chat, cx| {
        chat.look_at("#den:example.org".into(), cx)
    });
    let preview = |join_rule| {
        BackendEvent::Room(RoomEvent::RoomPreview {
            target: "#den:example.org".into(),
            result: Ok(RoomPreview {
                room: SpaceChild {
                    id: ConversationId("!den:example.org".into()),
                    name: "Den".into(),
                    ..Default::default()
                },
                join_rule: Some(join_rule),
                ..Default::default()
            }),
        })
    };
    apply(preview(JoinRule::Public), &mut cx);
    assert!(shown(&mut cx, "preview-reason").is_none());
    apply(preview(JoinRule::Knock), &mut cx);
    assert!(shown(&mut cx, "preview-reason").is_some());
    write(|app| &app.rooms.join_reason, "I am Bo's sister", &mut cx);
    room_commands(&rx);
    press(&mut cx, "preview-join");
    assert!(matches!(
        &room_commands(&rx)[..],
        [RoomCommand::Join { reason: Some(reason), .. }] if reason == "I am Bo's sister"
    ));

    // An invitation with one.
    let mut room = Conversation::new("!a:example.org", "A", ConversationKind::Group);
    room.invite = Some(caelum_core::Invite {
        inviter: Some("Bo".into()),
        inviter_address: Some("@bo:example.org".into()),
        reason: Some("Buy my things".into()),
    });
    apply(
        BackendEvent::Room(RoomEvent::ConversationUpserted(room)),
        &mut cx,
    );
    app.update(&mut cx, |app, cx| app.open_conversation(a.clone(), cx));
    draw(&mut cx);
    press(&mut cx, "invite-show-reason");
    draw(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.open.shows_reason));
    assert!(shown(&mut cx, "invite-show-reason").is_none());
}

/// A word finds settings on every page, and leads to where they are.
#[gpui::test]
fn a_word_finds_settings_on_any_page(cx: &mut TestAppContext) {
    let (mut cx, app, ..) = chat_fixture(cx);
    let settings = app.read_with(&cx, |app, _| app.settings.clone());
    let look_for = |cx: &mut VisualTestContext, query: &str| {
        settings.update_in(cx, |panel, window, cx| panel.demo_find(query, window, cx));
        draw(cx);
    };
    for width in [1200., 500.] {
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(900.)));
        app.update_in(&mut cx, |app, window, cx| {
            app.demo_settings(None, window, cx)
        });
        look_for(&mut cx, "gif links");
        assert!(shown(&mut cx, "settings-page-Appearance").is_none());
        assert!(shown(&mut cx, "settings-found-1").is_none());
        press(&mut cx, "settings-found-0");
        // It comes before all else on its page.
        let found = shown(&mut cx, "settings-gif-links").expect("the setting");
        let other = shown(&mut cx, "hide-notifications").expect("one that is over it");
        assert!(found.top() < other.top());
        // On a phone the page took the list's place, and Back leads there.
        cx.update(|window, cx| app.update(cx, |app, cx| app.system_back(window, cx)));
        draw(&mut cx);
        let results = shown(&mut cx, "settings-found-0").is_some();
        assert_eq!(results, width < 600.);
        if results {
            cx.update(|window, cx| app.update(cx, |app, cx| app.system_back(window, cx)));
            draw(&mut cx);
        }
        assert!(shown(&mut cx, "settings-page-Appearance").is_some());
        // What there is to choose from is found too.
        for (choice, place) in [
            ("twemoji", "Appearance · Emojis"),
            ("blue", "Appearance · Accent color"),
        ] {
            look_for(&mut cx, choice);
            assert!(shown(&mut cx, "settings-found-0").is_some(), "{choice}");
            let nodes = heard(&mut cx);
            assert!(
                nodes.iter().any(|(_, said, _)| said.contains(place)),
                "{nodes:?}"
            );
        }
        look_for(&mut cx, "no such setting");
        assert!(shown(&mut cx, "settings-found-0").is_none());
        for _ in 0..2 {
            cx.update(|window, cx| app.update(cx, |app, cx| app.system_back(window, cx)));
        }
        draw(&mut cx);
        assert!(!settings.read_with(&cx, |panel, _| panel.is_open()));
    }
}

/// Every account has the choice, and it is the same one.
#[gpui::test]
fn gif_links_load_as_the_settings_say(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(1600.)));
    let loads = |cx: &VisualTestContext| chat.read_with(cx, |chat, _| chat.loads_gif_links());
    assert!(!loads(&cx));
    press(&mut cx, "open-settings");
    press(&mut cx, "settings-page-Privacy and security");
    press(&mut cx, "settings-gif-links");
    assert!(loads(&cx));
    chat.update(&mut cx, |chat, cx| {
        let account = chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![], cx);
        chat.active_account = Some(account.0);
        cx.notify();
    });
    draw(&mut cx);
    if shown(&mut cx, "settings-gif-links").is_none() {
        press(&mut cx, "settings-page-Privacy and security");
    }
    press(&mut cx, "settings-gif-links");
    assert!(!loads(&cx));
}

#[gpui::test]
fn notifications_hide_as_the_settings_say(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(1600.)));
    let hides = |cx: &VisualTestContext| chat.read_with(cx, |chat, _| chat.hides_notifications());
    assert!(!hides(&cx));
    press(&mut cx, "open-settings");
    press(&mut cx, "settings-page-Privacy and security");
    press(&mut cx, "hide-notifications");
    assert!(hides(&cx));
    press(&mut cx, "hide-notifications");
    assert!(!hides(&cx));
}

/// The browser's tabs share the accounts, but each has its own copy of what
/// the user chose.
#[gpui::test]
fn tabs_tell_each_other_whether_notifications_hide(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let (tells, told) = async_channel::unbounded();
    let hooks = PlatformHooks {
        hide_notifications: Some(crate::HidingHooks {
            tell: Rc::new(|_| panic!("it would go back and forth")),
            told,
        }),
        ..Default::default()
    };
    cx.update(|cx| {
        crate::init(cx);
        crate::open_main_window(storage, hooks, false, cx).detach();
    });
    cx.run_until_parked();
    let chat = cx.update(|cx| crate::main_window::chat(cx));
    for on in [true, false] {
        tells.try_send(on).unwrap();
        cx.run_until_parked();
        assert_eq!(chat.read_with(cx, |chat, _| chat.hides_notifications()), on);
    }
}

/// Seeing the lock is not seeing the messages.
#[gpui::test]
fn what_hidden_notifications_count_stays_until_the_app_is_unlocked(cx: &mut TestAppContext) {
    use crate::Notifier;

    #[derive(Default)]
    struct Shown(std::cell::RefCell<Vec<String>>);
    impl Notifier for Shown {
        fn show(&self, _: &str, notification: &caelum_core::Notification, _: &mut gpui::App) {
            self.0.borrow_mut().push(notification.body());
        }
        fn dismiss(&self, tag: &str, _: &mut gpui::App) {
            self.0.borrow_mut().push(format!("no {tag}"));
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let mut lock = caelum_core::AppLock::load(dir.path());
    lock.use_password("open sesame").unwrap();
    let mut hidden = caelum_core::HiddenNotifications::load(dir.path());
    hidden.set(true);
    hidden.add("a\nbo@example.net");
    let notifier = Rc::new(Shown::default());
    let hooks = PlatformHooks {
        notifier: Some(notifier.clone()),
        ..Default::default()
    };
    let storage = Storage::new(dir.path(), false).unwrap();
    cx.update(|cx| {
        crate::init(cx);
        crate::open_main_window(storage, hooks, false, cx).detach();
    });
    cx.run_until_parked();
    let chat = cx.update(|cx| crate::main_window::chat(cx));
    assert!(chat.read_with(cx, |chat, _| chat.locked()));
    assert!(notifier.0.borrow().is_empty(), "{:?}", notifier.0.borrow());
    let counted = || {
        let hidden = caelum_core::HiddenNotifications::load(dir.path());
        hidden.count().notification().map(|n| n.body())
    };
    assert_eq!(counted().as_deref(), Some("You have 1 new message"));

    chat.update(cx, |chat, cx| {
        chat.set_window_active(true, cx);
        chat.unlock(cx);
    });
    cx.run_until_parked();
    assert_eq!(*notifier.0.borrow(), ["no new-messages"]);
    assert_eq!(counted(), None);
}

#[gpui::test]
fn invitations_are_blocked_from_the_settings(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, InviteFilter};
    cx.update(gpui_base::init);
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let (account, rx) = chat.update(cx, |chat, cx| {
        chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![], cx)
    });
    let mut panel = None;
    let window = cx.add_window(|window, cx| {
        let settings = cx.new(|cx| {
            crate::settings::SettingsPanel::new(chat.clone(), Default::default(), window, cx)
        });
        panel = Some(settings.clone());
        gpui_base::Root::new(settings, window, cx)
    });
    let panel = panel.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.open(&account, window, cx)
    });
    draw(&mut cx);
    while rx.try_recv().is_ok() {}
    for typed in ["  ", " spam.example "] {
        panel.update_in(&mut cx, |panel, window, cx| {
            panel.try_filter(InviteFilter::Block, typed, window, cx)
        });
    }
    assert!(matches!(
        rx.try_recv(),
        Ok(BackendCommand::Account(AccountCommand::FilterInvites { from, filter: Some(InviteFilter::Block) }))
            if from == "spam.example"
    ));
    assert!(rx.try_recv().is_err());
    panel.update_in(&mut cx, |panel, window, cx| {
        panel.try_filter(InviteFilter::Allow, "@bo:spam.example", window, cx)
    });
    assert!(matches!(
        rx.try_recv(),
        Ok(BackendCommand::Account(AccountCommand::FilterInvites { from, filter: Some(InviteFilter::Allow) }))
            if from == "@bo:spam.example"
    ));
    for typed in ["", " #pests:example.org "] {
        panel.update_in(&mut cx, |panel, window, cx| {
            panel.try_list(typed, window, cx)
        });
    }
    assert!(matches!(
        rx.try_recv(),
        Ok(BackendCommand::Account(AccountCommand::FollowPolicyList { list, follow: true }))
            if list == "#pests:example.org"
    ));
    assert!(rx.try_recv().is_err());
}

#[gpui::test]
fn all_sessions_end_once_the_user_confirmed_it(cx: &mut TestAppContext) {
    use caelum_core::AccountCommand;
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    let press = |button: &'static str, cx: &mut VisualTestContext| {
        draw(cx);
        let at = cx.debug_bounds(button).expect(button).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        draw(cx);
    };
    let ends_all = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter(|command| {
                matches!(
                    command,
                    BackendCommand::Account(AccountCommand::SignOutEverywhere)
                )
            })
            .count()
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.demo_settings(Some("Sessions"), window, cx)
    });
    press("settings-sign-out-everywhere", &mut cx);
    press("settings-sign-out-everywhere-cancel", &mut cx);
    press("settings-sign-out-everywhere", &mut cx);
    assert_eq!(ends_all(), 0);
    press("settings-sign-out-everywhere-confirm", &mut cx);
    assert_eq!(ends_all(), 1);
    assert!(
        cx.debug_bounds("settings-sign-out-everywhere-confirm")
            .is_none()
    );
}

#[gpui::test]
fn the_list_says_what_the_server_lets_an_account_do(cx: &mut TestAppContext) {
    use caelum_core::{AccountEvent, Standing};
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    for (standing, says) in [
        (Standing::Suspended, true),
        (Standing::Locked, true),
        (Standing::Good, false),
    ] {
        chat.update(&mut cx, |chat, cx| {
            let event = BackendEvent::Account(AccountEvent::Standing(standing));
            chat.apply_test_event(id.clone(), event, cx);
        });
        draw(&mut cx);
        assert_eq!(cx.debug_bounds("standing").is_some(), says, "{standing:?}");
    }
}

/// Someone whose account is locked finds whom to ask, and can reach them.
#[gpui::test]
fn whom_to_turn_to_about_the_server_is_shown(cx: &mut TestAppContext) {
    use caelum_core::{
        AccountCommand, AccountEvent, ServerSupport, Standing, SupportContact, SupportRole,
    };
    let (mut cx, _app, chat, rx, _dir, id) = chat_fixture(cx);
    let tell = |event: AccountEvent, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Account(event), cx)
        });
        draw(cx);
    };
    let press = |button: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(button).expect(button).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        cx.run_until_parked();
        draw(cx);
    };
    while rx.try_recv().is_ok() {}
    tell(AccountEvent::Standing(Standing::Locked), &mut cx);
    let asked = std::iter::from_fn(|| rx.try_recv().ok()).any(|command| {
        matches!(
            command,
            BackendCommand::Account(AccountCommand::FindSupport)
        )
    });
    assert!(asked, "it asks the server");
    assert!(cx.debug_bounds("standing").is_some());
    assert!(cx.debug_bounds("standing-support").is_none());

    let support = ServerSupport {
        server: "example.org".into(),
        contacts: vec![SupportContact {
            role: SupportRole::Admin,
            address: Some("@admin:example.org".into()),
            email: Some("admin@example.org".into()),
        }],
        page: Some("https://example.org/help".into()),
    };
    tell(AccountEvent::Support(support), &mut cx);
    press("standing-support", &mut cx);
    press("support-email-0", &mut cx);
    assert_eq!(cx.opened_url().as_deref(), Some("mailto:admin@example.org"));
    press("support-page", &mut cx);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.org/help"));
    press("support-address-0", &mut cx);
    assert!(cx.debug_bounds("support-address-0").is_none(), "it closed");
    let shown = chat.read_with(&cx, |chat, _| chat.pages.previewed_person.clone());
    assert_eq!(shown.as_deref(), Some("@admin:example.org"));
}

/// Whether others see when the user is in a call is theirs to say, where the
/// server has a place for it.
#[gpui::test]
fn the_user_says_whether_their_calls_show(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.demo_settings(Some("Profile"), window, cx)
    });
    let shares = |shares: bool, cx: &mut VisualTestContext| {
        let event = BackendEvent::Account(AccountEvent::SharesCalls(shares));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let turns = |cx: &mut VisualTestContext| {
        while rx.try_recv().is_ok() {}
        press(cx, "share-calls");
        std::iter::from_fn(|| rx.try_recv().ok()).find_map(|command| match command {
            BackendCommand::Account(AccountCommand::ShareCalls(share)) => Some(share),
            _ => None,
        })
    };
    draw(&mut cx);
    assert!(shown(&mut cx, "share-calls").is_none());
    shares(true, &mut cx);
    assert_eq!(turns(&mut cx), Some(false));
    shares(false, &mut cx);
    assert_eq!(turns(&mut cx), Some(true));
}

/// A notice that the server keeps pinned shows over the list, whatever room
/// is open, until the user hides it or the server takes it back.
#[gpui::test]
fn the_list_shows_what_the_server_has_to_say(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!b:example.org".into());
    let say = |notices: &[&str], cx: &mut VisualTestContext| {
        let messages = notices.iter().enumerate().map(|(ix, body)| {
            let mut message = Message::text(format!("pinned-{ix}"), "@server:x", *body, ix as i64);
            message.event_id = Some(format!("${body}"));
            message
        });
        let event = BackendEvent::Room(RoomEvent::ServerNotices {
            conversation: room.clone(),
            messages: messages.collect(),
        });
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let says = |cx: &mut VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            let (_, message) = chat.server_notice(chat.active()?)?;
            Some(message.body.clone())
        })
    };
    let press = |button: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(button).expect("button").center();
        cx.simulate_click(at, gpui::Modifiers::default());
        cx.run_until_parked();
        draw(cx);
    };
    draw(&mut cx);
    assert!(cx.debug_bounds("server-notice").is_none());

    // One at a time, the latest first.
    say(&["full", "closing"], &mut cx);
    assert!(cx.debug_bounds("server-notice").is_some());
    assert_eq!(says(&mut cx).as_deref(), Some("closing"));
    press("server-notice-hide", &mut cx);
    assert_eq!(says(&mut cx).as_deref(), Some("full"));

    // It is shown in its room.
    while rx.try_recv().is_ok() {}
    press("server-notice-show", &mut cx);
    let open = chat.read_with(&cx, |chat, _| chat.active_conversation.clone());
    assert_eq!(open.as_ref(), Some(&room));
    let asked = std::iter::from_fn(|| rx.try_recv().ok()).any(|command| {
        matches!(
            command,
            BackendCommand::Conversation(ConversationCommand::FindMessage { conversation, message })
                if conversation == room && message == "$full"
        )
    });
    assert!(asked);

    // What the user hid stays so while the server goes on saying it.
    say(&["closing"], &mut cx);
    assert!(cx.debug_bounds("server-notice").is_none());
    say(&["full"], &mut cx);
    assert!(cx.debug_bounds("server-notice").is_some());
    say(&[], &mut cx);
    assert!(cx.debug_bounds("server-notice").is_none());
}

/// What a screen reader has of the window: the role, name and value of each
/// element, and whether it can be pressed.
fn heard(cx: &mut VisualTestContext) -> Vec<(String, String, bool)> {
    cx.simulate_accessibility_activation();
    draw(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap().values();
    nodes
        .map(|node| {
            let aria = &node["aria"];
            let text = |key: &str| aria[key].as_str().unwrap_or_default().to_owned();
            let said = match text("label") {
                label if label.is_empty() => text("value"),
                label => label,
            };
            let press = aria["on_action"]
                .as_array()
                .is_some_and(|all| all.iter().any(|a| a == "Click"));
            (text("role"), said, press)
        })
        .collect()
}

#[gpui::test]
fn a_screen_reader_says_who_wrote_what(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let mut first = Message::text("m1", "@bo:example.org", "see https://example.org/a", 1);
    first.sender_name = "Bo".into();
    let mut second = Message::text("m2", "@bo:example.org", "the butler", 2);
    second.sender_name = "Bo".into();
    second.formatted = Some({
        use caelum_core::markup::{Rich, Span, Style};
        let mut rich = Rich::plain("the butler");
        rich.blocks[0].spans.push(Span {
            range: 4..10,
            style: Style::Spoiler,
        });
        rich
    });
    let mut third = photo();
    (third.id, third.sender_name) = ("m3".into(), "Cy".into());
    third.state = MessageState::Failed;
    let reset = TimelineEvent::TimelineReset {
        conversation: ConversationId("!a:example.org".into()),
        messages: vec![first, second, third],
    };
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id, reset.into(), cx)
    });
    let nodes = heard(&mut cx);
    let messages: Vec<&str> = nodes
        .iter()
        .filter(|(role, ..)| role == "ListItem")
        .map(|(_, said, _)| said.as_str())
        .collect();
    let says = |who: &str, what: &str| {
        messages
            .iter()
            .any(|said| said.starts_with(who) && said.ends_with(what))
    };
    assert!(says("Bo, ", ": see https://example.org/a"), "{messages:?}");
    // What is hidden is not given away.
    assert!(says("Bo, ", ": the ••••••"), "{messages:?}");
    assert!(says("Cy, ", ". Not sent"), "{messages:?}");
    let has = |role: &str, name: &str| {
        nodes
            .iter()
            .any(|(r, said, press)| r == role && said == name && *press)
    };
    assert!(has("Link", "https://example.org/a"), "{nodes:?}");
    assert!(has("Button", "Show the hidden text"), "{nodes:?}");

    app.update(&mut cx, |app, cx| app.reveal("m2", cx));
    let nodes = heard(&mut cx);
    assert!(
        nodes
            .iter()
            .any(|(_, said, _)| said.ends_with(": the butler"))
    );
}

/// Tab goes round inside a dialog, and focus is back where it was after.
#[gpui::test]
fn a_dialog_keeps_the_keys_until_it_closes(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    app.update_in(&mut cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| s.focus(window, cx));
    });
    draw(&mut cx);
    let writing = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            app.composer.read(cx).focus_handle(cx).is_focused(window)
        })
    };
    assert!(writing(&mut cx));
    type Open = fn(&mut CaelumApp, &mut Window, &mut Context<CaelumApp>);
    let dialogs: [(&str, Open); 5] = [
        ("Keyboard shortcuts", |app, _, cx| {
            app.show_shortcuts(true, cx)
        }),
        ("Settings", |app, window, cx| app.open_settings(window, cx)),
        ("Go to a conversation", |app, window, cx| {
            app.open_switcher(window, cx)
        }),
        ("New room", |app, window, cx| {
            app.open_add_box(AddBox::Create, window, cx)
        }),
        ("Edit history", |app, _, cx| {
            let mut edited = Message::text("edited", "@me:example.org", "New", 1);
            edited.event_id = Some("$edited".into());
            app.chat
                .update(cx, |chat, cx| chat.show_revisions(edited, cx))
        }),
    ];
    for (name, open) in dialogs {
        app.update_in(&mut cx, |app, window, cx| {
            open(app, window, cx);
            cx.notify();
        });
        let nodes = heard(&mut cx);
        let named = nodes
            .iter()
            .any(|(role, said, _)| role == "Dialog" && said == name);
        assert!(named, "{name}: {nodes:?}");
        for keys in ["tab", "shift-tab"] {
            for _ in 0..40 {
                let inside =
                    cx.update(|window, cx| gpui_base::active_focus_trap(window, cx).is_some());
                assert!(inside, "{name}, {keys}");
                cx.simulate_keystrokes(keys);
                draw(&mut cx);
            }
        }
        cx.simulate_keystrokes("escape");
        draw(&mut cx);
        cx.executor().advance_clock(Duration::from_millis(500));
        draw(&mut cx);
        assert!(writing(&mut cx), "after {name}");
    }
}

/// The list of shortcuts opens over whatever there is, and Escape closes it
/// first.
#[gpui::test]
fn a_key_lists_the_shortcuts(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    draw(&mut cx);
    let open = |cx: &mut VisualTestContext| app.read_with(cx, |app, _| app.shortcuts);
    cx.simulate_keystrokes("ctrl-k ctrl-/");
    draw(&mut cx);
    assert!(open(&mut cx));
    assert!(cx.debug_bounds("shortcuts").is_some());
    cx.simulate_keystrokes("escape");
    assert!(!open(&mut cx));
    assert!(app.read_with(&cx, |app, _| app.switcher.shown));
    cx.simulate_keystrokes("escape");
    draw(&mut cx);

    // From a field too, and the same key closes it.
    app.update_in(&mut cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| s.focus(window, cx));
    });
    cx.simulate_keystrokes("f1");
    assert!(open(&mut cx));
    cx.simulate_keystrokes("f1");
    assert!(!open(&mut cx));
    // And from the menu.
    let items = app.update(&mut cx, |app, cx| app.account_menu(cx));
    let listed = items.iter().any(|item| {
        matches!(item, crate::widgets::MenuItem::Action { label, .. } if label == "Keyboard shortcuts")
    });
    assert!(listed);
}

/// The shortcuts work however the user got there: before anything had focus,
/// and after what had it went.
#[gpui::test]
fn shortcuts_work_when_nothing_has_focus(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    draw(&mut cx);
    let switching = |cx: &mut VisualTestContext| app.read_with(cx, |app, _| app.switcher.shown);
    cx.simulate_keystrokes("ctrl-k");
    assert!(switching(&mut cx), "before anything had focus");
    cx.simulate_keystrokes("escape");
    draw(&mut cx);
    assert!(!switching(&mut cx));

    // Going back takes the focus from the field that had it.
    app.update_in(&mut cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| s.focus(window, cx));
        app.system_back(window, cx);
    });
    draw(&mut cx);
    cx.simulate_keystrokes("ctrl-k");
    assert!(switching(&mut cx), "after going back");
    cx.simulate_keystrokes("escape");
    draw(&mut cx);

    // A field that closes with its dialog takes the focus with it.
    app.update_in(&mut cx, |app, window, cx| {
        app.open_add_box(AddBox::Contact, window, cx)
    });
    draw(&mut cx);
    app.update(&mut cx, |app, cx| {
        app.add.dialog = None;
        cx.notify();
    });
    draw(&mut cx);
    cx.simulate_keystrokes("ctrl-k");
    assert!(switching(&mut cx), "after a dialog closed");
}

/// The members an "@name" may mean are chosen from with the keyboard alone.
#[gpui::test]
fn a_member_to_mention_is_chosen_with_the_arrows(cx: &mut TestAppContext) {
    use super::composer::Suggestion;
    use caelum_core::Member;
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    let answer = |cx: &mut VisualTestContext, query: &str| {
        let members = ["Ann", "Anton", "Anya"].map(|name| {
            let id = format!("@{}:example.org", name.to_lowercase());
            Member::new(id, name)
        });
        let event = BackendEvent::Room(RoomEvent::MemberMatches {
            conversation: ConversationId("!a:example.org".into()),
            query: query.to_owned(),
            members: members.to_vec(),
        });
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    // A simulated Enter is typed as well, which the platforms leave out.
    let text = |cx: &VisualTestContext| {
        app.read_with(cx, |app, cx| {
            app.composer.read(cx).value().trim_end().to_owned()
        })
    };
    let chosen = |cx: &VisualTestContext| {
        app.read_with(cx, |app, cx| match app.chosen_suggestion(cx) {
            Some(Suggestion::Member(member)) => Some(member.name),
            _ => None,
        })
    };
    let open = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            app.set_composer(String::new(), window, cx);
            app.composer.update(cx, |s, cx| s.focus(window, cx));
        });
        draw(cx);
        cx.simulate_input("@an");
        answer(cx, "an");
    };
    open(&mut cx);
    assert!(shown(&mut cx, "mention-0").is_some());
    assert_eq!(chosen(&cx).as_deref(), Some("Ann"));
    cx.simulate_keystrokes("down");
    assert_eq!(chosen(&cx).as_deref(), Some("Anton"));
    cx.simulate_keystrokes("up up");
    assert_eq!(chosen(&cx).as_deref(), Some("Anya"), "around the end");
    cx.simulate_keystrokes("enter");
    assert_eq!(text(&cx), "Anya");
    app.read_with(&cx, |app, _| {
        assert_eq!(app.writing.along.mentions.last().unwrap().name, "Anya")
    });

    open(&mut cx);
    cx.simulate_keystrokes("down tab");
    assert_eq!(text(&cx), "Anton");

    // Closed, it stays closed for that "@", and the message is kept.
    open(&mut cx);
    cx.simulate_keystrokes("escape");
    assert_eq!(chosen(&cx), None);
    cx.simulate_input("y");
    answer(&mut cx, "any");
    assert_eq!(chosen(&cx), None);
    assert_eq!(text(&cx), "@any");
    cx.simulate_input(" @an");
    answer(&mut cx, "an");
    assert_eq!(chosen(&cx).as_deref(), Some("Ann"));
}

/// What the composer holds, after `typed` in it when it was empty.
fn typed_in_composer(cx: &mut VisualTestContext, app: &Entity<CaelumApp>, typed: &str) -> String {
    app.update_in(cx, |app, window, cx| {
        app.set_composer(String::new(), window, cx);
        app.composer.update(cx, |s, cx| s.focus(window, cx));
    });
    draw(cx);
    cx.simulate_input(typed);
    draw(cx);
    composer_text(cx, app)
}

fn composer_text(cx: &VisualTestContext, app: &Entity<CaelumApp>) -> String {
    app.read_with(cx, |app, cx| app.composer.read(cx).value().to_string())
}

/// `:sob:` becomes the emoji with its last colon, and undoing that brings the
/// text back to stay.
#[gpui::test]
fn an_emoji_can_be_written_by_its_name(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let cx = &mut cx;
    cx.update(|_, cx| bind_keys(cx));
    assert_eq!(typed_in_composer(cx, &app, "oh no :sob:"), "oh no 😭");
    chat.read_with(cx, |chat, _| assert_eq!(chat.recent_emoji()[0], "😭"));
    cx.simulate_input(" ok");
    assert_eq!(
        composer_text(cx, &app),
        "oh no 😭 ok",
        "typing goes on after it"
    );

    assert_eq!(typed_in_composer(cx, &app, ":sob:"), "😭");
    cx.simulate_keystrokes("ctrl-z");
    draw(cx);
    assert_eq!(composer_text(cx, &app), ":sob:");
    cx.simulate_input(" ");
    assert_eq!(composer_text(cx, &app), ":sob: ");

    assert_eq!(typed_in_composer(cx, &app, ":sob::+1:"), "😭👍");
    for text in [":nosuchemoji:", "`:sob:`", "at 10:30:00", "main.rs:100:"] {
        assert_eq!(typed_in_composer(cx, &app, text), text);
    }
    chat.update(cx, |chat, cx| chat.set_skin_tone(Some(5), cx));
    assert_eq!(typed_in_composer(cx, &app, ":+1:"), "👍🏿");
}

/// The emojis a ":name" may mean are offered as it is typed.
#[gpui::test]
fn emojis_are_suggested_by_name(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    let cx = &mut cx;
    cx.update(|_, cx| bind_keys(cx));
    let offered = |cx: &mut VisualTestContext| shown(cx, "emoji-suggestion-0").is_some();

    typed_in_composer(cx, &app, ":s");
    assert!(!offered(cx), "one letter may be a smiley");
    typed_in_composer(cx, &app, "well :sob");
    assert!(offered(cx));
    // A simulated Enter is typed as well, which the platforms leave out.
    cx.simulate_keystrokes("enter");
    assert_eq!(composer_text(cx, &app).trim_end(), "well 😭");
    draw(cx);
    assert!(!offered(cx));

    typed_in_composer(cx, &app, ":joy");
    cx.simulate_keystrokes("down tab");
    assert_eq!(composer_text(cx, &app), "😹 ");
    typed_in_composer(cx, &app, ":sob");
    press(cx, "emoji-suggestion-0");
    assert_eq!(composer_text(cx, &app), "😭 ");

    // Closed, it stays closed for that name, which then is left as typed.
    typed_in_composer(cx, &app, ":so");
    cx.simulate_keystrokes("escape");
    cx.simulate_input("b");
    draw(cx);
    assert!(!offered(cx));
    cx.simulate_input(": :so");
    draw(cx);
    assert!(offered(cx));
    assert_eq!(composer_text(cx, &app), ":sob: :so");
}

/// The suggestions show over the messages, which stay where they are.
#[gpui::test]
fn suggestions_do_not_move_the_messages(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let cx = &mut cx;
    let event = BackendEvent::Timeline(TimelineEvent::TimelineReset {
        conversation: ConversationId("!a:example.org".into()),
        messages: enough_to_scroll(1).collect(),
    });
    chat.update(cx, |chat, cx| chat.apply_test_event(id, event, cx));
    typed_in_composer(cx, &app, ":s");
    let before = (shown(cx, "msg-text-filler59"), shown(cx, "attach"));
    assert!(before.0.is_some() && before.1.is_some());
    cx.simulate_input("ob");
    draw(cx);
    let list = shown(cx, "emoji-suggestion-0").unwrap();
    assert_eq!(
        (shown(cx, "msg-text-filler59"), shown(cx, "attach")),
        before
    );
    assert!(list.bottom() < before.1.unwrap().top());
    // It takes the press, not the message under it.
    press(cx, "emoji-suggestion-0");
    assert_eq!(composer_text(cx, &app), "😭 ");
}

/// A room's own emoji are offered too, and go in the text by their names, as
/// it is sent with their pictures.
#[gpui::test]
fn custom_emoji_are_suggested_by_name(cx: &mut TestAppContext) {
    use caelum_core::{ImagePack, MediaCommand, PackImage};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let cx = &mut cx;
    cx.update(|_, cx| bind_keys(cx));
    while rx.try_recv().is_ok() {}
    typed_in_composer(cx, &app, ":blo");
    let mut asked = 0;
    while let Ok(command) = rx.try_recv() {
        if matches!(
            command,
            BackendCommand::Media(MediaCommand::ListImagePacks(_))
        ) {
            asked += 1;
        }
    }
    assert_eq!(asked, 1);
    let image = |shortcode: &str| PackImage {
        shortcode: shortcode.into(),
        body: shortcode.into(),
        key: format!("mxc://example.org/{shortcode}"),
        emoticon: true,
        sticker: false,
    };
    let event = BackendEvent::Media(MediaEvent::ImagePacks {
        conversation: ConversationId("!a:example.org".into()),
        packs: vec![ImagePack {
            id: "!a:example.org/blobs".into(),
            name: "Blobs".into(),
            avatar: None,
            own_avatar: false,
            usage: Default::default(),
            images: vec![image("blobcat"), image("sob")],
            can_edit: false,
            everywhere: false,
        }],
        can_create: false,
    });
    chat.update(cx, |chat, cx| chat.apply_test_event(id, event, cx));
    draw(cx);
    cx.simulate_keystrokes("tab");
    assert_eq!(composer_text(cx, &app), ":blobcat: ");
    assert_eq!(typed_in_composer(cx, &app, ":sob:"), ":sob:", "the room's");
    assert_eq!(typed_in_composer(cx, &app, ":joy:"), "😂");
}

/// On-screen keyboards mark the word being typed as not final. All of the
/// name is replaced then too.
#[gpui::test]
fn a_name_still_being_composed_is_replaced_whole(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    let (mut cx, app, _chat, _rx, _dir, _id) = chat_fixture(cx);
    let cx = &mut cx;
    cx.update(|_, cx| bind_keys(cx));
    typed_in_composer(cx, &app, "hi :");
    app.update_in(cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| {
            s.replace_and_mark_text_in_range(None, "sob", None, window, cx)
        });
    });
    draw(cx);
    press(cx, "emoji-suggestion-0");
    assert_eq!(composer_text(cx, &app), "hi 😭 ");

    // And the colon that ends it may come while it is composed.
    typed_in_composer(cx, &app, ":");
    app.update_in(cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| {
            s.replace_and_mark_text_in_range(None, "sob", None, window, cx)
        });
    });
    draw(cx);
    app.update_in(cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| {
            s.replace_text_in_range(None, "sob:", window, cx)
        });
    });
    draw(cx);
    assert_eq!(composer_text(cx, &app), "😭");
}

/// Up in an empty composer corrects the last message, as no member to
/// mention shows.
#[gpui::test]
fn up_in_an_empty_composer_edits_the_last_message(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    let mut own = Message::text("own", "@me:example.org", "Helo", 1);
    own.own = true;
    let event = BackendEvent::Timeline(TimelineEvent::TimelineReset {
        conversation: ConversationId("!a:example.org".into()),
        messages: vec![own],
    });
    chat.update(&mut cx, |chat, cx| chat.apply_test_event(id, event, cx));
    app.update_in(&mut cx, |app, window, cx| {
        app.composer.update(cx, |s, cx| s.focus(window, cx));
    });
    draw(&mut cx);
    cx.simulate_keystrokes("up");
    app.read_with(&cx, |app, cx| {
        assert_eq!(app.open.editing.as_deref(), Some("own"));
        assert_eq!(app.composer.read(cx).value().as_ref(), "Helo");
    });
}

/// A direct chat is a room, which the user can leave from the list, the
/// header's menu and its details.
#[gpui::test]
fn a_direct_chat_that_is_a_room_can_be_left(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let mut ana = Conversation::new("!ana:example.org", "Ana", ConversationKind::Direct);
    ana.peer = Some(caelum_core::PeerIdentity {
        user_id: "@ana:example.org".into(),
        trust: caelum_core::IdentityTrust::Unverified,
    });
    let direct = ana.id.clone();
    let event = BackendEvent::Room(RoomEvent::ConversationUpserted(ana.clone()));
    chat.update(&mut cx, |chat, cx| chat.apply_test_event(id, event, cx));
    let left = |rx: &async_channel::Receiver<BackendCommand>| {
        conversation_commands(rx).into_iter().any(
            |command| matches!(command, ConversationCommand::LeaveConversation { conversation, .. } if conversation == direct),
        )
    };

    let at = gpui::point(gpui::px(120.), gpui::px(200.));
    app.update(&mut cx, |app, cx| app.open_row_menu(direct.clone(), at, cx));
    press(&mut cx, "row-leave");
    let asks = app.read_with(&cx, |app, cx| app.leave_question(&ana, cx));
    assert!(asks.starts_with("Leave your chat with Ana?"), "{asks}");
    assert!(!left(&rx), "it asks first");
    press(&mut cx, "row-leave-confirm");
    assert!(left(&rx));

    app.update_in(&mut cx, |app, window, cx| {
        app.open_conversation(direct.clone(), cx);
        app.open_side(SideTab::Info, window, cx);
        app.ask_to_leave();
    });
    press(&mut cx, "info-danger-confirm");
    assert!(left(&rx));
}

/// Messages of this time that fill the window, so that no more load by
/// themselves.
fn enough_to_scroll(at: i64) -> impl Iterator<Item = Message> {
    (0..60).map(move |n| Message::text(format!("filler{n}"), "@bo:example.org", "Hm", at))
}

/// Messages too few to scroll load more by themselves, as scrolling would.
#[gpui::test]
fn history_loads_until_it_fills_the_window(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    let load = |cx: &mut VisualTestContext, count: usize, error: Option<&str>| {
        let messages = (100 - count..100)
            .map(|n| Message::text(format!("m{n}"), "@bo:example.org", "Hi", n as i64))
            .collect();
        chat.update(cx, |chat, cx| {
            let reset = TimelineEvent::TimelineReset {
                conversation: room.clone(),
                messages,
            };
            let page = TimelineEvent::HistoryPageFinished {
                conversation: room.clone(),
                thread: None,
                error: error.map(str::to_owned),
            };
            for event in [reset, page] {
                chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
            }
        });
        for _ in 0..3 {
            draw(cx);
        }
    };
    let asked = |rx: &async_channel::Receiver<BackendCommand>| {
        conversation_commands(rx)
            .iter()
            .filter(|command| matches!(command, ConversationCommand::LoadOlder(_)))
            .count()
    };
    let scroll_up = |cx: &mut VisualTestContext| {
        let position = app
            .read_with(cx, |app, _| app.messages.list.viewport_bounds())
            .center();
        cx.simulate_event(gpui::ScrollEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(40.))),
            ..Default::default()
        });
        draw(cx);
    };
    load(&mut cx, 1, None);
    assert_eq!(asked(&rx), 1);
    load(&mut cx, 2, None);
    assert_eq!(asked(&rx), 1, "goes on while there is room");
    // Pages may bring nothing, as without a connection.
    load(&mut cx, 2, None);
    assert_eq!(asked(&rx), 1);
    load(&mut cx, 2, None);
    assert_eq!(asked(&rx), 1);
    load(&mut cx, 2, None);
    assert_eq!(asked(&rx), 0, "but not forever");
    // The user can still ask, though there is nothing to scroll.
    scroll_up(&mut cx);
    assert_eq!(asked(&rx), 1);
    load(&mut cx, 3, Some("No connection"));
    assert_eq!(asked(&rx), 0, "a failure is not repeated");
    chat.update(&mut cx, |chat, _| chat.error = None);
    load(&mut cx, 80, None);
    assert_eq!(asked(&rx), 0, "they fill the window");
    // At the start there are no more.
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::HistoryExhausted(room.clone());
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
    });
    load(&mut cx, 1, None);
    scroll_up(&mut cx);
    assert_eq!(asked(&rx), 0);
}

/// A room whose messages the user has not read, `read` of them on top. The
/// backend says what was read as it opens, as Matrix does.
fn unread_room(
    app: &Entity<CaelumApp>,
    chat: &Entity<ChatState>,
    id: &AccountId,
    (read, unread): (usize, usize),
    cx: &mut VisualTestContext,
) {
    let room = ConversationId("!b:example.org".into());
    let messages = (0..read + unread).map(|n| {
        let mut m = Message::text(format!("m{n}"), "@bo:example.org", format!("Line {n}"), 0);
        // Apart enough to have a header each.
        m.timestamp_ms = n as i64 * 600_000;
        m.event_id = Some(format!("$m{n}"));
        m
    });
    let messages: Vec<_> = messages.collect();
    chat.update(cx, |chat, cx| {
        let mut listed = Conversation::new("!b:example.org", "B", ConversationKind::Group);
        listed.unread = unread as u64;
        let event = BackendEvent::Room(RoomEvent::ConversationUpserted(listed));
        chat.apply_test_event(id.clone(), event, cx);
    });
    app.update(cx, |app, cx| app.open_conversation(room.clone(), cx));
    cx.run_until_parked();
    chat.update(cx, |chat, cx| {
        for event in [
            TimelineEvent::ReadUpTo {
                conversation: room.clone(),
                thread: None,
                event_id: Some(format!("$m{}", read as i64 - 1)),
            },
            TimelineEvent::TimelineReset {
                conversation: room.clone(),
                messages,
            },
            TimelineEvent::HistoryPageFinished {
                conversation: room.clone(),
                thread: None,
                error: None,
            },
        ] {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
        }
    });
    for _ in 0..3 {
        draw(cx);
    }
}

#[gpui::test]
fn the_first_unread_message_is_a_press_away(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let top = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| app.messages.list.logical_scroll_top().item_ix)
    };
    unread_room(&app, &chat, &id, (10, 60), &mut cx);
    let above = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.messages.unread_above());
    assert_eq!(above(&cx), Some(60));
    press(&mut cx, "jump-to-unread");
    assert_eq!(top(&cx), 10);
    draw(&mut cx);
    assert_eq!(above(&cx), None);
    assert!(shown(&mut cx, "jump-to-unread").is_none());
    // The way back shows without scrolling first.
    draw(&mut cx);
    press(&mut cx, "jump-to-latest");
    assert!(app.read_with(&cx, |app, _| app.messages.list.is_following_tail()));
}

/// A list at its end follows it, and must let go to show another message.
#[gpui::test]
fn a_message_is_gone_to_from_the_end(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (70, 0), &mut cx);
    let go = |row: usize, cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            let message = app.messages.shown[row].clone();
            app.go_to(&message, cx);
        });
        // What the first frame changes shows in the next.
        draw(cx);
        draw(cx);
    };
    let follows =
        |cx: &VisualTestContext| app.read_with(cx, |app, _| app.messages.list.is_following_tail());
    let last = |cx: &mut VisualTestContext| shown(cx, "msg-content-m69").map(|b| b.top());
    assert!(follows(&cx));
    let end = last(&mut cx).expect("the newest shows");

    // One in sight already stays where it is, and so does the list.
    go(68, &mut cx);
    assert!(follows(&cx));
    assert_eq!(last(&mut cx), Some(end));

    go(10, &mut cx);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.messages.list.logical_scroll_top().item_ix, 10);
        assert_eq!(app.open.jumped.as_deref(), Some("m10"));
    });
    assert!(!follows(&cx));

    // Again, once the user is back at the end.
    press(&mut cx, "jump-to-latest");
    assert!(follows(&cx));
    go(20, &mut cx);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.messages.list.logical_scroll_top().item_ix, 20);
    });
}

#[gpui::test]
fn no_button_leads_to_unread_messages_that_show(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (10, 2), &mut cx);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.messages.unread_row(), Some(10));
        assert_eq!(app.messages.unread_above(), None);
    });
    assert!(shown(&mut cx, "jump-to-unread").is_none());
}

/// A server may still count messages as unread that the user answered.
#[gpui::test]
fn no_button_leads_to_messages_the_user_answered(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (0, 3), &mut cx);
    let above = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.messages.unread_above());
    let room = ConversationId("!b:example.org".into());
    let arrive = |cx: &mut VisualTestContext, answered: bool| {
        let conversation = room.clone();
        let mut messages = vec![Message::text(
            "n1",
            "@bo:example.org",
            "Tea?\n".repeat(200),
            1,
        )];
        if answered {
            let mut own = Message::text("n2", "@me:example.org", "Yes", 2);
            own.own = true;
            messages.push(own);
        }
        chat.update(cx, |chat, cx| {
            for event in [
                TimelineEvent::ReadUpTo {
                    conversation: conversation.clone(),
                    thread: None,
                    event_id: Some("$gone".into()),
                },
                TimelineEvent::TimelineReset {
                    conversation: conversation.clone(),
                    messages,
                },
                TimelineEvent::HistoryPageFinished {
                    conversation,
                    thread: None,
                    error: None,
                },
            ] {
                chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
            }
        });
        for _ in 0..3 {
            draw(cx);
        }
    };
    let open = |cx: &mut VisualTestContext, answered: bool| {
        chat.update(cx, |chat, cx| {
            let mut listed = Conversation::new("!b:example.org", "B", ConversationKind::Group);
            listed.unread = 5;
            chat.close_conversation(cx);
            let event = BackendEvent::Room(RoomEvent::ConversationUpserted(listed));
            chat.apply_test_event(id.clone(), event, cx);
        });
        app.update(cx, |app, cx| app.open_conversation(room.clone(), cx));
        cx.run_until_parked();
        arrive(cx, answered);
    };
    open(&mut cx, true);
    assert_eq!(above(&cx), None);
    assert!(shown(&mut cx, "jump-to-unread").is_none());

    // Answering ends the search for them.
    open(&mut cx, false);
    assert_eq!(above(&cx), Some(5));
    press(&mut cx, "jump-to-unread");
    assert!(app.read_with(&cx, |app, _| app.open.seeks_unread));
    while rx.try_recv().is_ok() {}
    arrive(&mut cx, true);
    assert!(!app.read_with(&cx, |app, _| app.open.seeks_unread));
    let loads =
        |command: &ConversationCommand| matches!(command, ConversationCommand::LoadOlder(_));
    assert!(!conversation_commands(&rx).iter().any(loads));
}

/// Unread messages that are not all loaded load as the user goes to them.
#[gpui::test]
fn unread_messages_load_to_be_gone_to(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (0, 60), &mut cx);
    let room = ConversationId("!b:example.org".into());
    let above = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.messages.unread_above());
    // What was read is not among them, nor something of the user's own.
    chat.update(&mut cx, |chat, cx| {
        let mut listed = Conversation::new("!b:example.org", "B", ConversationKind::Group);
        listed.unread = 90;
        chat.close_conversation(cx);
        let event = BackendEvent::Room(RoomEvent::ConversationUpserted(listed));
        chat.apply_test_event(id.clone(), event, cx);
    });
    app.update(&mut cx, |app, cx| app.open_conversation(room.clone(), cx));
    cx.run_until_parked();
    let messages = |from: usize| -> Vec<Message> {
        let one = |n: usize| {
            let at = n as i64 * 600_000;
            let mut m = Message::text(format!("n{n}"), "@bo:example.org", format!("{n}"), at);
            m.event_id = Some(format!("$n{n}"));
            m
        };
        (from..100).map(one).collect()
    };
    let load = |cx: &mut VisualTestContext, from: usize| {
        chat.update(cx, |chat, cx| {
            let conversation = room.clone();
            let (thread, error) = (None, None);
            let events = [
                TimelineEvent::ReadUpTo {
                    conversation: conversation.clone(),
                    thread: None,
                    event_id: Some("$n9".into()),
                },
                TimelineEvent::TimelineReset {
                    conversation: conversation.clone(),
                    messages: messages(from),
                },
                TimelineEvent::HistoryPageFinished {
                    conversation,
                    thread,
                    error,
                },
            ];
            for event in events {
                chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
            }
        });
        for _ in 0..3 {
            draw(cx);
        }
    };
    load(&mut cx, 50);
    assert_eq!(above(&cx), Some(90));
    while rx.try_recv().is_ok() {}
    press(&mut cx, "jump-to-unread");
    let asked = |rx: &async_channel::Receiver<BackendCommand>| {
        conversation_commands(rx)
            .iter()
            .filter(|command| matches!(command, ConversationCommand::LoadOlder(_)))
            .count()
    };
    assert_eq!(asked(&rx), 1);
    load(&mut cx, 20);
    assert_eq!(asked(&rx), 1, "goes on until they are all there");
    load(&mut cx, 0);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.messages.list.logical_scroll_top().item_ix, 10);
        assert!(!app.open.seeks_unread);
    });
    assert_eq!(above(&cx), None);
}

#[gpui::test]
fn a_quote_leads_to_the_message_it_is_of(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = ConversationId("!a:example.org".into());
    let mut answer = Message::text("reply", "@bo:example.org", "Yes", 100);
    answer.mentions_user = true;
    answer.reply_to = Some(caelum_core::ReplyPreview {
        id: Some("1".into()),
        sent_ms: None,
        sender_name: "Ana".into(),
        body: "Is it on?".into(),
    });
    let load = |cx: &mut VisualTestContext, mut messages: Vec<Message>| {
        messages.splice(0..0, enough_to_scroll(0));
        chat.update(cx, |chat, cx| {
            let (conversation, thread, error) = (room.clone(), None, None);
            let reset = TimelineEvent::TimelineReset {
                conversation: conversation.clone(),
                messages,
            };
            let page = TimelineEvent::HistoryPageFinished {
                conversation,
                thread,
                error,
            };
            for event in [reset, page] {
                chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
            }
        });
        draw(cx);
    };
    load(&mut cx, vec![answer.clone()]);
    assert!(shown(&mut cx, "mentions-user-reply").is_some());
    while rx.try_recv().is_ok() {}
    press(&mut cx, "reply-to-reply");
    assert!(
        conversation_commands(&rx)
            .iter()
            .any(|command| matches!(command, ConversationCommand::LoadOlder(_)))
    );
    let original = Message::text("1", "@ana:example.org", "Is it on?", 0);
    load(&mut cx, vec![original, answer]);
    app.read_with(&cx, |app, _| {
        assert_eq!(app.open.jumped.as_deref(), Some("1"));
        assert!(app.open.seeking.is_none());
    });
}

/// Moves the pointer over the shown text of a message.
fn point_at_message(cx: &mut VisualTestContext, id: &str) {
    draw(cx);
    let content = format!("msg-content-{id}");
    let at = shown(cx, &content).expect("the message shows").center();
    cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
    draw(cx);
}

#[gpui::test]
fn the_message_under_the_pointer_has_buttons(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (4, 0), &mut cx);
    assert!(shown(&mut cx, "bar-reply-m2").is_none());
    point_at_message(&mut cx, "m2");
    let bar = shown(&mut cx, "bar-reply-m2").expect("its buttons show");
    assert!(shown(&mut cx, "bar-reply-m1").is_none());
    // They reach over the message above, and stay while the pointer is there.
    let row = shown(&mut cx, "msg-content-m2").unwrap();
    let at = gpui::point(bar.center().x, bar.top() + px(2.));
    assert!(at.y < row.top(), "{at:?} {row:?}");
    cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
    draw(&mut cx);
    press(&mut cx, "bar-reply-m2");
    let answers = app.read_with(&cx, |app, _| {
        app.writing
            .along
            .replying_to
            .as_ref()
            .map(|(id, _)| id.clone())
    });
    assert_eq!(answers.as_deref(), Some("$m2"));
    assert!(shown(&mut cx, "bar-reply-m2").is_none());

    point_at_message(&mut cx, "m1");
    press(&mut cx, "bar-more-m1");
    app.read_with(&cx, |app, _| assert!(app.menu_open_for("m1")));
    assert!(
        shown(&mut cx, "bar-more-m1").is_none(),
        "the menu has them all"
    );
}

#[gpui::test]
fn the_buttons_of_the_top_message_are_in_sight(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (60, 0), &mut cx);
    app.update(&mut cx, |app, cx| {
        app.messages.list.scroll_to(gpui::ListOffset {
            item_ix: 20,
            offset_in_item: px(20.),
        });
        cx.notify();
    });
    point_at_message(&mut cx, "m20");
    let bar = shown(&mut cx, "bar-reply-m20").expect("its buttons show");
    let list = app.read_with(&cx, |app, _| app.messages.list.viewport_bounds());
    assert!(bar.top() >= list.top(), "{bar:?} {list:?}");
}

#[gpui::test]
fn pulling_a_message_aside_answers_it(cx: &mut TestAppContext) {
    use gpui::TouchPhase::{Ended, Moved, Started};
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (4, 0), &mut cx);
    let answers = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| {
            app.writing
                .along
                .replying_to
                .as_ref()
                .map(|(id, _)| id.clone())
        })
    };
    let at = shown(&mut cx, "msg-content-m2").unwrap().center();
    let pull = |cx: &mut VisualTestContext, phase, x: f32, y: f32| {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(x), gpui::px(y))),
            touch_phase: phase,
            source: gpui::ScrollSource::Touch,
            ..Default::default()
        });
        draw(cx);
    };
    // Not far enough, up, and back again.
    for by in [&[(20., 0.)][..], &[(0., 80.)], &[(90., 0.), (-80., 0.)]] {
        for (ix, &(x, y)) in by.iter().enumerate() {
            pull(&mut cx, if ix == 0 { Started } else { Moved }, x, y);
        }
        pull(&mut cx, Ended, 0., 0.);
        assert_eq!(answers(&cx), None);
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    let place = shown(&mut cx, "msg-content-m2").unwrap().left();
    pull(&mut cx, Started, 20., 0.);
    pull(&mut cx, Moved, 40., 0.);
    assert!(shown(&mut cx, "pulled-to-answer").is_some());
    assert!(shown(&mut cx, "msg-content-m2").unwrap().left() > place);
    pull(&mut cx, Ended, 0., 0.);
    assert_eq!(answers(&cx).as_deref(), Some("$m2"));
    // The rest of its speed moves nothing, and it goes back to its place.
    pull(&mut cx, Moved, 50., 0.);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    draw(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.open.pulled.is_none()));
    assert_eq!(shown(&mut cx, "msg-content-m2").unwrap().left(), place);
}

/// Files, the message replied to and who is mentioned wait with the text
/// while another conversation is open.
#[gpui::test]
fn what_goes_along_with_a_draft_waits_with_it(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (4, 0), &mut cx);
    let [a, b] = ["!a:example.org", "!b:example.org"].map(|id| ConversationId(id.into()));
    let open = |cx: &mut VisualTestContext, to: &ConversationId| {
        app.update(cx, |app, cx| app.open_conversation(to.clone(), cx));
        cx.run_until_parked();
        draw(cx);
    };
    let file = dir.path().join("plan.txt");
    std::fs::write(&file, b"plan").unwrap();
    let message = app.read_with(&cx, |app, _| app.messages.find("m1").cloned().unwrap());
    let bo = caelum_core::Member {
        id: "@bo:example.org".into(),
        name: "Bo".into(),
        avatar: None,
        power: 0,
        membership: caelum_core::Membership::Joined,
        serves: false,
        reason: None,
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.attach_paths(std::slice::from_ref(&file), cx);
        app.reply_to(&message, window, cx);
        app.writing.along.mentions.push(bo.clone());
    });
    open(&mut cx, &a);
    app.read_with(&cx, |app, cx| {
        assert!(app.writing.along.attached.is_empty());
        assert!(app.writing.along.replying_to.is_none());
        assert!(app.writing.along.mentions.is_empty());
        let key = (id.clone(), b.clone(), None);
        assert_eq!(app.chat.read(cx).draft(&key), None, "it has no text");
        let waits = app
            .writing
            .set_aside
            .get(&key)
            .and_then(|along| along.waits());
        assert_eq!(waits.as_deref(), Some("1 file"));
    });
    open(&mut cx, &b);
    while rx.try_recv().is_ok() {}
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("Bo, look".into(), window, cx);
        app.send(window, cx);
    });
    let sent = std::iter::from_fn(|| rx.try_recv().ok()).find_map(|command| match command {
        BackendCommand::Message(MessageCommand::SendFile {
            path,
            caption,
            reply_to,
            mentions,
            ..
        }) => Some((path, caption, reply_to, mentions)),
        _ => None,
    });
    let (path, caption, reply_to, mentions) = sent.expect("the file is sent");
    assert_eq!((path, caption.as_str()), (file, "Bo, look"));
    // By the event, as the message may have another id by now.
    assert_eq!(reply_to.as_deref(), Some("$m1"));
    assert_eq!(mentions, [bo]);
    open(&mut cx, &a);
    open(&mut cx, &b);
    app.read_with(&cx, |app, _| assert!(app.writing.along.attached.is_empty()));
}

/// Correcting a message puts what was being written aside, reply and all.
#[gpui::test]
fn an_edit_leaves_the_reply_being_written(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    unread_room(&app, &chat, &id, (4, 0), &mut cx);
    let [one, two] =
        ["m1", "m2"].map(|m| app.read_with(&cx, |app, _| app.messages.find(m).cloned().unwrap()));
    app.update_in(&mut cx, |app, window, cx| {
        app.reply_to(&one, window, cx);
        app.set_composer("half".into(), window, cx);
        app.start_editing(&two, window, cx);
    });
    draw(&mut cx);
    assert!(shown(&mut cx, "cancel-reply").is_none());
    app.update_in(&mut cx, |app, window, cx| app.cancel_editing(window, cx));
    draw(&mut cx);
    assert!(shown(&mut cx, "cancel-reply").is_some());
    app.read_with(&cx, |app, cx| {
        assert_eq!(app.composer.read(cx).value().as_ref(), "half");
    });
}

#[gpui::test]
fn a_conversation_says_when_the_account_is_offline(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    let tell = |cx: &mut VisualTestContext, event| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        cx.run_until_parked();
        draw(cx);
    };
    let wait = |cx: &mut VisualTestContext, seconds| {
        cx.executor().advance_clock(Duration::from_secs(seconds));
        cx.run_until_parked();
        draw(cx);
    };
    let lost = || BackendEvent::Disconnected("the server cannot be reached".into());
    // Not for a moment only.
    tell(&mut cx, lost());
    wait(&mut cx, 1);
    assert!(shown(&mut cx, "offline-bar").is_none());
    tell(&mut cx, BackendEvent::Status(String::new()));
    wait(&mut cx, 5);
    assert!(shown(&mut cx, "offline-bar").is_none());

    tell(&mut cx, lost());
    // Failing to connect again does not start the wait anew.
    wait(&mut cx, 2);
    tell(&mut cx, lost());
    wait(&mut cx, 2);
    assert!(shown(&mut cx, "offline-bar").is_some());
    tell(&mut cx, BackendEvent::Status("Connecting…".into()));
    assert!(shown(&mut cx, "offline-bar").is_some());
    tell(&mut cx, BackendEvent::Status(String::new()));
    assert!(shown(&mut cx, "offline-bar").is_none());

    // Signing in again has a place of its own.
    tell(
        &mut cx,
        BackendEvent::SessionEnded(caelum_core::SessionEnd::DeviceKept),
    );
    wait(&mut cx, 5);
    assert!(shown(&mut cx, "offline-bar").is_none());
}

#[gpui::test]
fn the_dialog_that_creates_a_room_waits_for_it(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let tell = |cx: &mut VisualTestContext, event: RoomEvent| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), event.into(), cx)
        });
        cx.run_until_parked();
        draw(cx);
    };
    let typed = |cx: &VisualTestContext| {
        app.read_with(cx, |app, cx| {
            (
                app.fields.create_name.read(cx).value().to_string(),
                app.fields.create_invite.read(cx).value().to_string(),
            )
        })
    };
    let cats = ("Cats".to_owned(), "@bo:example.org".to_owned());
    app.update_in(&mut cx, |app, window, cx| {
        app.open_add_box(AddBox::Create, window, cx);
        for (field, text) in [
            (&app.fields.create_name, "Cats"),
            (&app.fields.create_invite, "@bo:example.org"),
        ] {
            field.update(cx, |s, cx| s.set_value(text, window, cx));
        }
    });
    draw(&mut cx);
    press(&mut cx, "add-box-submit");
    // It is asked for once.
    draw(&mut cx);
    app.update_in(&mut cx, |app, window, cx| app.submit_create(window, cx));
    assert_eq!(room_commands(&rx).len(), 1);
    assert!(shown(&mut cx, "add-box-submit").is_some());

    let why = "the server says “no such user”".to_owned();
    tell(&mut cx, RoomEvent::NotReady(why));
    assert!(shown(&mut cx, "add-box-failed").is_some());
    assert_eq!(typed(&cx), cats);
    assert!(chat.read_with(&cx, |chat, _| chat.error.is_none()));

    press(&mut cx, "add-box-submit");
    draw(&mut cx);
    assert_eq!(room_commands(&rx).len(), 1);
    assert!(shown(&mut cx, "add-box-failed").is_none());
    let b = ConversationId("!b:example.org".into());
    tell(&mut cx, RoomEvent::ConversationReady(b.clone()));
    assert!(shown(&mut cx, "add-box-submit").is_none());
    assert_eq!(typed(&cx), Default::default());
    chat.read_with(&cx, |chat, _| {
        assert_eq!(chat.active_conversation.as_ref(), Some(&b))
    });

    // Without the dialog, the window says it.
    tell(&mut cx, RoomEvent::NotReady("no".into()));
    assert!(chat.read_with(&cx, |chat, _| chat.error.is_some()));
}

#[gpui::test]
fn a_room_looked_up_leads_back_to_what_was_typed(cx: &mut TestAppContext) {
    let (mut cx, app, _chat, rx, _dir, _id) = chat_fixture(cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_add_box(AddBox::Room, window, cx);
        app.fields
            .join
            .update(cx, |s, cx| s.set_value("#cats:example.org", window, cx));
        app.submit_add_box(window, cx);
    });
    draw(&mut cx);
    // What the server says of the room shows alone.
    assert!(shown(&mut cx, "add-box-submit").is_none());
    press(&mut cx, "preview-cancel");
    draw(&mut cx);
    assert!(shown(&mut cx, "add-box-submit").is_some());
    app.read_with(&cx, |app, cx| {
        assert_eq!(app.fields.join.read(cx).value(), "#cats:example.org");
    });
    // Joining goes on in the dialog.
    press(&mut cx, "add-box-submit");
    draw(&mut cx);
    press(&mut cx, "preview-join");
    draw(&mut cx);
    app.read_with(&cx, |app, _| {
        assert!(matches!(app.add.asked, super::add::Asked::Waiting(_)));
    });
    assert!(shown(&mut cx, "add-box-submit").is_some());
    assert!(matches!(
        room_commands(&rx).last(),
        Some(RoomCommand::Join { .. })
    ));
}

#[gpui::test]
fn the_detailed_list_gives_rooms_two_lines(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    let a = "conv-!a:example.org";
    draw(&mut cx);
    let before = shown(&mut cx, a).unwrap().size.height;
    chat.update(&mut cx, |chat, cx| {
        let mut room = chat.account(&id).unwrap().conversations.items()[0].clone();
        room.last_message = Some("Bo: See you at 3?".into());
        room.last_activity_ms = Some(chrono::Local::now().timestamp_millis());
        chat.apply_test_event(id.clone(), RoomEvent::ConversationUpserted(room).into(), cx);
        chat.set_detailed_list(true, cx);
    });
    cx.run_until_parked();
    draw(&mut cx);
    let row = shown(&mut cx, a).unwrap();
    assert!(row.size.height > before, "{row:?} {before:?}");
    // The rows below make room for it.
    let next = shown(&mut cx, "conv-!b:example.org").unwrap();
    assert!(
        next.top() >= row.bottom() || row.top() >= next.bottom(),
        "{row:?} {next:?}"
    );
}

/// A window locked with a password, or with what unlocks the device, which
/// answers as `answers` says.
struct Locked {
    app: Entity<CaelumApp>,
    chat: Entity<ChatState>,
    cx: VisualTestContext,
    /// How often the device was asked.
    asked: Rc<std::cell::Cell<usize>>,
    answers: async_channel::Sender<crate::DeviceAnswer>,
    camera: async_channel::Sender<crate::CameraShows>,
    camera_closed: Rc<std::cell::Cell<bool>>,
    dir: tempfile::TempDir,
}

fn lockable(password: Option<&str>, cx: &mut TestAppContext) -> Locked {
    let dir = tempfile::tempdir().unwrap();
    if let Some(password) = password {
        let mut lock = caelum_core::AppLock::load(dir.path());
        lock.use_password(password).unwrap();
    }
    lockable_in(dir, password.is_none(), cx)
}

/// With the lock kept in `dir`, on a `device` that can ask or one that cannot.
fn lockable_in(dir: tempfile::TempDir, device: bool, cx: &mut TestAppContext) -> Locked {
    cx.update(gpui_base::init);
    let storage = Storage::new(dir.path(), false).unwrap();
    let chat = cx.new(|cx| ChatState::new(storage, cx));
    let asked = Rc::new(std::cell::Cell::new(0));
    let (answers, answer) = async_channel::unbounded();
    let count = asked.clone();
    let (camera, shows) = async_channel::unbounded();
    let camera_closed = Rc::new(std::cell::Cell::new(false));
    let closed = camera_closed.clone();
    let hooks = PlatformHooks {
        audio: Some(Rc::new(DummyAudio::default())),
        qr_scanner: Some(crate::QrScanner {
            open: std::sync::Arc::new(|| Ok(())),
            scanned: async_channel::unbounded().1,
            view: Some(crate::CameraView {
                shows,
                close: Rc::new(move || closed.set(true)),
            }),
            is_there: None,
        }),
        device_lock: device.then(|| crate::DeviceLock {
            asks_for: "a test",
            ask: Rc::new(move |_| {
                count.set(count.get() + 1);
                answer.clone()
            }),
        }),
        ..Default::default()
    };
    let mut view = None;
    let window = cx.add_window(|window, cx| {
        let app = cx.new(|cx| CaelumApp::new(chat.clone(), hooks, window, cx));
        view = Some(app.clone());
        gpui_base::Root::new(app, window, cx)
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    chat.update(&mut cx, |chat, cx| {
        chat.add_demo_account(Protocol::Matrix, "@me:example.org", vec![], cx);
    });
    cx.update(|window, _| window.activate_window());
    let mut locked = Locked {
        app: view.unwrap(),
        chat,
        cx,
        asked,
        answers,
        camera,
        camera_closed,
        dir,
    };
    locked.draw();
    locked
}

impl Locked {
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        self.cx.run_until_parked();
    }

    /// Leaves the app for a while and comes back.
    fn away(&mut self, seconds: u64) {
        self.cx.deactivate_window();
        self.cx
            .executor()
            .advance_clock(Duration::from_secs(seconds));
        self.draw();
        self.cx.update(|window, _| window.activate_window());
        self.draw();
    }

    fn is_locked(&mut self) -> bool {
        let locked = self.chat.read_with(&self.cx, |chat, _| chat.locked());
        // Nothing of the app is drawn while it is.
        assert_eq!(self.cx.debug_bounds("unlock").is_some(), locked);
        locked
    }

    fn unlock(&mut self, password: &str) {
        self.app.update_in(&mut self.cx, |app, window, cx| {
            app.lock
                .password
                .update(cx, |s, cx| s.set_value(password.to_owned(), window, cx));
            app.try_unlock(window, cx);
        });
        self.draw();
    }

    fn toggle(&mut self) {
        self.app.update_in(&mut self.cx, |app, window, cx| {
            app.settings
                .update(cx, |panel, cx| panel.toggle_lock(window, cx))
        });
        self.draw();
    }

    fn answer(&mut self, answer: crate::DeviceAnswer) {
        self.answers.try_send(answer).unwrap();
        self.draw();
    }
}

#[gpui::test]
fn a_password_unlocks_the_app_at_the_start_and_after_a_while(cx: &mut TestAppContext) {
    let mut it = lockable(Some("open sesame"), cx);
    assert!(it.is_locked());
    assert!(
        it.app
            .read_with(&it.cx, |app, cx| app.back_target(cx).is_none())
    );
    it.unlock("open barley");
    assert!(it.is_locked());
    it.unlock("open sesame");
    assert!(!it.is_locked());
    it.away(14);
    assert!(!it.is_locked());
    it.away(16);
    assert!(it.is_locked());
    it.unlock("open sesame");
    assert!(!it.is_locked());

    // It locks by itself, not only once the user is back.
    it.cx.deactivate_window();
    it.cx.executor().advance_clock(Duration::from_secs(16));
    it.draw();
    assert!(it.is_locked());
}

#[gpui::test]
fn the_device_unlocks_the_app(cx: &mut TestAppContext) {
    use crate::DeviceAnswer::*;
    let mut it = lockable(None, cx);
    it.away(60);
    assert!(!it.is_locked(), "it is off until turned on");
    it.toggle();
    it.answer(Refused(None));
    it.away(60);
    assert!(!it.is_locked());
    it.toggle();
    it.answer(Unlocked);
    assert_eq!(it.asked.get(), 2);
    it.away(16);
    assert!(it.is_locked());
    assert_eq!(it.asked.get(), 3);

    // Turned down, it does not ask again until the user wants it to.
    it.answer(Refused(None));
    it.draw();
    assert!(it.is_locked());
    assert_eq!(it.asked.get(), 3);
    it.unlock("");
    assert_eq!(it.asked.get(), 4);
    it.answer(Refused(Some("busy".into())));
    // Or comes back.
    it.away(1);
    assert!(it.is_locked());
    assert_eq!(it.asked.get(), 5);
    it.answer(Unlocked);
    assert!(!it.is_locked());

    it.toggle();
    it.answer(Unlocked);
    it.away(60);
    assert!(!it.is_locked());
}

#[gpui::test]
fn a_device_without_a_lock_takes_a_password(cx: &mut TestAppContext) {
    let mut it = lockable(None, cx);
    it.toggle();
    it.answer(crate::DeviceAnswer::NotSetUp);
    let settings = it.app.read_with(&it.cx, |app, _| app.settings.clone());
    assert!(settings.read_with(&it.cx, |panel, _| panel.asks_for_lock_password()));
    let mut submit = |fields: [&str; 3]| {
        settings.update_in(&mut it.cx, |panel, window, cx| {
            panel.try_lock(fields, window, cx)
        })
    };
    assert!(submit(["", "abc", "abc"]).is_err());
    assert!(submit(["", "abcd", "abce"]).is_err());
    assert!(submit(["", "abcd", "abcd"]).is_ok());
    it.away(16);
    assert!(it.is_locked());
    it.unlock("abcd");
    assert!(!it.is_locked());

    // Turning it off takes the password too.
    it.toggle();
    let mut submit = |current: &str| {
        settings.update_in(&mut it.cx, |panel, window, cx| {
            panel.try_lock([current, "", ""], window, cx)
        })
    };
    assert!(submit("wrong").is_err());
    assert!(submit("abcd").is_ok());
    it.away(60);
    assert!(!it.is_locked());
}

#[gpui::test]
fn only_coming_back_has_the_device_ask_again(cx: &mut TestAppContext) {
    use crate::DeviceAnswer::*;
    let mut it = lockable(None, cx);
    it.toggle();
    it.answer(Unlocked);
    it.away(16);
    assert_eq!(it.asked.get(), 2);

    // The dialog has the focus until after it was turned down, and the chats
    // change meanwhile.
    it.cx.deactivate_window();
    it.answer(Refused(None));
    it.chat.update(&mut it.cx, |_, cx| cx.notify());
    it.draw();
    it.cx.update(|window, _| window.activate_window());
    it.draw();
    assert_eq!(it.asked.get(), 2, "it was only just turned down");

    // The user leaves as it asks, which the system or they end.
    for (at, answer) in [Interrupted, Refused(None)].into_iter().enumerate() {
        it.unlock("");
        assert_eq!(it.asked.get(), 3 + 2 * at);
        it.cx.deactivate_window();
        it.answer(answer);
        it.cx.executor().advance_clock(Duration::from_secs(5));
        it.cx.update(|window, _| window.activate_window());
        it.draw();
        assert_eq!(it.asked.get(), 4 + 2 * at);
        // In front, it does not ask over and over.
        it.answer(Interrupted);
        it.chat.update(&mut it.cx, |_, cx| cx.notify());
        it.draw();
        assert_eq!(it.asked.get(), 4 + 2 * at);
    }
    assert!(it.is_locked());
}

#[gpui::test]
fn a_device_that_cannot_ask_takes_a_password_but_does_not_unlock(cx: &mut TestAppContext) {
    use crate::DeviceAnswer::*;
    let mut it = lockable(None, cx);
    it.toggle();
    it.answer(Unavailable("no reader".into()));
    let settings = it.app.read_with(&it.cx, |app, _| app.settings.clone());
    assert!(settings.read_with(&it.cx, |panel, _| panel.asks_for_lock_password()));
    // Closes the form again.
    it.toggle();
    it.toggle();
    it.answer(Unlocked);
    it.away(16);
    it.answer(Unavailable("no reader".into()));
    assert!(it.is_locked());
}

#[gpui::test]
fn a_damaged_lock_stays_locked(cx: &mut TestAppContext) {
    use crate::DeviceAnswer::*;
    let damaged = || {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("app-lock.json"), "{").unwrap();
        dir
    };
    // Nothing can ask, until the file is gone.
    let mut it = lockable_in(damaged(), false, cx);
    assert!(it.is_locked());
    it.unlock("");
    assert!(it.is_locked());
    std::fs::remove_file(it.dir.path().join("app-lock.json")).unwrap();
    it.unlock("");
    assert!(!it.is_locked());

    let mut it = lockable_in(damaged(), true, cx);
    it.answer(NotSetUp);
    assert!(it.is_locked(), "a password may have locked it");
    it.unlock("");
    it.answer(Unlocked);
    assert!(!it.is_locked());
}

#[gpui::test]
fn locking_stops_the_microphone_and_the_camera(cx: &mut TestAppContext) {
    let mut it = lockable(Some("open sesame"), cx);
    it.unlock("open sesame");
    it.chat.update(&mut it.cx, |chat, cx| {
        let room = Conversation::new("!a:example.org", "Ann", ConversationKind::Direct);
        let id = chat.active_account.clone().unwrap();
        chat.apply_test_event(id, RoomEvent::ConversationUpserted(room).into(), cx);
        chat.open_conversation(ConversationId("!a:example.org".into()), cx);
    });
    it.draw();
    it.app.update(&mut it.cx, |app, cx| app.start_recording(cx));
    it.camera.try_send(crate::CameraShows::Starting).unwrap();
    it.cx.run_until_parked();
    assert!(it.app.read_with(&it.cx, |app, _| app.media.recording()));
    it.cx.deactivate_window();
    it.cx.executor().advance_clock(Duration::from_secs(16));
    it.draw();
    assert!(it.is_locked());
    assert!(!it.app.read_with(&it.cx, |app, _| app.media.recording()));
    assert!(it.camera_closed.get());
    // As it closes, the password keeps the focus.
    it.camera.try_send(crate::CameraShows::Closed).unwrap();
    it.draw();
    let password = it.app.read_with(&it.cx, |app, _| app.lock.password.clone());
    assert!(
        it.cx
            .update(|window, cx| password.focus_handle(cx).is_focused(window))
    );
}

const GIF: &[u8] = include_bytes!("../../../caelum-image/tests/images/two.gif");
const GIF_LINK: &str = "https://example.org/a/cat.gif?w=2";

fn timeline_of(messages: Vec<Message>) -> BackendEvent {
    BackendEvent::Timeline(TimelineEvent::TimelineReset {
        conversation: ConversationId("!a:example.org".into()),
        messages,
    })
}

fn linked_gif(url: &str) -> BackendEvent {
    BackendEvent::Media(MediaEvent::LinkPreview {
        conversation: ConversationId("!a:example.org".into()),
        url: url.into(),
        source: caelum_core::PreviewSource::Page,
        result: caelum_core::LinkPreviewResult::Picture(std::sync::Arc::new(GIF.to_vec())),
    })
}

#[gpui::test]
fn a_link_to_a_gif_shows_as_one_that_was_sent(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let alone = Message::text("1", "@bo:example.org", GIF_LINK, 100);
    let among = Message::text("2", "@bo:example.org", format!("look: {GIF_LINK}"), 200);
    let other = Message::text("3", "@bo:example.org", "https://example.org/b.webp", 300);
    apply(timeline_of(vec![alone.clone(), among, other]), &mut cx);
    let asked: Vec<bool> = std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|c| match c {
            BackendCommand::Media(MediaCommand::FetchLinkPreview { asked, .. }) => Some(asked),
            _ => None,
        })
        .collect();
    assert_eq!(asked, [false, false], "each link once");
    assert!(shown(&mut cx, "msg-text-1").is_some(), "until it is here");
    apply(linked_gif(GIF_LINK), &mut cx);
    apply(linked_gif("https://example.org/b.webp"), &mut cx);
    assert!(shown(&mut cx, "msg-text-1").is_none(), "it says no more");
    assert!(shown(&mut cx, "msg-text-2").is_some());

    // It opens from what is here, and steps to the others.
    let linked = |cx: &mut VisualTestContext, m: &Message| {
        chat.read_with(cx, |chat, _| chat.linked_picture(m))
    };
    let gif = linked(&mut cx, &alone).unwrap();
    let file = gif.attachment.clone().unwrap();
    assert_eq!(
        (file.name.as_str(), file.mime.as_deref()),
        ("cat.gif", Some("image/gif"))
    );
    app.update_in(&mut cx, |app, window, cx| app.view_media(&gif, window, cx));
    draw(&mut cx);
    let viewed = |cx: &mut VisualTestContext| {
        let (id, ..) = app.read_with(cx, |app, _| app.viewer_state()).unwrap();
        id
    };
    for expected in ["1", "2", "3", "3"] {
        assert!(viewed(&mut cx).starts_with(expected));
        assert!(app.read_with(&cx, |app, _| app.viewed_pixels().is_some()));
        app.update_in(&mut cx, |app, window, cx| app.show_neighbor(1, window, cx));
        draw(&mut cx);
    }
    app.update_in(&mut cx, |app, window, cx| app.show_neighbor(-1, window, cx));
    assert!(viewed(&mut cx).starts_with('2'));

    // Its file saves without the server.
    let path = dir.path().join("mine.gif");
    chat.update(&mut cx, |chat, _| {
        chat.save_media(gif.id.clone(), path.clone(), false)
    });
    draw(&mut cx);
    assert_eq!(std::fs::read(&path).unwrap(), GIF);
    assert_eq!(saves(&rx), Vec::<std::path::PathBuf>::new());
}

/// Where the user hides pictures, a link to one waits as well.
#[gpui::test]
fn a_linked_gif_waits_where_pictures_are_hidden(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let room = |hides| {
        let mut room = Conversation::new("!a:example.org", "A", ConversationKind::Group);
        room.hides_pictures = hides;
        BackendEvent::Room(RoomEvent::ConversationUpserted(room))
    };
    let fetches = || {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter(|c| {
                matches!(
                    c,
                    BackendCommand::Media(MediaCommand::FetchLinkPreview { .. })
                )
            })
            .count()
    };
    let message = Message::text("1", "@bo:example.org", GIF_LINK, 100);
    apply(room(true), &mut cx);
    apply(timeline_of(vec![message.clone()]), &mut cx);
    assert_eq!(fetches(), 0);
    apply(room(false), &mut cx);
    assert_eq!(fetches(), 1, "once they show");
    apply(linked_gif(GIF_LINK), &mut cx);
    let shows = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| chat.linked_picture(&message).is_some())
    };
    assert!(shows(&cx));
    apply(room(true), &mut cx);
    assert!(!shows(&cx));
    app.update(&mut cx, |app, cx| app.show_pictures_of(&message, cx));
    assert!(shows(&cx));
}

#[gpui::test]
fn gifs_are_saved_and_sent_again(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, dir, id) = chat_fixture(cx);
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let linked = Message::text("1", "@bo:example.org", GIF_LINK, 100);
    apply(timeline_of(vec![linked, photo()]), &mut cx);
    apply(linked_gif(GIF_LINK), &mut cx);
    let menu = |id: &str, cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            app.open_message_menu(id.into(), gpui::Point::default(), cx)
        });
        menu_labels(&app, cx)
    };
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    assert!(!has(&menu("42", &mut cx), "Save GIF"), "a photo");
    let labels = menu("1", &mut cx);
    assert!(has(&labels, "Save GIF") && has(&labels, "Save"));
    let items = app.update(&mut cx, |app, cx| app.message_menu(cx));
    pick(items, "Save GIF", &mut cx);
    let saved = |cx: &VisualTestContext| chat.read_with(cx, |chat, _| chat.saved_gifs().to_vec());
    assert_eq!(saved(&cx).len(), 1);
    assert_eq!(saved(&cx)[0].name, "cat.gif");
    assert!(has(&menu("1", &mut cx), "Remove from saved GIFs"));
    app.update(&mut cx, |app, cx| app.close_message_menu(cx));
    // It is there the next time the app starts.
    let storage = Storage::new(dir.path(), false).unwrap();
    let again = cx.new(|cx| ChatState::new(storage, cx));
    assert_eq!(
        again.read_with(&cx, |chat, _| chat.saved_gifs().to_vec()),
        saved(&cx)
    );

    // The star over the picture takes it out, and saves it again.
    let gif = chat.read_with(&cx, |chat, _| {
        let messages = chat.active_timeline().unwrap().messages();
        chat.linked_picture(&messages[0]).unwrap()
    });
    app.update_in(&mut cx, |app, window, cx| app.view_media(&gif, window, cx));
    draw(&mut cx);
    press(&mut cx, "viewer-star");
    assert!(saved(&cx).is_empty());
    press(&mut cx, "viewer-star");
    assert_eq!(saved(&cx).len(), 1);
    app.update(&mut cx, |app, cx| app.close_viewer(cx));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    draw(&mut cx);

    // The picker sends it.
    while rx.try_recv().is_ok() {}
    app.update_in(&mut cx, |app, window, cx| {
        app.toggle_emoji(super::emoji::EmojiTarget::Composer, window, cx);
        app.toggle_gifs(window, cx);
    });
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    draw(&mut cx);
    press(&mut cx, "gif-0-0");
    let path = std::iter::from_fn(|| rx.try_recv().ok()).find_map(|c| match c {
        BackendCommand::Message(MessageCommand::SendFile { path, .. }) => Some(path),
        _ => None,
    });
    let path = path.expect("it is sent");
    assert!(path.starts_with(dir.path().join("media")), "a copy");
    assert_eq!(std::fs::read(path).unwrap(), GIF);
    assert!(app.read_with(&cx, |app, _| app.open.emoji.is_none()));
}

/// One of which only a small copy shows is downloaded to be saved.
#[gpui::test]
fn a_gif_that_is_not_here_whole_is_downloaded_to_save_it(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let mut message = photo();
    let file = message.attachment.as_mut().unwrap();
    file.name = "cat.gif".into();
    file.mime = Some("image/gif".into());
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    apply(timeline_of(vec![message.clone()]), &mut cx);
    while rx.try_recv().is_ok() {}
    app.update(&mut cx, |app, cx| app.toggle_gif(&message, cx));
    let asked = saves(&rx);
    assert_eq!(asked.len(), 1);
    std::fs::write(&asked[0], GIF).unwrap();
    apply(
        BackendEvent::Media(MediaEvent::Saved(asked[0].clone())),
        &mut cx,
    );
    assert_eq!(chat.read_with(&cx, |chat, _| chat.saved_gifs().len()), 1);
    app.update(&mut cx, |app, cx| {
        assert!(app.saved_gif(&message, cx).is_some());
        app.toggle_gif(&message, cx);
    });
    assert_eq!(chat.read_with(&cx, |chat, _| chat.saved_gifs().len()), 0);
}

/// The rows of the conversation list, as what they are of.
fn list_rows(app: &Entity<CaelumApp>, cx: &mut VisualTestContext) -> Vec<String> {
    use super::sidebar::SidebarRow;
    app.update(cx, |app, cx| {
        let rows = app.sidebar_rows(cx).into_iter();
        rows.filter_map(|row| match row {
            SidebarRow::Folder { id, open, .. } => {
                let name = app.chat.read(cx).folder(id).unwrap().name.clone();
                Some(format!("{name} {}", if open { "open" } else { "closed" }))
            }
            SidebarRow::Conversation(id) => Some(id.0),
            SidebarRow::Section { .. } | SidebarRow::Space { .. } => None,
        })
        .collect()
    })
}

/// Names the folder that the open dialog asks about.
fn name_folder(app: &Entity<CaelumApp>, cx: &mut VisualTestContext, name: &str) {
    app.update_in(cx, |app, window, cx| {
        let field = app.fields.folder_name.clone();
        field.update(cx, |s, cx| s.set_value(name.to_owned(), window, cx));
    });
    press(cx, "add-box-submit");
}

#[gpui::test]
fn chats_are_put_in_folders_from_their_menu_or_by_dragging(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(800.)));
    // Rows are at once where they go.
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let (a, b) = ("!a:example.org", "!b:example.org");
    // An empty folder, from the menu over the list.
    press(&mut cx, "new-chat");
    press(&mut cx, "menu-create-folder");
    press(&mut cx, "add-box-submit");
    assert!(list_rows(&app, &mut cx).len() == 2, "it needs a name");
    name_folder(&app, &mut cx, "Work");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", a, b]);

    let drag = |cx: &mut VisualTestContext, from: &str, to: &str| {
        draw(cx);
        let [from, to] = [from, to].map(|id| shown(cx, id).expect("a row").center());
        let left = gpui::MouseButton::Left;
        cx.simulate_mouse_down(from, left, gpui::Modifiers::default());
        let begun = from + gpui::point(gpui::px(6.), gpui::px(6.));
        cx.simulate_mouse_move(begun, left, gpui::Modifiers::default());
        draw(cx);
        cx.simulate_mouse_move(to, left, gpui::Modifiers::default());
        draw(cx);
        cx.simulate_mouse_up(to, left, gpui::Modifiers::default());
        draw(cx);
    };
    drag(&mut cx, "conv-!b:example.org", "folder-0");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", b, a]);
    chat.read_with(&cx, |chat, _| {
        let open = chat.active_conversation.as_ref().unwrap();
        assert_eq!(open.0, a, "dragging a chat does not open it");
    });
    // Onto one in the folder, onto itself, and out again.
    drag(&mut cx, "conv-!a:example.org", "conv-!b:example.org");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", a, b]);
    drag(&mut cx, "conv-!a:example.org", "conv-!b:example.org");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", a, b]);
    drag(&mut cx, "conv-!a:example.org", "section-add-room");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", b, a]);

    // A pointer that slips during a click still opens the chat.
    draw(&mut cx);
    let from = shown(&mut cx, "conv-!b:example.org").unwrap().center();
    let to = from + gpui::point(gpui::px(3.), gpui::px(0.));
    let (left, none) = (gpui::MouseButton::Left, gpui::Modifiers::default());
    cx.simulate_mouse_down(from, left, none);
    cx.simulate_mouse_move(to, left, none);
    draw(&mut cx);
    cx.simulate_mouse_up(to, left, none);
    draw(&mut cx);
    let open = chat.read_with(&cx, |chat, _| chat.active_conversation.clone());
    assert_eq!(open.unwrap().0, b);
    assert_eq!(list_rows(&app, &mut cx), ["Work open", b, a]);

    // From the menu, into a new one.
    let at = gpui::point(gpui::px(120.), gpui::px(200.));
    let row = ConversationId(a.into());
    let menu = |cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| app.open_row_menu(row.clone(), at, cx));
        press(cx, "row-move");
    };
    menu(&mut cx);
    press(&mut cx, "row-move-new");
    name_folder(&app, &mut cx, "Home");
    let both = ["Work open", b, "Home open", a];
    assert_eq!(list_rows(&app, &mut cx), both);
    menu(&mut cx);
    press(&mut cx, "row-move-0");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", a, b, "Home open"]);
    menu(&mut cx);
    press(&mut cx, "row-move-out");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", b, "Home open", a]);

    // A click folds it away, and what is looked for shows all the same.
    press(&mut cx, "folder-0");
    assert_eq!(list_rows(&app, &mut cx), ["Work closed", "Home open", a]);
    let look_for = |cx: &mut VisualTestContext, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let filter = app.fields.list_filter.clone();
            filter.update(cx, |s, cx| s.set_value(text, window, cx));
        })
    };
    look_for(&mut cx, "!b:");
    assert_eq!(list_rows(&app, &mut cx), ["Work open", b]);
    // It cannot be folded meanwhile, so a click changes nothing for later.
    press(&mut cx, "folder-0");
    look_for(&mut cx, "");
    assert_eq!(list_rows(&app, &mut cx), ["Work closed", "Home open", a]);

    // All of it is there after a restart, and gone with the account.
    let saved = || std::fs::read_to_string(dir.path().join("folders.json")).unwrap();
    assert!(saved().contains("Work") && saved().contains(b));
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id, BackendEvent::LoggedOut, cx)
    });
    assert!(!saved().contains("Work") && !saved().contains(b));
}

#[gpui::test]
fn folders_are_chosen_in_the_info_and_told_to_the_server(cx: &mut TestAppContext) {
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(1400.)));
    let a = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| chat.open_conversation(a.clone(), cx));
    app.update_in(&mut cx, |app, window, cx| {
        app.open_side(SideTab::Info, window, cx)
    });
    let told = || -> Vec<(Vec<String>, Option<String>)> {
        let commands = conversation_commands(&rx).into_iter();
        let moves = commands.filter_map(|command| match command {
            ConversationCommand::MoveToGroup {
                conversation,
                from,
                to,
            } => {
                assert_eq!(conversation.0, "!a:example.org");
                Some((from, to))
            }
            _ => None,
        });
        moves.collect()
    };
    let moved = |from: &[&str], to: Option<&str>| {
        let from: Vec<_> = from.iter().map(|name| (*name).to_owned()).collect();
        (from, to.map(str::to_owned))
    };

    press(&mut cx, "info-folder-new");
    name_folder(&app, &mut cx, "Work");
    assert_eq!(told(), [moved(&[], Some("Work"))]);
    press(&mut cx, "info-folder-0");
    assert_eq!(told(), [moved(&["Work"], None)], "pressed again, it is out");
    press(&mut cx, "info-folder-0");
    press(&mut cx, "info-folder-new");
    name_folder(&app, &mut cx, "Home");
    let steps = [moved(&[], Some("Work")), moved(&["Work"], Some("Home"))];
    assert_eq!(told(), steps);
    let home = chat.update(&mut cx, |chat, cx| {
        let home = chat.folder_of(&a).expect("in the new one");
        chat.rename_folder(&id, home, "House".into(), cx);
        home
    });
    // The server has yet to say that it is out of the others.
    assert_eq!(told(), [moved(&["Work", "Home"], Some("House"))]);
    chat.update(&mut cx, |chat, cx| chat.delete_folder(home, false, cx));
    assert_eq!(told(), [moved(&["Work", "Home", "House"], None)]);

    // As another device filed it.
    let mut filed = chat.read_with(&cx, |chat, _| {
        let account = chat.active().unwrap();
        account.conversations.get(&a).unwrap().clone()
    });
    filed.tags = vec!["Friends".into()];
    chat.update(&mut cx, |chat, cx| {
        let event = RoomEvent::ConversationUpserted(filed);
        chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx);
    });
    let b = "!b:example.org";
    assert_eq!(
        list_rows(&app, &mut cx),
        ["Work open", "Friends open", &a.0, b]
    );
    assert!(told().is_empty(), "the server knows");
}

/// The server takes no folder for an invitation, and may refuse one for a
/// room.
#[gpui::test]
fn a_folder_waits_until_the_user_joins_and_goes_if_it_is_refused(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, rx, _dir, id) = chat_fixture(cx);
    let a = ConversationId("!a:example.org".into());
    let apply = |event, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Room(event), cx)
        });
        let commands = conversation_commands(&rx).into_iter();
        let moves = commands.filter_map(|command| match command {
            ConversationCommand::MoveToGroup { from, to, .. } => Some((from, to)),
            _ => None,
        });
        moves.collect::<Vec<_>>()
    };
    let mut room = Conversation::new(&*a.0, "A", ConversationKind::Group);
    room.invite = Some(caelum_core::Invite {
        inviter: None,
        inviter_address: None,
        reason: None,
    });
    apply(RoomEvent::ConversationUpserted(room.clone()), &mut cx);
    chat.update(&mut cx, |chat, cx| {
        chat.create_folder(&id, "Work".into(), Some(&a), cx)
    });
    assert!(conversation_commands(&rx).is_empty());
    room.invite = None;
    let joined = RoomEvent::ConversationUpserted(room);
    let moves = apply(joined.clone(), &mut cx);
    assert_eq!(moves, [(Vec::new(), Some("Work".into()))]);
    assert!(apply(joined, &mut cx).is_empty(), "once");

    let refused = RoomEvent::MoveRefused {
        conversation: a.clone(),
        to: Some("Work".into()),
    };
    apply(refused, &mut cx);
    assert_eq!(chat.read_with(&cx, |chat, _| chat.folder_of(&a)), None);
}

#[gpui::test]
fn a_folders_menu_is_for_all_in_it(cx: &mut TestAppContext) {
    use caelum_core::NotifyLevel;
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let [a, b] = ["!a:example.org", "!b:example.org"].map(|id| ConversationId(id.into()));
    chat.update(&mut cx, |chat, cx| {
        chat.create_folder(&id, "Work".into(), Some(&b), cx)
    });
    let folder = chat.read_with(&cx, |chat, _| chat.folder_of(&b).unwrap());
    draw(&mut cx);
    conversation_commands(&rx);
    let open = |cx: &mut VisualTestContext| {
        draw(cx);
        let at = shown(cx, "folder-0").expect("the folder").center();
        let button = gpui::MouseButton::Right;
        cx.simulate_mouse_down(at, button, gpui::Modifiers::default());
        cx.simulate_mouse_up(at, button, gpui::Modifiers::default());
    };
    open(&mut cx);
    press(&mut cx, "folder-notify");
    press(&mut cx, "folder-notify-Off");
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::SetNotify { conversation, level: NotifyLevel::Off }]
            if *conversation == b
    ));
    // It counts once the server has taken it, and until then another choice
    // is sent even if it is what the chat still has.
    let notifies = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            chat.folder_notify(chat.folder(folder).unwrap())
        })
    };
    let synced = |cx: &mut VisualTestContext, level| {
        let mut room = Conversation::new(b.0.clone(), "B", ConversationKind::Group);
        room.notify = level;
        let event = BackendEvent::Room(RoomEvent::ConversationUpserted(room));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
    };
    assert_eq!(notifies(&cx), None);
    open(&mut cx);
    press(&mut cx, "folder-notify");
    let default = super::row_menu::notify_levels()
        .into_iter()
        .find(|(level, _)| *level == NotifyLevel::Default)
        .unwrap();
    press(&mut cx, &format!("folder-notify-{}", default.1));
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [ConversationCommand::SetNotify { conversation, level: NotifyLevel::Default }]
            if *conversation == b
    ));
    chat.update(&mut cx, |chat, cx| {
        chat.set_folder_notify(folder, NotifyLevel::Off, cx)
    });
    conversation_commands(&rx);
    synced(&mut cx, NotifyLevel::Off);
    assert_eq!(notifies(&cx), Some(NotifyLevel::Off));
    synced(&mut cx, NotifyLevel::All);
    assert_eq!(
        notifies(&cx),
        None,
        "one of its chats has a level of its own"
    );
    // What goes in later follows it too.
    chat.update(&mut cx, |chat, cx| {
        chat.move_to_folder(&a, Some(folder), cx)
    });
    assert!(matches!(
        &conversation_commands(&rx)[..],
        [
            ConversationCommand::MoveToGroup { to: Some(_), .. },
            ConversationCommand::SetNotify { conversation, level: NotifyLevel::Off },
        ] if *conversation == a
    ));

    open(&mut cx);
    press(&mut cx, "folder-rename");
    app.read_with(&cx, |app, cx| {
        assert_eq!(app.fields.folder_name.read(cx).value(), "Work");
    });
    name_folder(&app, &mut cx, "Jobs");
    assert_eq!(list_rows(&app, &mut cx), ["Jobs open", &a.0, &b.0]);

    // Without the tick, its chats go back to the list.
    open(&mut cx);
    press(&mut cx, "folder-delete");
    press(&mut cx, "folder-delete-cancel");
    press(&mut cx, "folder-delete");
    assert_eq!(chat.read_with(&cx, |chat, _| chat.folders().len()), 1);
    press(&mut cx, "folder-delete-confirm");
    assert_eq!(list_rows(&app, &mut cx), [&*a.0, &*b.0]);

    // With it, they close, and the open one is left.
    chat.update(&mut cx, |chat, cx| {
        chat.create_folder(&id, "Work".into(), Some(&a), cx)
    });
    open(&mut cx);
    press(&mut cx, "folder-delete");
    press(&mut cx, "folder-close-chats");
    press(&mut cx, "folder-delete-confirm");
    assert_eq!(list_rows(&app, &mut cx), [&*b.0]);
    chat.read_with(&cx, |chat, _| {
        assert!(chat.folders().is_empty());
        assert_eq!(chat.active_conversation, None);
    });
    // Nobody left anything.
    let left = |c: &ConversationCommand| matches!(c, ConversationCommand::LeaveConversation { .. });
    assert!(!conversation_commands(&rx).iter().any(left));
}

#[gpui::test]
fn a_closed_chat_comes_back_with_a_message_or_when_opened(cx: &mut TestAppContext) {
    use caelum_core::NotifyLevel;
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let (a, b) = ("!a:example.org", "!b:example.org");
    let happens = |cx: &mut VisualTestContext, at: i64, notify: NotifyLevel| {
        let mut room = Conversation::new(b, "B", ConversationKind::Group);
        room.last_activity_ms = Some(at);
        room.notify = notify;
        let event = BackendEvent::Room(RoomEvent::ConversationUpserted(room));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
    };
    let close = |cx: &mut VisualTestContext, id: &str| {
        let at = gpui::point(gpui::px(120.), gpui::px(200.));
        let id = ConversationId(id.into());
        app.update(cx, |app, cx| app.open_row_menu(id, at, cx));
        press(cx, "row-close");
    };
    happens(&mut cx, 10, NotifyLevel::Default);
    close(&mut cx, b);
    assert_eq!(list_rows(&app, &mut cx), [a]);
    // The same again, say after a restart, is no news.
    happens(&mut cx, 10, NotifyLevel::Default);
    assert_eq!(list_rows(&app, &mut cx), [a]);
    happens(&mut cx, 11, NotifyLevel::Default);
    assert_eq!(list_rows(&app, &mut cx), [b, a]);

    // So does an unread message older than the last one, which came late, but
    // not those that were unread already.
    let waits = |cx: &mut VisualTestContext, unread: u64| {
        let mut room = Conversation::new(b, "B", ConversationKind::Group);
        room.last_activity_ms = Some(11);
        room.unread = unread;
        let event = BackendEvent::Room(RoomEvent::ConversationUpserted(room));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
    };
    waits(&mut cx, 2);
    close(&mut cx, b);
    waits(&mut cx, 2);
    assert_eq!(list_rows(&app, &mut cx), [a]);
    waits(&mut cx, 3);
    assert_eq!(list_rows(&app, &mut cx), [b, a]);
    close(&mut cx, b);
    // Read elsewhere.
    waits(&mut cx, 0);
    assert_eq!(list_rows(&app, &mut cx), [a]);
    waits(&mut cx, 1);
    assert_eq!(list_rows(&app, &mut cx), [b, a]);

    // Muted, it stays away until the user looks for it and opens it.
    happens(&mut cx, 11, NotifyLevel::Off);
    close(&mut cx, b);
    happens(&mut cx, 12, NotifyLevel::Off);
    assert_eq!(list_rows(&app, &mut cx), [a]);
    let look_for = |cx: &mut VisualTestContext, text: &'static str| {
        app.update_in(cx, |app, window, cx| {
            let filter = app.fields.list_filter.clone();
            filter.update(cx, |s, cx| s.set_value(text, window, cx));
        })
    };
    look_for(&mut cx, "!b");
    assert_eq!(list_rows(&app, &mut cx), [b]);
    press(&mut cx, "conv-!b:example.org");
    look_for(&mut cx, "");
    assert_eq!(list_rows(&app, &mut cx), [b, a]);

    // The open one closes altogether, and with all closed one can still look.
    close(&mut cx, b);
    close(&mut cx, a);
    assert!(list_rows(&app, &mut cx).is_empty());
    assert_eq!(
        chat.read_with(&cx, |chat, _| chat.active_conversation.clone()),
        None
    );
    look_for(&mut cx, "!a");
    assert_eq!(list_rows(&app, &mut cx), [a]);
}

#[gpui::test]
fn a_new_folder_shows_whatever_the_list_did(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let make = |cx: &mut VisualTestContext, name: &str| {
        press(cx, "new-chat");
        press(cx, "menu-create-folder");
        name_folder(&app, cx, name);
    };
    // Nothing in the list is unread, or has that name.
    chat.update(&mut cx, |chat, cx| {
        chat.set_list_filter(crate::state::ListFilter::Unread, cx)
    });
    app.update_in(&mut cx, |app, window, cx| {
        let filter = app.fields.list_filter.clone();
        filter.update(cx, |s, cx| s.set_value("nobody", window, cx));
    });
    assert!(list_rows(&app, &mut cx).is_empty());
    make(&mut cx, "Work");
    assert_eq!(
        list_rows(&app, &mut cx),
        ["Work open", "!a:example.org", "!b:example.org"]
    );

    // An account without any chats.
    chat.update(&mut cx, |chat, cx| {
        let none = BackendEvent::Room(RoomEvent::ConversationsReset(Vec::new()));
        let (id, _) = chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![none], cx);
        chat.select_account(id, cx);
    });
    make(&mut cx, "Home");
    assert_eq!(list_rows(&app, &mut cx), ["Home open"]);
    assert!(shown(&mut cx, "folder-0").is_some());
}

/// Opening a notification can change the account under the dialog.
#[gpui::test]
fn a_folder_is_named_in_the_account_it_was_asked_for(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let a = ConversationId("!a:example.org".into());
    let other = chat.update(&mut cx, |chat, cx| {
        let none = BackendEvent::Room(RoomEvent::ConversationsReset(Vec::new()));
        let (other, _) =
            chat.add_offline_account(Protocol::Matrix, "@me:example.org", vec![none], cx);
        chat.create_folder(&id, "Work".into(), None, cx);
        chat.create_folder(&other, "Friends".into(), None, cx);
        other
    });
    let at = gpui::point(gpui::px(120.), gpui::px(200.));
    let switch = |cx: &mut VisualTestContext, to: &AccountId| {
        chat.update(cx, |chat, cx| chat.select_account(to.clone(), cx));
        draw(cx);
    };
    let folder = chat.read_with(&cx, |chat, _| chat.folders()[0].id);
    app.update(&mut cx, |app, cx| app.open_folder_menu(folder, at, cx));
    press(&mut cx, "folder-rename");
    switch(&mut cx, &other);
    name_folder(&app, &mut cx, "Jobs");
    assert_eq!(list_rows(&app, &mut cx), ["Friends open"]);
    switch(&mut cx, &id);
    assert_eq!(
        list_rows(&app, &mut cx),
        ["Jobs open", &a.0, "!b:example.org"]
    );

    app.update(&mut cx, |app, cx| app.open_row_menu(a.clone(), at, cx));
    press(&mut cx, "row-move");
    press(&mut cx, "row-move-new");
    switch(&mut cx, &other);
    name_folder(&app, &mut cx, "Home");
    assert_eq!(list_rows(&app, &mut cx), ["Friends open"]);
    switch(&mut cx, &id);
    assert_eq!(
        list_rows(&app, &mut cx),
        ["Jobs open", "Home open", &a.0, "!b:example.org"]
    );
}

#[gpui::test]
fn a_room_read_without_joining_is_not_arranged(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let cats = ConversationId("!cats:example.org".into());
    let labels = |cx: &mut VisualTestContext, visit: bool| {
        let mut room = Conversation::new(cats.0.clone(), "Cats", ConversationKind::Group);
        room.visit = visit.then(Visit::default);
        let event = BackendEvent::Room(RoomEvent::ConversationUpserted(room));
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        let at = gpui::point(gpui::px(120.), gpui::px(200.));
        app.update(cx, |app, cx| app.open_row_menu(cats.clone(), at, cx));
        draw(cx);
        ["row-move", "row-close"].map(|item| shown(cx, item).is_some())
    };
    assert_eq!(labels(&mut cx, true), [false, false]);
    assert_eq!(labels(&mut cx, false), [true, true]);
}

#[gpui::test]
fn desktop_pause_switch_and_input_reach_the_account(cx: &mut TestAppContext) {
    use caelum_core::{AccountCommand, AccountEvent};
    let (mut cx, _app, chat, rx, _dir, id) = chat_fixture(cx);
    let setting = |on, cx: &mut VisualTestContext| {
        chat.update(cx, |chat, cx| {
            chat.set_window_active(true, cx);
            chat.apply_test_event(id.clone(), AccountEvent::PauseMobile(on).into(), cx);
        });
    };
    let sent = || {
        std::iter::from_fn(|| rx.try_recv().ok()).filter_map(|c| match c {
            BackendCommand::Account(command) => Some(command),
            _ => None,
        })
    };
    setting(false, &mut cx);
    press(&mut cx, "open-settings");
    press(&mut cx, "settings-page-Notifications");
    press(&mut cx, "pause-mobile");
    assert!(sent().any(|c| matches!(c, AccountCommand::SetPauseMobile(true))));
    setting(true, &mut cx);
    draw(&mut cx);
    press(&mut cx, "settings-page-Privacy and security");
    assert!(sent().any(|c| matches!(c, AccountCommand::DesktopActivity(_))));
    setting(false, &mut cx);
    setting(true, &mut cx);
    cx.simulate_keystrokes("a");
    assert!(sent().any(|c| matches!(c, AccountCommand::DesktopActivity(_))));
}

/// Sends these messages to a room as its timeline.
fn say_in(
    room: &str,
    messages: Vec<Message>,
    chat: &Entity<ChatState>,
    id: &AccountId,
    cx: &mut VisualTestContext,
) {
    let event = BackendEvent::Timeline(TimelineEvent::TimelineReset {
        conversation: ConversationId(room.into()),
        messages,
    });
    chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
    draw(cx);
}

#[gpui::test]
fn the_side_panel_lists_pictures_and_files(cx: &mut TestAppContext) {
    use caelum_core::{Attachment, AttachmentKind};
    let (mut cx, app, chat, rx, _dir, id) = chat_fixture(cx);
    let room = "!a:example.org";
    cx.simulate_resize(gpui::size(gpui::px(1400.), gpui::px(800.)));
    chat.update(&mut cx, |chat, cx| {
        chat.open_conversation(ConversationId(room.into()), cx)
    });
    let with_file = |mut message: Message, kind, name: &str| {
        message.attachment = Some(Attachment {
            kind,
            name: name.into(),
            dimensions: Some((640, 480)),
            ..Default::default()
        });
        message
    };
    let mut messages = said(40..60);
    say_in(room, messages.clone(), &chat, &id, &mut cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.open_side(SideTab::Info, window, cx)
    });
    press(&mut cx, "side-files");
    assert!(shown(&mut cx, "files-picture").is_none());

    // It looks through earlier messages until it has found some.
    let asked = || {
        let sent = conversation_commands(&rx);
        sent.iter()
            .filter(|c| matches!(c, ConversationCommand::LoadOlder(_)))
            .count()
    };
    let page = |cx: &mut VisualTestContext, messages: &[Message]| {
        say_in(room, messages.to_vec(), &chat, &id, cx);
        let done = TimelineEvent::HistoryPageFinished {
            conversation: ConversationId(room.into()),
            thread: None,
            error: None,
        };
        chat.update(cx, |chat, cx| {
            chat.apply_test_event(id.clone(), BackendEvent::Timeline(done), cx)
        });
        draw(cx);
    };
    // The page that came with opening the room.
    page(&mut cx, &messages);
    asked();
    press(&mut cx, "files-earlier");
    assert_eq!(asked(), 1);
    messages.splice(0..0, said(20..40));
    page(&mut cx, &messages);
    assert_eq!(asked(), 1, "nothing was among them");
    let earlier = said(0..20).into_iter().enumerate().map(|(n, m)| match n {
        0..8 => with_file(m, AttachmentKind::Image, "cat.png"),
        8 => with_file(m, AttachmentKind::File, "plan.pdf"),
        _ => m,
    });
    messages.splice(0..0, earlier);
    page(&mut cx, &messages);
    assert_eq!(asked(), 0);
    assert!(shown(&mut cx, "files-picture").is_some());

    // A file leads to its message.
    assert!(shown(&mut cx, "file-row").is_none());
    press(&mut cx, "files-others");
    assert!(shown(&mut cx, "files-picture").is_none());
    press(&mut cx, "file-row");
    app.read_with(&cx, |app, _| {
        assert_eq!(app.open.jumped.as_deref(), Some("m8"));
    });
}

/// One message a day, so that each looks the same whatever is before it.
fn said(range: std::ops::Range<i64>) -> Vec<Message> {
    range
        .map(|n| {
            let day = 24 * 60 * 60 * 1000;
            let mut message = Message::text(format!("m{n}"), "@ana:example.org", "Hi", n * day);
            message.event_id = Some(format!("$m{n}"));
            message
        })
        .collect()
}

#[gpui::test]
fn older_messages_come_over_the_ones_in_sight(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let room = "!a:example.org";
    let at = |cx: &mut VisualTestContext| {
        draw(cx);
        shown(cx, "msg-content-m102").map(|b| b.top())
    };
    let past_the_first_row = |cx: &mut VisualTestContext| {
        app.update(cx, |app, cx| {
            app.messages.show_from(0);
            cx.notify();
        });
        draw(cx);
        app.update(cx, |app, cx| {
            app.messages.list.scroll_by(gpui::px(50.));
            cx.notify();
        });
        draw(cx);
    };
    say_in(room, said(100..160), &chat, &id, &mut cx);
    // Scrolled up, past the row that says they load.
    past_the_first_row(&mut cx);
    assert!(app.read_with(&cx, |app, _| app.messages.more_above));
    let before = at(&mut cx).expect("in sight");
    say_in(room, said(40..160), &chat, &id, &mut cx);
    assert_eq!(at(&mut cx), Some(before));

    // The row goes once there is nothing older.
    past_the_first_row(&mut cx);
    let first = |cx: &mut VisualTestContext| {
        draw(cx);
        shown(cx, "msg-content-m42").map(|b| b.top())
    };
    let before = first(&mut cx).expect("in sight");
    chat.update(&mut cx, |chat, cx| {
        let event = TimelineEvent::HistoryExhausted(ConversationId(room.into()));
        chat.apply_test_event(id.clone(), BackendEvent::Timeline(event), cx);
    });
    assert_eq!(first(&mut cx), Some(before));
    assert!(!app.read_with(&cx, |app, _| app.messages.more_above));
}

#[gpui::test]
fn shapes_hold_the_place_of_messages_until_they_load(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    draw(&mut cx);
    assert!(shown(&mut cx, "messages-loading").is_some());
    say_in("!a:example.org", said(0..2), &chat, &id, &mut cx);
    assert!(shown(&mut cx, "messages-loading").is_none());
    assert!(shown(&mut cx, "history-loading").is_some());
    chat.update(&mut cx, |chat, cx| {
        let room = ConversationId("!a:example.org".into());
        let event = BackendEvent::Timeline(TimelineEvent::HistoryExhausted(room));
        chat.apply_test_event(id.clone(), event, cx);
    });
    draw(&mut cx);
    assert!(shown(&mut cx, "history-loading").is_none());
}

#[gpui::test]
fn a_message_on_its_way_has_a_clock(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    let room = "!a:example.org";
    let mut own = said(0..1);
    own[0].own = true;
    own[0].state = MessageState::Sending;
    say_in(room, own.clone(), &chat, &id, &mut cx);
    assert!(shown(&mut cx, "message-sending").is_some());
    own[0].state = MessageState::Sent;
    say_in(room, own, &chat, &id, &mut cx);
    assert!(shown(&mut cx, "message-sending").is_none());
}

#[gpui::test]
fn a_bar_shows_what_is_pinned(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    let room = "!a:example.org";
    let pin = |messages: Vec<Message>, cx: &mut VisualTestContext| {
        let event = BackendEvent::Room(RoomEvent::Pinned {
            conversation: ConversationId(room.into()),
            messages,
        });
        chat.update(cx, |chat, cx| chat.apply_test_event(id.clone(), event, cx));
        draw(cx);
    };
    let jumped = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.open.jumped.clone());
    say_in(room, said(0..60), &chat, &id, &mut cx);
    assert!(shown(&mut cx, "pinned-bar").is_none());

    // The latest first, then the one before it, and around again.
    pin(said(3..5), &mut cx);
    for message in ["m4", "m3", "m4"] {
        press(&mut cx, "pinned-bar-go");
        assert_eq!(jumped(&cx).as_deref(), Some(message));
    }

    // Put away, it stays so until there is a new one.
    press(&mut cx, "pinned-bar-hide");
    assert!(shown(&mut cx, "pinned-bar").is_none());
    pin(said(3..4), &mut cx);
    assert!(shown(&mut cx, "pinned-bar").is_none());
    pin(said(3..6), &mut cx);
    assert!(shown(&mut cx, "pinned-bar").is_some());

    // An older message that is pinned after the others is new too, and
    // comes first.
    press(&mut cx, "pinned-bar-hide");
    assert!(shown(&mut cx, "pinned-bar").is_none());
    let mut details = changeable_room();
    let order = ["$m3", "$m5", "$m4", "$m1"].map(str::to_owned);
    details.room.as_mut().unwrap().pinned = order.into();
    let event = BackendEvent::Room(RoomEvent::Details(Box::new(details)));
    chat.update(&mut cx, |chat, cx| {
        chat.apply_test_event(id.clone(), event, cx)
    });
    draw(&mut cx);
    assert!(shown(&mut cx, "pinned-bar").is_none());
    let mut pinned = said(1..2);
    pinned.extend(said(3..6));
    pin(pinned, &mut cx);
    for message in ["m1", "m4", "m5", "m3", "m1"] {
        press(&mut cx, "pinned-bar-go");
        assert_eq!(jumped(&cx).as_deref(), Some(message));
    }
}

#[gpui::test]
fn closing_a_chat_can_be_undone(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let (a, b) = ("!a:example.org", "!b:example.org");
    let close = |cx: &mut VisualTestContext, id: &str| {
        let at = gpui::point(gpui::px(120.), gpui::px(200.));
        let id = ConversationId(id.into());
        app.update(cx, |app, cx| app.open_row_menu(id, at, cx));
        press(cx, "row-close");
    };
    let open = |cx: &VisualTestContext| {
        chat.read_with(cx, |chat, _| {
            chat.active_conversation.as_ref().map(|id| id.0.clone())
        })
    };
    // The open one is open again.
    assert_eq!(open(&cx).as_deref(), Some(a));
    close(&mut cx, a);
    assert_eq!(list_rows(&app, &mut cx), [b]);
    assert_eq!(open(&cx), None);
    press(&mut cx, "notice-undo");
    assert_eq!(list_rows(&app, &mut cx), [a, b]);
    assert_eq!(open(&cx).as_deref(), Some(a));
    assert!(shown(&mut cx, "notice-undo").is_none());

    // Another is only listed again.
    close(&mut cx, b);
    press(&mut cx, "notice-undo");
    assert_eq!(list_rows(&app, &mut cx), [a, b]);
    assert_eq!(open(&cx).as_deref(), Some(a));

    // The offer ends by itself, and with the next notice.
    close(&mut cx, b);
    cx.executor().advance_clock(Duration::from_secs(9));
    draw(&mut cx);
    assert!(shown(&mut cx, "notice-undo").is_none());
    press(&mut cx, "conv-!a:example.org");
    chat.update(&mut cx, |chat, cx| {
        chat.set_notice("Saved.".into(), cx);
        assert!(chat.undo().is_none());
    });
}

#[gpui::test]
fn people_and_rooms_have_rows_alike(cx: &mut TestAppContext) {
    let (mut cx, _app, chat, _rx, _dir, id) = chat_fixture(cx);
    let ana = Conversation::new("@ana:example.org", "Ana", ConversationKind::Direct);
    let event = BackendEvent::Room(RoomEvent::ConversationUpserted(ana));
    chat.update(&mut cx, |chat, cx| chat.apply_test_event(id, event, cx));
    let heights = |cx: &mut VisualTestContext| {
        draw(cx);
        ["conv-@ana:example.org", "conv-!b:example.org"]
            .map(|row| shown(cx, row).expect("listed").size.height)
    };
    let [person, room] = heights(&mut cx);
    assert_eq!(person, room);
    chat.update(&mut cx, |chat, cx| chat.set_detailed_list(true, cx));
    let [tall_person, tall_room] = heights(&mut cx);
    assert_eq!(tall_person, tall_room);
    assert!(tall_room > room);
}

/// Drags from one place to another with the left button.
fn drag_across(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, by: f32) {
    use gpui::{Modifiers, MouseButton::Left, point};
    cx.simulate_mouse_down(from, Left, Modifiers::default());
    draw(cx);
    // In steps, as a pointer moves.
    for part in [0.5, 1.] {
        let to = point(from.x + gpui::px(by * part), from.y + gpui::px(40.));
        cx.simulate_mouse_move(to, Some(Left), Modifiers::default());
        draw(cx);
    }
    let to = point(from.x + gpui::px(by), from.y + gpui::px(40.));
    cx.simulate_mouse_up(to, Left, Modifiers::default());
    draw(cx);
}

#[gpui::test]
fn the_edges_of_the_panes_can_be_dragged(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, dir, id) = chat_fixture(cx);
    crowded_room(3, &chat, &id, &mut cx);
    let widths = |cx: &mut VisualTestContext| {
        draw(cx);
        cx.update(|window, cx| {
            let app = app.read(cx);
            (app.list_width(window, cx), app.side_width(window, cx))
        })
    };
    let edge = |name: &str, cx: &mut VisualTestContext| {
        draw(cx);
        shown(cx, name).expect("an edge").center()
    };
    assert_eq!(widths(&mut cx), (240., 300.));
    let list = edge("list-edge", &mut cx);
    assert_eq!(list.x, gpui::px(72. + 240.));
    drag_across(&mut cx, list, 60.);
    assert_eq!(widths(&mut cx), (300., 300.));
    assert_eq!(edge("list-edge", &mut cx).x, gpui::px(72. + 300.));
    // The other one is dragged the other way.
    let side = edge("side-edge", &mut cx);
    drag_across(&mut cx, side, 40.);
    assert_eq!(widths(&mut cx), (300., 260.));

    // It is so after a restart.
    let kept = std::fs::read_to_string(dir.path().join("display.json")).unwrap();
    assert!(kept.contains("\"list_width\": 300") || kept.contains("\"list_width\":300"));

    // No further than what is useful, and back at once.
    let list = edge("list-edge", &mut cx);
    drag_across(&mut cx, list, 900.);
    assert_eq!(widths(&mut cx).0, 420.);
    let list = edge("list-edge", &mut cx);
    cx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: list,
        click_count: 2,
        ..Default::default()
    });
    assert_eq!(widths(&mut cx).0, 240.);

    // A small window has room for the messages all the same.
    let list = edge("list-edge", &mut cx);
    drag_across(&mut cx, list, 160.);
    let side = edge("side-edge", &mut cx);
    drag_across(&mut cx, side, -40.);
    assert_eq!(widths(&mut cx), (400., 300.));
    cx.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(600.)));
    let (list, side) = widths(&mut cx);
    assert_eq!(1100. - 72. - list - side, 360., "beside both of them");
    cx.simulate_resize(gpui::size(gpui::px(760.), gpui::px(600.)));
    assert_eq!(widths(&mut cx).0, 328.);
}

#[gpui::test]
fn a_held_message_has_its_menu_at_the_foot_of_a_phone(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, id) = chat_fixture(cx);
    cx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(800.)));
    say_in("!a:example.org", said(0..3), &chat, &id, &mut cx);
    let at = shown(&mut cx, "msg-content-m0").unwrap().center();
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let menu = |cx: &mut VisualTestContext| {
        draw(cx);
        std::thread::sleep(Duration::from_millis(200));
        draw(cx);
        shown(cx, "open-menu").expect("a menu")
    };
    cx.simulate_mouse_move(at, None, Default::default());
    cx.simulate_event(gpui::LongPressEvent {
        phase: gpui::TouchPhase::Started,
        start_position: at,
        position: at,
    });
    assert!(app.read_with(&cx, |app, _| app.menus.held));
    menu(&mut cx);
    let sheet = shown(&mut cx, "menu-sheet").unwrap();
    assert_eq!(sheet.size.width, gpui::px(390.));
    assert_eq!(sheet.bottom(), gpui::px(800.));
    // What is over it closes it.
    cx.simulate_click(
        gpui::point(gpui::px(200.), gpui::px(60.)),
        Default::default(),
    );
    assert!(app.read_with(&cx, |app, _| app.open.menu.is_none()));

    // A right click, in a window as narrow, opens it at the pointer.
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Default::default());
    assert!(menu(&mut cx).size.width < gpui::px(330.));
    assert!(shown(&mut cx, "menu-sheet").is_none());
}

/// What is selected while writing is marked from a bar over the composer,
/// which leaves the keyboard, and the selection, where they are.
#[gpui::test]
fn what_is_selected_while_writing_is_marked(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    let a = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| chat.open_conversation(a, cx));
    draw(&mut cx);
    let select = |range: std::ops::Range<usize>, cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            app.composer.update(cx, |composer, cx| {
                composer.focus(window, cx);
                composer.set_selected_range(range, cx);
            })
        });
        draw(cx);
    };
    let written = |cx: &VisualTestContext| {
        app.read_with(cx, |app, cx| {
            let composer = app.composer.read(cx);
            let text = composer.value().to_string();
            let held = text[composer.selected_range()].to_owned();
            (text, held)
        })
    };
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("a good day".into(), window, cx)
    });
    select(2..2, &mut cx);
    assert!(shown(&mut cx, "format-bold").is_none(), "nothing selected");
    select(2..6, &mut cx);
    press(&mut cx, "format-bold");
    assert_eq!(written(&cx), ("a **good** day".into(), "good".into()));
    press(&mut cx, "format-color");
    press(&mut cx, "format-color-red");
    let red = "a {red|**good**} day".to_owned();
    assert_eq!(written(&cx), (red, "good".into()));
    assert!(shown(&mut cx, "format-bold").is_some(), "back to the marks");
    cx.simulate_keystrokes("ctrl-b");
    assert_eq!(written(&cx).0, "a {red|good} day");
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(written(&cx).0, "a {red|**good**} day");
}

/// The keyboard gets to the bar as the pointer does, and back to writing with
/// what it chose there.
#[gpui::test]
fn the_keyboard_reaches_the_bar_that_marks_text(cx: &mut TestAppContext) {
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    cx.update(|_, cx| bind_keys(cx));
    let a = ConversationId("!a:example.org".into());
    chat.update(&mut cx, |chat, cx| chat.open_conversation(a, cx));
    app.update_in(&mut cx, |app, window, cx| {
        app.set_composer("a good day".into(), window, cx);
        app.composer.update(cx, |composer, cx| {
            composer.focus(window, cx);
            composer.set_selected_range(2..6, cx);
        })
    });
    draw(&mut cx);
    let keys = |keys: &'static str, cx: &mut VisualTestContext| {
        for key in keys.split(' ') {
            cx.simulate_keystrokes(key);
            // Which presses a button.
            let keystroke = gpui::Keystroke::parse(key).unwrap();
            cx.simulate_event(KeyUpEvent { keystroke });
            draw(cx);
        }
    };
    let state = |cx: &mut VisualTestContext| {
        app.update_in(cx, |app, window, cx| {
            let composer = app.composer.read(cx);
            let text = composer.value().to_string();
            let held = text[composer.selected_range()].to_owned();
            let writing = composer.focus_handle(cx).is_focused(window);
            (text, held, writing, app.coloring.is_focused(window))
        })
    };
    let said = |text: &str, writing, coloring| (text.into(), "good".into(), writing, coloring);
    // Past the button that attaches files, which the bar stays for.
    keys("shift-tab", &mut cx);
    assert_eq!(state(&mut cx), said("a good day", false, false));
    assert!(shown(&mut cx, "format-bold").is_some());
    keys("shift-tab", &mut cx);
    assert_eq!(state(&mut cx), said("a good day", false, true));
    keys("enter", &mut cx);
    assert!(shown(&mut cx, "format-color-red").is_some());
    assert_eq!(state(&mut cx), said("a good day", false, true));
    keys("enter", &mut cx);
    assert!(shown(&mut cx, "format-bold").is_some(), "back again");
    assert_eq!(state(&mut cx), said("a good day", false, true));
    keys("enter tab enter", &mut cx);
    let red = "a {red|good} day";
    assert_eq!(state(&mut cx), said(red, true, false));
    // The first of the bar's eight.
    keys("shift-tab shift-tab shift-tab shift-tab", &mut cx);
    keys("shift-tab shift-tab shift-tab shift-tab", &mut cx);
    keys("shift-tab enter", &mut cx);
    let bold = "a **{red|good}** day";
    assert_eq!(state(&mut cx), said(bold, true, false));
    // Elsewhere the keys are not for the text, and the bar is gone.
    app.update_in(&mut cx, |app, window, cx| window.focus(&app.focus, cx));
    keys("ctrl-b", &mut cx);
    assert!(shown(&mut cx, "format-bold").is_none());
    assert_eq!(state(&mut cx), said(bold, false, false));
}

/// The accent and the contrast change at once, and stay so.
#[gpui::test]
fn the_accent_and_the_contrast_are_chosen_in_the_settings(cx: &mut TestAppContext) {
    use crate::theme::{Accent, Palette};
    let (mut cx, app, chat, _rx, _dir, _id) = chat_fixture(cx);
    let brand = |cx: &mut VisualTestContext| cx.update(|_, cx| Palette::get(cx).brand);
    let before = brand(&mut cx);
    app.update_in(&mut cx, |app, window, cx| {
        app.demo_settings(Some("Appearance"), window, cx)
    });
    press(&mut cx, "accent-Violet");
    let violet = brand(&mut cx);
    assert_ne!(violet, before);
    press(&mut cx, "high-contrast");
    assert_ne!(brand(&mut cx), violet);
    let look = chat.read_with(&cx, |chat, _| chat.look());
    assert_eq!((look.accent, look.high_contrast), (Accent::Violet, true));
    press(&mut cx, "accent-App");
    press(&mut cx, "high-contrast");
    assert_eq!(brand(&mut cx), before);
}

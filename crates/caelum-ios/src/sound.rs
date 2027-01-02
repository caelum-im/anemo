// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Sound through Caelum's own player. iOS wants to know what an app uses it
//! for, and the user allows the microphone.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use block2::RcBlock;
use caelum_audio::Audio;
use caelum_call::sound::{self, Io, Opened, Ringing, System};
use caelum_native::audio::NativeAudio;
use caelum_ui::{AudioDevice, AudioTask, CallDevice, InCall, PlaybackStatus};
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_avf_audio::{
    AVAudioSession, AVAudioSessionCategoryOptions, AVAudioSessionCategoryPlayAndRecord,
    AVAudioSessionCategoryPlayback, AVAudioSessionCategorySoloAmbient, AVAudioSessionModeDefault,
    AVAudioSessionModeVoiceChat, AVAudioSessionPortOverride,
};
use objc2_foundation::NSError;

/// What the sound is used for now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Uses {
    /// How many have it open. One that ends may do so after the next began.
    calls: u32,
    records: bool,
    rings: bool,
}

static USES: Mutex<Uses> = Mutex::new(Uses {
    calls: 0,
    records: false,
    rings: false,
});

fn session() -> Retained<AVAudioSession> {
    // SAFETY: there is one for the app, which any thread may use.
    unsafe { AVAudioSession::sharedInstance() }
}

/// Tells iOS of a change in what the sound is used for.
fn now(change: impl FnOnce(&mut Uses)) {
    let mut uses = USES.lock().unwrap_or_else(|e| e.into_inner());
    let before = *uses;
    change(&mut uses);
    if *uses == before {
        return;
    }
    if let Err(e) = tell(*uses) {
        log::warn!("the system does not take {:?}: {e}", *uses);
    }
}

fn tell(uses: Uses) -> Result<(), Retained<NSError>> {
    // SAFETY: these are AVFAudio's own names, from iOS 10 or earlier.
    let (category, mode, options) = unsafe {
        if uses.calls > 0 {
            (
                AVAudioSessionCategoryPlayAndRecord,
                AVAudioSessionModeVoiceChat,
                AVAudioSessionCategoryOptions::AllowBluetooth,
            )
        } else if uses.records {
            (
                AVAudioSessionCategoryPlayAndRecord,
                AVAudioSessionModeDefault,
                AVAudioSessionCategoryOptions::AllowBluetooth
                    | AVAudioSessionCategoryOptions::DefaultToSpeaker,
            )
        } else if uses.rings {
            // Silent when the device is.
            (
                AVAudioSessionCategorySoloAmbient,
                AVAudioSessionModeDefault,
                AVAudioSessionCategoryOptions::empty(),
            )
        } else {
            (
                AVAudioSessionCategoryPlayback,
                AVAudioSessionModeDefault,
                AVAudioSessionCategoryOptions::empty(),
            )
        }
    };
    let (Some(category), Some(mode)) = (category, mode) else {
        return Ok(());
    };
    // SAFETY: as above.
    unsafe { session().setCategory_mode_options_error(category, mode, options) }
}

/// Plays and records as on the desktop, and tells iOS so.
pub struct IosAudio {
    audio: NativeAudio,
    shared: Rc<Audio>,
    /// Counts the recordings that were given up, also before they started.
    turn: Rc<Cell<u64>>,
}

impl IosAudio {
    pub fn new(audio: Rc<Audio>) -> Self {
        // Not silent when the device is, as what plays was asked for.
        if let Err(e) = tell(Uses::default()) {
            log::warn!("the system does not take what the sound is for: {e}");
        }
        Self {
            audio: NativeAudio(audio.clone()),
            shared: audio,
            turn: Rc::default(),
        }
    }
}

impl AudioDevice for IosAudio {
    fn play(&self, path: &Path) -> Result<(), String> {
        self.audio.play(path)
    }

    fn pause(&self) {
        self.audio.pause();
    }

    fn resume(&self) {
        self.audio.resume();
    }

    fn stop(&self) {
        self.audio.stop();
    }

    fn seek(&self, position_ms: u64) {
        self.audio.seek(position_ms);
    }

    fn status(&self) -> Option<PlaybackStatus> {
        self.audio.status()
    }

    fn recording_extension(&self) -> String {
        self.audio.recording_extension()
    }

    fn start_recording(&self, path: &Path) -> AudioTask<()> {
        self.cancel_recording();
        let (turn, before) = (self.turn.clone(), self.turn.get());
        let (audio, path) = (NativeAudio(self.shared.clone()), path.to_owned());
        let (tell, told) = async_channel::bounded(1);
        let answered = RcBlock::new(move |allowed: Bool| {
            tell.try_send(allowed.as_bool()).ok();
        });
        // SAFETY: the block takes what iOS gives it, on any thread. iOS asks
        // the user the first time only.
        unsafe {
            session().requestRecordPermission(&answered);
        }
        Box::pin(async move {
            if !told.recv().await.unwrap_or(false) {
                return Err("This app may not use the microphone. Allow it in Settings.".to_owned());
            }
            if turn.get() != before {
                return Err("The recording was given up.".to_owned());
            }
            now(|uses| uses.records = true);
            let started = audio.start_recording(&path).await;
            if started.is_err() {
                now(|uses| uses.records = false);
            }
            started
        })
    }

    fn level(&self) -> f32 {
        self.audio.level()
    }

    fn finish_recording(&self) -> AudioTask<u64> {
        let finished = self.audio.finish_recording();
        now(|uses| uses.records = false);
        finished
    }

    fn cancel_recording(&self) {
        self.turn.set(self.turn.get() + 1);
        self.audio.cancel_recording();
        now(|uses| uses.records = false);
    }
}

/// The microphone and the speakers, for a call. iOS asks the user about the
/// microphone when the first call starts.
struct CallSound;

impl sound::Devices for CallSound {
    fn open(&self, io: Arc<Io>) -> Opened {
        now(|uses| uses.calls += 1);
        let opened = System.open(io);
        // For as long as the call has them: its thread may still be opening
        // them as the user hangs up.
        let in_use = InUse(opened.open);
        Opened {
            open: in_use.0.is_some().then(|| Box::new(in_use) as _),
            problem: opened.problem,
        }
    }
}

/// The open microphone and speakers of a call.
struct InUse(Option<Box<dyn sound::Open>>);

impl sound::Open for InUse {}

impl Drop for InUse {
    fn drop(&mut self) {
        self.0.take();
        now(|uses| uses.calls -= 1);
    }
}

#[derive(Default)]
pub struct IosCalls {
    ringing: RefCell<Option<Ringing>>,
    loudspeaker: Cell<bool>,
}

impl CallDevice for IosCalls {
    fn devices(&self) -> caelum_call::Devices {
        caelum_call::Devices {
            sound: Arc::new(CallSound),
            // caelum-camera has none for iOS yet.
            camera: None,
            screen: None,
            network: Default::default(),
            relayed: false,
        }
    }

    fn ring(&self, on: bool) {
        let mut ringing = self.ringing.borrow_mut();
        if !on {
            ringing.take();
        }
        now(|uses| uses.rings = on);
        if on && ringing.is_none() {
            *ringing = Some(Ringing::start());
        }
    }

    fn in_call(&self, call: Option<InCall>) {
        if call.is_none() {
            self.loudspeaker.set(false);
        }
    }

    fn loudspeaker(&self) -> Option<bool> {
        Some(self.loudspeaker.get())
    }

    fn set_loudspeaker(&self, on: bool) {
        let port = if on {
            AVAudioSessionPortOverride::Speaker
        } else {
            AVAudioSessionPortOverride::None
        };
        // SAFETY: both are ports it takes.
        match unsafe { session().overrideOutputAudioPort_error(port) } {
            Ok(()) => self.loudspeaker.set(on),
            Err(e) => log::warn!("the loudspeaker: {e}"),
        }
    }

    fn can_share_screen(&self) -> bool {
        false
    }
}

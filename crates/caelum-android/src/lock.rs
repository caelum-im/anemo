// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Asks for what unlocks the device, through `im.caelum.app.DeviceLock`, and
//! keeps the app out of screenshots, through `im.caelum.app.Screenshots`.

use std::rc::Rc;
use std::sync::Mutex;

use async_channel::{Receiver, Sender};
use caelum_ui::{DeviceAnswer, DeviceLock, ScreenshotHooks};
use gpui_mobile::android::jni as host;
use jni::objects::{JClass, JString, JValue};

/// Who waits for the answer. Asking again ends the wait of whoever asked
/// before.
static ASKED: Mutex<Option<Sender<DeviceAnswer>>> = Mutex::new(None);

pub fn device_lock() -> DeviceLock {
    DeviceLock {
        asks_for: "your fingerprint, face or screen lock",
        ask: Rc::new(ask),
    }
}

fn ask(why: &str) -> Receiver<DeviceAnswer> {
    let (tell, answer) = async_channel::bounded(1);
    *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(tell);
    let asked = host::with_env(|env| {
        let class = host::find_app_class(env, "im.caelum.app.DeviceLock")?;
        let why = env.new_string(why).map_err(|e| e.to_string())?;
        env.call_static_method(
            &class,
            jni::jni_str!("ask"),
            jni::jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&why)],
        )
        .map_err(|e| {
            env.exception_describe();
            env.exception_clear();
            e.to_string()
        })?;
        Ok(())
    });
    if let Err(e) = asked {
        log::warn!("asking to unlock the app: {e}");
        tell_asker(DeviceAnswer::Refused(Some(
            "Android could not ask for your screen lock.".to_owned(),
        )));
    }
    answer
}

fn tell_asker(answer: DeviceAnswer) {
    let asked = ASKED.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(asked) = asked {
        asked.try_send(answer).ok();
    }
}

/// Called by `im.caelum.app.DeviceLock` once the user answered, with what to
/// tell them, if anything.
#[unsafe(no_mangle)]
extern "system" fn Java_im_caelum_app_DeviceLock_nativeAnswered<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: JClass<'local>,
    answer: jni::sys::jint,
    why: JString<'local>,
) {
    let why = env
        .with_env(|env| -> jni::errors::Result<_> {
            match why.is_null() {
                true => Ok(None),
                false => why.try_to_string(env).map(Some),
            }
        })
        .resolve::<jni::errors::LogErrorAndDefault>();
    tell_asker(match answer {
        0 => DeviceAnswer::Unlocked,
        1 => DeviceAnswer::NotSetUp,
        3 => DeviceAnswer::Interrupted,
        _ => DeviceAnswer::Refused(why),
    });
}

pub fn screenshots() -> ScreenshotHooks {
    ScreenshotHooks {
        blocked: Rc::new(|| {
            let blocked = host::with_env(|env| {
                let class = host::find_app_class(env, "im.caelum.app.Screenshots")?;
                env.call_static_method(&class, jni::jni_str!("blocked"), jni::jni_sig!("()Z"), &[])
                    .and_then(|blocked| blocked.z())
                    .map_err(|e| {
                        env.exception_describe();
                        env.exception_clear();
                        e.to_string()
                    })
            });
            blocked.unwrap_or_else(|e| {
                log::warn!("asking whether screenshots are blocked: {e}");
                false
            })
        }),
        block: Rc::new(|on| {
            let result = host::with_env(|env| {
                let class = host::find_app_class(env, "im.caelum.app.Screenshots")?;
                env.call_static_method(
                    &class,
                    jni::jni_str!("block"),
                    jni::jni_sig!("(Z)V"),
                    &[JValue::Bool(on)],
                )
                .map_err(|e| {
                    env.exception_describe();
                    env.exception_clear();
                    e.to_string()
                })?;
                Ok(())
            });
            if let Err(e) = result {
                log::warn!("blocking screenshots: {e}");
            }
        }),
    }
}

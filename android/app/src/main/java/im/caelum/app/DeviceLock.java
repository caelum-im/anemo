// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.
package im.caelum.app;

import android.app.Activity;
import android.app.KeyguardManager;
import android.content.Intent;
import android.hardware.biometrics.BiometricManager.Authenticators;
import android.hardware.biometrics.BiometricPrompt;
import android.os.Build;
import android.os.CancellationSignal;
import android.util.Log;

/**
 * Asks for what unlocks the device: a fingerprint, a face, or its PIN,
 * pattern or password. Android's own dialog does it, and before Android 11
 * the screen that confirms the PIN, which takes a fingerprint too.
 */
public final class DeviceLock {
    static final int REQUEST = 11;

    // What nativeAnswered is told; must match crates/caelum-android/src/lock.rs.
    private static final int UNLOCKED = 0;
    private static final int NOT_SET_UP = 1;
    private static final int REFUSED = 2;
    private static final int INTERRUPTED = 3;

    private DeviceLock() {}

    /** Asks, under this title. Called from Rust on any thread. */
    public static void ask(String title) {
        MainActivity activity = MainActivity.current();
        if (activity == null) {
            nativeAnswered(REFUSED, null);
            return;
        }
        activity.runOnUiThread(() -> {
            try {
                show(activity, title);
            } catch (RuntimeException e) {
                Log.w(BuildConfig.FLAVOR, "cannot ask to unlock the app", e);
                nativeAnswered(REFUSED, "Android could not ask for your screen lock.");
            }
        });
    }

    @SuppressWarnings("deprecation")
    private static void show(MainActivity activity, String title) {
        KeyguardManager keyguard = activity.getSystemService(KeyguardManager.class);
        if (!keyguard.isDeviceSecure()) {
            nativeAnswered(NOT_SET_UP, null);
            return;
        }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            Intent confirm = keyguard.createConfirmDeviceCredentialIntent(title, null);
            if (confirm == null) nativeAnswered(NOT_SET_UP, null);
            else activity.startActivityForResult(confirm, REQUEST);
            return;
        }
        new BiometricPrompt.Builder(activity)
                .setTitle(title)
                .setAllowedAuthenticators(
                        Authenticators.BIOMETRIC_WEAK | Authenticators.DEVICE_CREDENTIAL)
                .build()
                .authenticate(new CancellationSignal(), activity.getMainExecutor(),
                        new BiometricPrompt.AuthenticationCallback() {
                            @Override public void onAuthenticationSucceeded(
                                    BiometricPrompt.AuthenticationResult result) {
                                nativeAnswered(UNLOCKED, null);
                            }

                            // A finger that is not known is no error: the
                            // dialog goes on asking.
                            @Override public void onAuthenticationError(
                                    int code, CharSequence why) {
                                if (code == BiometricPrompt.BIOMETRIC_ERROR_CANCELED) {
                                    nativeAnswered(INTERRUPTED, null);
                                    return;
                                }
                                boolean left =
                                        code == BiometricPrompt.BIOMETRIC_ERROR_USER_CANCELED;
                                nativeAnswered(REFUSED,
                                        left || why == null ? null : why.toString());
                            }
                        });
    }

    /** What came back from the screen that confirms the PIN. */
    static void answered(int result) {
        nativeAnswered(result == Activity.RESULT_OK ? UNLOCKED : REFUSED, null);
    }

    private static native void nativeAnswered(int answer, String why);
}

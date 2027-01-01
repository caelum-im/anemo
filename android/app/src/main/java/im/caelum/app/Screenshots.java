// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.
package im.caelum.app;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.view.WindowManager;

/**
 * Keeps the app out of screenshots, recordings, shared screens and the
 * pictures in the recent apps, if the user chose so. Kept here rather than in
 * Rust, as it has to hold before the library runs.
 */
public final class Screenshots {
    private static final String PREFERENCES = "screenshots";
    private static final String KEY_BLOCKED = "blocked";

    private Screenshots() {}

    /** Called from Rust. */
    public static boolean blocked() {
        Context context = MainActivity.appContext();
        return context != null && blocked(context);
    }

    /** Called from Rust. */
    public static void block(boolean on) {
        Context context = MainActivity.appContext();
        if (context == null) return;
        // Written before returning: the app may be closed right after.
        preferences(context).edit().putBoolean(KEY_BLOCKED, on).commit();
        follow(MainActivity.current());
        follow(IncomingCallActivity.current());
    }

    private static void follow(Activity activity) {
        if (activity != null) activity.runOnUiThread(() -> apply(activity));
    }

    /** Has the window of an activity follow the choice. */
    static void apply(Activity activity) {
        int secure = WindowManager.LayoutParams.FLAG_SECURE;
        activity.getWindow().setFlags(blocked(activity) ? secure : 0, secure);
    }

    private static boolean blocked(Context context) {
        return preferences(context).getBoolean(KEY_BLOCKED, false);
    }

    private static SharedPreferences preferences(Context context) {
        return context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE);
    }
}

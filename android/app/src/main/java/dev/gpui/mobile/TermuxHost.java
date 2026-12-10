// Starts the extension host inside Termux with its RUN_COMMAND broadcast: the APK may not exec Bun itself, and the two
// apps share no files, so the host connects back to the app's loopback socket. See android/termux/README.md.
package dev.gpui.mobile;

import android.app.Activity;
import android.content.Intent;

public final class TermuxHost {
    private TermuxHost() {}

    public static boolean startPtyDaemon(Activity activity, String port, String script, String workdir) {
        return start(activity, new String[] { script, port }, workdir);
    }

    public static boolean start(Activity activity, String port, String script, String bundle, String preload, String workdir) {
        return start(activity, new String[] { script, port, bundle, preload }, workdir);
    }

    /** RUN_COMMAND is a service (`com.termux.app.RunCommandService`), not a broadcast receiver. */
    private static boolean start(Activity activity, String[] arguments, String workdir) {
        Intent intent = new Intent("com.termux.RUN_COMMAND");
        intent.setClassName("com.termux", "com.termux.app.RunCommandService");
        intent.putExtra("com.termux.RUN_COMMAND_PATH", "/data/data/com.termux/files/usr/bin/bash");
        intent.putExtra("com.termux.RUN_COMMAND_ARGUMENTS", arguments);
        intent.putExtra("com.termux.RUN_COMMAND_WORKDIR", workdir);
        intent.putExtra("com.termux.RUN_COMMAND_BACKGROUND", true);
        try {
            return activity.startService(intent) != null;
        } catch (Exception error) {
            android.util.Log.w("VSRustium", "Termux RUN_COMMAND failed", error);
            return false;
        }
    }
}

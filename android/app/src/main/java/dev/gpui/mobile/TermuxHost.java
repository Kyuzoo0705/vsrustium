// Starts the extension host inside Termux with its RUN_COMMAND broadcast: the APK may not exec Bun itself, and the two
// apps share no files, so the host connects back to the app's loopback socket. See android/termux/README.md.
package dev.gpui.mobile;

import android.app.Activity;
import android.content.Intent;

public final class TermuxHost {
    private TermuxHost() {}

    public static boolean startPtyDaemon(Activity activity, String port, String script, String workdir) {
        Intent intent = new Intent("com.termux.RUN_COMMAND");
        intent.setPackage("com.termux");
        intent.putExtra("com.termux.RUN_COMMAND_PATH", "/data/data/com.termux/files/usr/bin/bash");
        intent.putExtra("com.termux.RUN_COMMAND_ARGUMENTS", new String[] { script, port });
        intent.putExtra("com.termux.RUN_COMMAND_WORKDIR", workdir);
        intent.putExtra("com.termux.RUN_COMMAND_BACKGROUND", true);
        activity.sendBroadcast(intent);
        return true;
    }

    public static boolean start(Activity activity, String port, String script, String bundle, String preload, String workdir) {
        Intent intent = new Intent("com.termux.RUN_COMMAND");
        intent.setPackage("com.termux");
        intent.putExtra("com.termux.RUN_COMMAND_PATH", "/data/data/com.termux/files/usr/bin/bash");
        intent.putExtra("com.termux.RUN_COMMAND_ARGUMENTS", new String[] { script, port, bundle, preload });
        intent.putExtra("com.termux.RUN_COMMAND_WORKDIR", workdir);
        intent.putExtra("com.termux.RUN_COMMAND_BACKGROUND", true);
        activity.sendBroadcast(intent);
        return true;
    }
}

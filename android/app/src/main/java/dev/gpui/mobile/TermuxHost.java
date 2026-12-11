// Starts the extension host inside Termux with its RUN_COMMAND service: the APK may not exec Bun itself, and the two
// apps share no files, so the host connects back to the app's loopback socket. See android/termux/README.md.
package dev.gpui.mobile;

import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;

public final class TermuxHost {
    /** Termux declares this permission dangerous: declaring it in the manifest does not grant it. */
    private static final String RUN_COMMAND = "com.termux.permission.RUN_COMMAND";
    public static final int RUN_COMMAND_REQUEST = 0x5452;
    /** How long a host start waits for the user to grant the permission. */
    private static final long PERMISSION_TIMEOUT_MS = 60_000;
    private static volatile boolean requested;

    private TermuxHost() {}

    public static boolean hasRunCommandPermission(Activity activity) {
        return activity.checkSelfPermission(RUN_COMMAND) == PackageManager.PERMISSION_GRANTED;
    }

    /** Shows the permission dialog once per process; safe from any thread. */
    public static void requestRunCommandPermission(Activity activity) {
        if (hasRunCommandPermission(activity) || requested) return;
        requested = true;
        Runnable request = () -> {
            if (!hasRunCommandPermission(activity)) {
                try {
                    activity.requestPermissions(new String[] { RUN_COMMAND }, RUN_COMMAND_REQUEST);
                } catch (Exception error) {
                    android.util.Log.w("VSRustium", "Termux RUN_COMMAND permission request failed", error);
                }
            }
        };
        if (android.os.Looper.myLooper() == android.os.Looper.getMainLooper()) {
            request.run();
        } else {
            activity.runOnUiThread(request);
        }
    }

    /** Waits until the permission is granted, asking the UI thread to show the dialog once. */
    private static boolean ensureRunCommandPermission(Activity activity) {
        if (hasRunCommandPermission(activity)) return true;
        requestRunCommandPermission(activity);
        // The dialog's answer arrives on the UI thread: waiting there would block it.
        if (android.os.Looper.myLooper() == android.os.Looper.getMainLooper()) return false;
        long deadline = System.currentTimeMillis() + PERMISSION_TIMEOUT_MS;
        while (System.currentTimeMillis() < deadline) {
            if (hasRunCommandPermission(activity)) return true;
            try {
                Thread.sleep(100);
            } catch (InterruptedException interrupted) {
                Thread.currentThread().interrupt();
                return false;
            }
        }
        return hasRunCommandPermission(activity);
    }

    public static boolean startPtyDaemon(Activity activity, String port, String script, String workdir) {
        return start(activity, new String[] { script, port }, workdir);
    }

    public static boolean start(Activity activity, String port, String script, String bundle, String preload, String workdir) {
        return start(activity, new String[] { script, port, bundle, preload }, workdir);
    }

    /** RUN_COMMAND is a service (`com.termux.app.RunCommandService`), not a broadcast receiver. */
    private static boolean start(Activity activity, String[] arguments, String workdir) {
        if (!ensureRunCommandPermission(activity)) {
            android.util.Log.w("VSRustium", "Termux RUN_COMMAND permission was not granted");
            return false;
        }
        Intent intent = new Intent("com.termux.RUN_COMMAND");
        intent.setClassName("com.termux", "com.termux.app.RunCommandService");
        intent.putExtra("com.termux.RUN_COMMAND_PATH", "/data/data/com.termux/files/usr/bin/bash");
        intent.putExtra("com.termux.RUN_COMMAND_ARGUMENTS", arguments);
        intent.putExtra("com.termux.RUN_COMMAND_WORKDIR", workdir);
        intent.putExtra("com.termux.RUN_COMMAND_BACKGROUND", true);
        try {
            boolean started = activity.startService(intent) != null;
            android.util.Log.i("VSRustium", "Termux RUN_COMMAND " + (started ? "accepted" : "returned no component"));
            return started;
        } catch (Exception error) {
            android.util.Log.w("VSRustium", "Termux RUN_COMMAND failed", error);
            return false;
        }
    }
}

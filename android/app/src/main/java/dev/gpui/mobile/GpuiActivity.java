package dev.gpui.mobile;

import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.view.WindowManager;

/**
 * VSRustium's NativeActivity: {@link GpuiInputActivity} already loads the Rust library named by the
 * `android.app.lib_name` meta-data and owns the IME proxy. This class keeps the app immersive and the screen on.
 */
public class GpuiActivity extends GpuiInputActivity {
    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        hideSystemBars();
        // The Termux permission is dangerous and has no runtime grant by default; ask for it before the host starts.
        // All-files access is requested once it is granted (see onRequestPermissionsResult).
        if (TermuxHost.hasRunCommandPermission(this)) {
            SharedStorage.request(this);
        } else {
            TermuxHost.requestRunCommandPermission(this);
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(requestCode, permissions, results);
        if (requestCode != TermuxHost.RUN_COMMAND_REQUEST) return;
        // The settings screen must open after the permission dialog, not over it: a dialog covered by another
        // activity is cancelled. Storage is wanted even when the grant was denied, so Open Folder still works.
        new Handler(Looper.getMainLooper()).postDelayed(() -> SharedStorage.request(this), 500);
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    private void hideSystemBars() {
        View decor = getWindow().getDecorView();
        decor.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
    }
}

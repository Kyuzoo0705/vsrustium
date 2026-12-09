// Extracts the packaged app tree (product.json and the built-in extensions) into this app's shared media folder on
// first launch. Termux reads the same tree for the extension host, and the APK can write its own Android/media dir.
package dev.gpui.mobile;

import android.app.Activity;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

public final class StageApp {
    private StageApp() {}

    public static boolean stage(Activity activity) {
        File app = new File(activity.getExternalMediaDirs()[0], "app");
        if (new File(app, "product.json").exists()) {
            return true;
        }
        try (InputStream raw = activity.getAssets().open("shared-app.zip"); ZipInputStream zip = new ZipInputStream(raw)) {
            byte[] buffer = new byte[65536];
            String root = app.getCanonicalPath() + File.separator;
            ZipEntry entry;
            while ((entry = zip.getNextEntry()) != null) {
                File target = new File(app, entry.getName());
                if (!target.getCanonicalPath().startsWith(root)) {
                    continue;
                }
                if (entry.isDirectory()) {
                    target.mkdirs();
                    continue;
                }
                target.getParentFile().mkdirs();
                try (OutputStream out = new FileOutputStream(target)) {
                    int read;
                    while ((read = zip.read(buffer)) > 0) {
                        out.write(buffer, 0, read);
                    }
                }
            }
            return true;
        } catch (IOException error) {
            return false;
        }
    }
}

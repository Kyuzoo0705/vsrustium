// Extracts the packaged app tree (product.json and the built-in extensions) into this app's shared media folder.
// Termux reads the same tree for the extension host, and the APK can write its own Android/media dir. The tree is
// staged again after every APK update: a new build's built-ins must not be left behind from the old one.
package dev.gpui.mobile;

import android.app.Activity;
import android.content.pm.PackageInfo;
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
        File[] media = activity.getExternalMediaDirs();
        if (media == null || media.length == 0 || media[0] == null) {
            return false;
        }
        File app = new File(media[0], "app");
        File marker = new File(app, ".staged");
        String version = version(activity);
        if (marker.isFile() && version.equals(read(marker))) {
            return true;
        }
        // A partial earlier extract or another build's tree: start clean so no stale built-in survives.
        delete(app);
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
            // Written last: an interrupted extract stages again on the next launch.
            try (OutputStream out = new FileOutputStream(marker)) {
                out.write(version.getBytes());
            }
            return true;
        } catch (IOException error) {
            return false;
        }
    }

    private static String version(Activity activity) {
        try {
            PackageInfo info = activity.getPackageManager().getPackageInfo(activity.getPackageName(), 0);
            return String.valueOf(info.lastUpdateTime);
        } catch (Exception error) {
            return "";
        }
    }

    private static String read(File file) {
        // InputStream.readAllBytes is API 33; the minSdk is 26.
        try (java.io.BufferedReader in = new java.io.BufferedReader(new java.io.FileReader(file))) {
            String line = in.readLine();
            return line == null ? "" : line;
        } catch (IOException error) {
            return "";
        }
    }

    private static void delete(File file) {
        File[] children = file.listFiles();
        if (children != null) {
            for (File child : children) {
                delete(child);
            }
        }
        file.delete();
    }
}

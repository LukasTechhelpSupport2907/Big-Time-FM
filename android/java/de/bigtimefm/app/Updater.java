package de.bigtimefm.app;

import android.app.Notification;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInstaller;
import android.net.Uri;
import android.provider.Settings;
import android.util.Log;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * Installiert die von Rust geladene und geprüfte APK. Ab Android 12 ohne Nachfrage,
 * sobald die App einmal Apps installieren darf; davor fragt Android selbst nach.
 */
public class Updater extends BroadcastReceiver {
    /** Wartet darauf, dass die App Apps installieren darf. */
    private static String waiting;

    /** Zurück aus den Einstellungen: mit dem Update weitermachen. */
    static void resume(Context c) {
        if (waiting != null && mayInstall(c)) {
            install(c, waiting);
        }
    }

    /** Vor Android 8 gilt die Einstellung „Unbekannte Quellen“ des Geräts. */
    private static boolean mayInstall(Context c) {
        return android.os.Build.VERSION.SDK_INT < 26 || c.getPackageManager().canRequestPackageInstalls();
    }

    static void install(final Context c, final String path) {
        if (!mayInstall(c)) {
            waiting = path;
            ask(c, "Updates erlauben", "Antippen und einmal erlauben. Danach installiert die App Updates selbst.",
                    new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + c.getPackageName())));
            return;
        }
        waiting = null;
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    commit(c, new File(path));
                } catch (Exception e) {
                    Log.w("BigTimeFM", "Update", e);
                    Notes.show(c, "Update fehlgeschlagen", "Die neue Version ließ sich nicht installieren.");
                }
            }
        }).start();
    }

    private static void commit(Context c, File apk) throws Exception {
        PackageInstaller installer = c.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(c.getPackageName());
        if (android.os.Build.VERSION.SDK_INT >= 31) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        }
        int id = installer.createSession(params);
        try (PackageInstaller.Session session = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(apk); OutputStream out = session.openWrite("app.apk", 0, apk.length())) {
                byte[] buffer = new byte[65536];
                for (int n; (n = in.read(buffer)) > 0; ) {
                    out.write(buffer, 0, n);
                }
                session.fsync(out);
            }
            // Android ergänzt den Status, deshalb veränderlich
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (android.os.Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            session.commit(PendingIntent.getBroadcast(c, id, new Intent(c, Updater.class), flags).getIntentSender());
        }
    }

    private static void ask(Context c, String title, String body, Intent open) {
        open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        Notes.channel(c, "update", "Updates", NotificationManager.IMPORTANCE_HIGH);
        Notification n = Notes.builder(c, "update")
                .setSmallIcon(R.drawable.ic_status)
                .setContentTitle(title)
                .setContentText(body)
                .setStyle(new Notification.BigTextStyle().bigText(body))
                .setContentIntent(PendingIntent.getActivity(c, 2, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT))
                .setAutoCancel(true)
                .build();
        Notes.manager(c).notify(title.hashCode(), n);
        // Ist die App offen, gleich zeigen (Fire TV hat keine Meldungsleiste)
        try {
            c.startActivity(open);
        } catch (Exception e) {
            Log.w("BigTimeFM", "Update-Nachfrage", e);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onReceive(Context c, Intent intent) {
        int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            Intent confirm = intent.getParcelableExtra(Intent.EXTRA_INTENT);
            if (confirm != null) {
                ask(c, "Update bestätigen", "Antippen, um die neue Version zu installieren.", confirm);
            }
        } else if (status != PackageInstaller.STATUS_SUCCESS) {
            Notes.show(c, "Update fehlgeschlagen", String.valueOf(intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)));
        }
    }
}

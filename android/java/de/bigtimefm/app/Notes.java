package de.bigtimefm.app;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.os.Build;

/** Meldungen zum Sendeplan. */
final class Notes {
    static void channel(Context c, String id, String name, int importance) {
        if (Build.VERSION.SDK_INT >= 26) {
            manager(c).createNotificationChannel(new NotificationChannel(id, name, importance));
        }
    }

    static NotificationManager manager(Context c) {
        return (NotificationManager) c.getSystemService(Context.NOTIFICATION_SERVICE);
    }

    /** Vor Android 8 gibt es keine Kanäle. */
    @SuppressWarnings("deprecation")
    static Notification.Builder builder(Context c, String channel) {
        return Build.VERSION.SDK_INT >= 26 ? new Notification.Builder(c, channel) : new Notification.Builder(c);
    }

    static PendingIntent openApp(Context c) {
        return PendingIntent.getActivity(c, 0, new Intent(c, MainActivity.class), PendingIntent.FLAG_IMMUTABLE);
    }

    static void show(Context c, String title, String body) {
        channel(c, "plan", "Sendeplan und Erinnerungen", NotificationManager.IMPORTANCE_HIGH);
        Notification n = builder(c, "plan")
                .setSmallIcon(R.drawable.ic_status)
                .setColor(c.getResources().getColor(R.color.akzent))
                .setContentTitle(title)
                .setContentText(body)
                .setStyle(new Notification.BigTextStyle().bigText(body))
                .setContentIntent(openApp(c))
                .setAutoCancel(true)
                .build();
        manager(c).notify((title + body).hashCode(), n);
    }
}

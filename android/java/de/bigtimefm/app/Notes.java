package de.bigtimefm.app;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;

/** Meldungen zum Sendeplan. */
final class Notes {
    static void channel(Context c, String id, String name, int importance) {
        c.getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel(id, name, importance));
    }

    static PendingIntent openApp(Context c) {
        return PendingIntent.getActivity(c, 0, new Intent(c, MainActivity.class), PendingIntent.FLAG_IMMUTABLE);
    }

    static void show(Context c, String title, String body) {
        channel(c, "plan", "Sendeplan und Erinnerungen", NotificationManager.IMPORTANCE_HIGH);
        Notification n = new Notification.Builder(c, "plan")
                .setSmallIcon(R.drawable.ic_status)
                .setColor(c.getColor(R.color.akzent))
                .setContentTitle(title)
                .setContentText(body)
                .setStyle(new Notification.BigTextStyle().bigText(body))
                .setContentIntent(openApp(c))
                .setAutoCancel(true)
                .build();
        c.getSystemService(NotificationManager.class).notify((title + body).hashCode(), n);
    }
}

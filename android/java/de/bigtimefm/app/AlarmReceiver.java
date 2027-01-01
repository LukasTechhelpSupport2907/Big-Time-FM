package de.bigtimefm.app;

import android.app.AlarmManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.util.Log;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Systemwecker: lässt Rust den Sendeplan prüfen, zeigt fällige Meldungen und
 * stellt sich selbst neu (zur nächsten Erinnerung, spätestens in 15 Minuten).
 */
public class AlarmReceiver extends BroadcastReceiver {
    private static final long CHECK = 15 * 60 * 1000L;

    @Override
    public void onReceive(Context context, Intent intent) {
        final Context c = context.getApplicationContext();
        final PendingResult result = goAsync();
        // Sofort einen Folgewecker stellen, falls der Durchlauf abbricht
        schedule(c, System.currentTimeMillis() + CHECK);
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    check(c);
                } finally {
                    result.finish();
                }
            }
        }).start();
    }

    static synchronized void check(Context c) {
        try {
            long now = System.currentTimeMillis();
            JSONObject o = new JSONObject(Core.tick(c.getFilesDir().getAbsolutePath(), now));
            JSONArray notices = o.getJSONArray("notices");
            for (int i = 0; i < notices.length(); i++) {
                JSONObject n = notices.getJSONObject(i);
                Notes.show(c, n.getString("title"), n.getString("body"));
            }
            long next = now + CHECK;
            if (!o.isNull("next")) {
                next = Math.min(next, o.getLong("next"));
            }
            schedule(c, Math.max(next, now + 30 * 1000L));
            if (!MainActivity.alive) {
                Icons.apply(c);
            }
        } catch (Exception e) {
            Log.w("BigTimeFM", "Planprüfung", e);
        }
    }

    static void schedule(Context c, long at) {
        AlarmManager alarms = (AlarmManager) c.getSystemService(Context.ALARM_SERVICE);
        PendingIntent p = PendingIntent.getBroadcast(c, 1, new Intent(c, AlarmReceiver.class), PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
        if (android.os.Build.VERSION.SDK_INT < 23) {
            alarms.setExact(AlarmManager.RTC_WAKEUP, at, p);
            return;
        }
        try {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, p);
        } catch (SecurityException e) {
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, p);
        }
    }
}

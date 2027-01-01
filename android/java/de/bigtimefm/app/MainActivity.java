package de.bigtimefm.app;

import android.Manifest;
import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.util.Log;
import android.view.View;
import android.view.WindowInsets;
import android.widget.EditText;
import org.json.JSONArray;
import org.json.JSONObject;

/** Fenster der App: zeichnen und rechnen übernimmt Rust, hier nur Android-Dienste. */
public class MainActivity extends NativeActivity {
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable pump = new Runnable() {
        @Override
        public void run() {
            try {
                pump();
            } catch (Exception e) {
                Log.w("BigTimeFM", "Abgleich", e);
            }
            handler.postDelayed(this, 400);
        }
    };

    /** Ist gerade ein Fenster da? Dann bleibt das Startsymbol, wie es ist. */
    static volatile boolean alive;

    @Override
    protected void onCreate(Bundle state) {
        // Muss vor dem Start der nativen Seite passieren
        float scale = Settings.Global.getFloat(getContentResolver(), Settings.Global.ANIMATOR_DURATION_SCALE, 1f);
        Core.init(getFilesDir().getAbsolutePath(), scale == 0f ? 1 : 0);
        super.onCreate(state);
        alive = true;
        getWindow().getDecorView().setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
            @Override
            @SuppressWarnings("deprecation")
            public WindowInsets onApplyWindowInsets(View v, WindowInsets insets) {
                // Die native Fläche liegt hinter den Systemleisten
                int[] at = new int[2];
                v.getLocationInWindow(at);
                Core.insets(insets.getSystemWindowInsetTop(), insets.getSystemWindowInsetBottom());
                return v.onApplyWindowInsets(insets);
            }
        });
        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS}, 1);
        }
        handler.post(pump);
    }

    @Override
    protected void onResume() {
        super.onResume();
        Updater.resume(getApplicationContext());
        final android.content.Context c = getApplicationContext();
        new Thread(new Runnable() {
            @Override
            public void run() {
                AlarmReceiver.check(c);
            }
        }).start();
    }

    private void pump() throws Exception {
        JSONObject o = new JSONObject(Core.poll());
        boolean playing = o.getBoolean("playing");
        RadioService service = RadioService.running;
        if (service != null) {
            service.update(playing, o.optString("title"), o.optString("dj"), o.optBoolean("media", true));
        } else if (playing) {
            Intent start = new Intent(this, RadioService.class);
            if (Build.VERSION.SDK_INT >= 26) {
                startForegroundService(start);
            } else {
                startService(start);
            }
        }
        JSONArray actions = o.getJSONArray("actions");
        for (int i = 0; i < actions.length(); i++) {
            act(actions.getJSONObject(i));
        }
    }

    private void act(JSONObject a) throws Exception {
        String what = a.getString("do");
        if (what.equals("open")) {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(a.getString("url"))));
            } catch (android.content.ActivityNotFoundException e) {
                android.widget.Toast.makeText(this, "Kein Browser gefunden", android.widget.Toast.LENGTH_LONG).show();
            }
        } else if (what.equals("twitch")) {
            startActivity(new Intent(this, TwitchActivity.class));
        } else if (what.equals("download")) {
            download(a.getString("url"), a.getString("name"));
        } else if (what.equals("install")) {
            Updater.install(this, a.getString("path"));
        } else if (what.equals("notify")) {
            Notes.show(this, a.getString("title"), a.getString("body"));
        } else if (what.equals("background")) {
            moveTaskToBack(true);
        } else if (what.equals("search")) {
            final EditText field = new EditText(this);
            field.setSingleLine(true);
            new AlertDialog.Builder(this)
                    .setTitle("Titel oder Interpret")
                    .setView(field)
                    .setPositiveButton("Suchen", new DialogInterface.OnClickListener() {
                        @Override
                        public void onClick(DialogInterface d, int which) {
                            Core.control("search", field.getText().toString());
                        }
                    })
                    .setNegativeButton("Abbrechen", null)
                    .show();
        }
    }

    /** Lädt die neue Version in den Download-Ordner; ein Tipp auf die Meldung installiert sie. */
    private void download(String url, String name) {
        // Vor Android 10 bräuchte der Download-Ordner eine Speicher-Berechtigung
        if (Build.VERSION.SDK_INT < 29) {
            return;
        }
        android.app.DownloadManager.Request r = new android.app.DownloadManager.Request(Uri.parse(url));
        r.setTitle("BigTimeFM Update");
        r.setDescription("Zum Installieren antippen");
        r.setMimeType("application/vnd.android.package-archive");
        r.setNotificationVisibility(android.app.DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
        r.setDestinationInExternalPublicDir(android.os.Environment.DIRECTORY_DOWNLOADS, name);
        ((android.app.DownloadManager) getSystemService(DOWNLOAD_SERVICE)).enqueue(r);
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        moveTaskToBack(true);
    }

    /**
     * Wird die Oberfläche zerstört, beendet sich die App vollständig. Die native
     * Seite kann im selben Prozess kein zweites Fenster aufbauen.
     */
    @Override
    protected void onDestroy() {
        handler.removeCallbacks(pump);
        if (RadioService.running != null) {
            RadioService.running.finish();
        } else {
            Core.control("quit", "");
        }
        Icons.apply(getApplicationContext());
        super.onDestroy();
        System.exit(0);
    }
}

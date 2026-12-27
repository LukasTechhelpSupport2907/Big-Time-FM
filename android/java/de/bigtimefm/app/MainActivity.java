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

    @Override
    protected void onCreate(Bundle state) {
        // Muss vor dem Start der nativen Seite passieren
        float scale = Settings.Global.getFloat(getContentResolver(), Settings.Global.ANIMATOR_DURATION_SCALE, 1f);
        Core.init(getFilesDir().getAbsolutePath(), scale == 0f ? 1 : 0);
        super.onCreate(state);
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
            startForegroundService(new Intent(this, RadioService.class));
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
        } else if (what.equals("install")) {
            install(a.getString("path"));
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

    /** Übergibt die geladene APK dem System; Android fragt selbst noch einmal nach. */
    private void install(final String path) {
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    UpdateReceiver.install(getApplicationContext(), new java.io.File(path));
                } catch (Exception e) {
                    Log.w("BigTimeFM", "Update", e);
                    UpdateReceiver.toast(getApplicationContext(), "Update fehlgeschlagen: " + e.getMessage());
                }
            }
        }).start();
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
        super.onDestroy();
        System.exit(0);
    }
}

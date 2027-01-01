package de.bigtimefm.app;

import android.app.Notification;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.graphics.BitmapFactory;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.net.wifi.WifiManager;
import android.os.Build;
import android.os.IBinder;
import android.os.PowerManager;

/** Hält die Wiedergabe im Hintergrund am Leben: Medienanzeige, Sperrbildschirm, Audiofokus. */
public class RadioService extends Service implements AudioManager.OnAudioFocusChangeListener {
    static RadioService running;
    private MediaSession session;
    private Object focus; // AudioFocusRequest, erst ab Android 8
    private PowerManager.WakeLock wake;
    private WifiManager.WifiLock wifi;
    private boolean playing;
    private boolean resumeAfterLoss;
    private String title = "";
    private String dj = "";
    private boolean detailed = true;

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    @Override
    public void onCreate() {
        super.onCreate();
        running = this;
        Notes.channel(this, "radio", "Wiedergabe", NotificationManager.IMPORTANCE_LOW);
        session = new MediaSession(this, "BigTimeFM");
        session.setFlags(MediaSession.FLAG_HANDLES_MEDIA_BUTTONS | MediaSession.FLAG_HANDLES_TRANSPORT_CONTROLS);
        session.setCallback(new MediaSession.Callback() {
            @Override
            public void onPlay() {
                Core.control("play", "");
            }

            @Override
            public void onPause() {
                Core.control("stop", "");
            }

            @Override
            public void onStop() {
                finish();
            }
        });
        session.setActive(true);
        wake = ((PowerManager) getSystemService(POWER_SERVICE)).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "bigtimefm:radio");
        wifi = ((WifiManager) getApplicationContext().getSystemService(WIFI_SERVICE)).createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "bigtimefm");
        if (Build.VERSION.SDK_INT >= 26) {
            focus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                    .setOnAudioFocusChangeListener(this)
                    .build();
        }
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        String action = intent == null ? null : intent.getAction();
        show();
        if ("play".equals(action)) {
            Core.control("play", "");
        } else if ("pause".equals(action)) {
            resumeAfterLoss = false;
            Core.control("stop", "");
        } else if ("end".equals(action)) {
            finish();
        }
        return START_NOT_STICKY;
    }

    /** Aktueller Zustand aus Rust. */
    void update(boolean now, String newTitle, String newDj, boolean media) {
        boolean changed = now != playing || !newTitle.equals(title) || !newDj.equals(dj) || media != detailed;
        boolean started = now && !playing;
        playing = now;
        title = newTitle;
        dj = newDj;
        detailed = media;
        if (started) {
            resumeAfterLoss = false;
            if (requestFocus() != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) {
                Core.control("stop", "");
            }
            if (!wake.isHeld()) {
                wake.acquire();
            }
            wifi.acquire();
        } else if (!now) {
            release();
        }
        if (changed) {
            show();
        }
    }

    private AudioManager audio() {
        return (AudioManager) getSystemService(AUDIO_SERVICE);
    }

    @SuppressWarnings("deprecation")
    private int requestFocus() {
        if (Build.VERSION.SDK_INT >= 26) {
            return audio().requestAudioFocus((AudioFocusRequest) focus);
        }
        return audio().requestAudioFocus(this, AudioManager.STREAM_MUSIC, AudioManager.AUDIOFOCUS_GAIN);
    }

    @SuppressWarnings("deprecation")
    private void abandonFocus() {
        if (Build.VERSION.SDK_INT >= 26) {
            audio().abandonAudioFocusRequest((AudioFocusRequest) focus);
        } else {
            audio().abandonAudioFocus(this);
        }
    }

    private void release() {
        if (wake.isHeld()) {
            wake.release();
        }
        if (wifi.isHeld()) {
            wifi.release();
        }
    }

    private PendingIntent command(String action, int code) {
        return PendingIntent.getService(this, code, new Intent(this, RadioService.class).setAction(action), PendingIntent.FLAG_IMMUTABLE);
    }

    private void show() {
        int split = title.indexOf(" - ");
        String song = split < 0 ? title : title.substring(split + 3);
        String artist = split < 0 ? "" : title.substring(0, split);
        String head = !detailed || song.isEmpty() ? "BigTimeFM" : song;
        String sub = !detailed ? "" : dj.isEmpty() ? artist : artist.isEmpty() ? "mit " + dj : artist + " · mit " + dj;
        session.setMetadata(new MediaMetadata.Builder()
                .putString(MediaMetadata.METADATA_KEY_TITLE, head)
                .putString(MediaMetadata.METADATA_KEY_ARTIST, sub)
                .putBitmap(MediaMetadata.METADATA_KEY_ART, BitmapFactory.decodeResource(getResources(), R.mipmap.ic_launcher))
                .build());
        session.setPlaybackState(new PlaybackState.Builder()
                .setActions(PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_STOP | PlaybackState.ACTION_PLAY_PAUSE)
                .setState(playing ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED, PlaybackState.PLAYBACK_POSITION_UNKNOWN, 1f)
                .build());
        Notification n = Notes.builder(this, "radio")
                .setSmallIcon(R.drawable.ic_status)
                .setColor(getResources().getColor(R.color.akzent))
                .setLargeIcon(BitmapFactory.decodeResource(getResources(), R.mipmap.ic_launcher))
                .setContentTitle(head)
                .setContentText(sub)
                .setSubText(playing ? "Live" : "Pause")
                .setContentIntent(Notes.openApp(this))
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .setShowWhen(false)
                .setOngoing(playing)
                .addAction(new Notification.Action.Builder(
                        playing ? android.R.drawable.ic_media_pause : android.R.drawable.ic_media_play,
                        playing ? "Pause" : "Abspielen", command(playing ? "pause" : "play", 2)).build())
                .addAction(new Notification.Action.Builder(android.R.drawable.ic_menu_close_clear_cancel, "Stopp", command("end", 3)).build())
                .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken()).setShowActionsInCompactView(0, 1))
                .build();
        if (Build.VERSION.SDK_INT >= 29) {
            startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
        } else {
            startForeground(1, n);
        }
    }

    @Override
    public void onAudioFocusChange(int change) {
        if (change == AudioManager.AUDIOFOCUS_GAIN) {
            Core.control("unduck", "");
            if (resumeAfterLoss) {
                resumeAfterLoss = false;
                Core.control("play", "");
            }
        } else if (change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK) {
            Core.control("duck", "");
        } else {
            // Anruf oder andere App: anhalten, bei kurzer Unterbrechung danach weiter
            resumeAfterLoss = change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT && playing;
            Core.control("stop", "");
        }
    }

    void finish() {
        Core.control("quit", "");
        stopForeground(true);
        stopSelf();
    }

    @Override
    public void onDestroy() {
        running = null;
        release();
        abandonFocus();
        session.release();
        super.onDestroy();
    }

    /** App aus der Übersicht gewischt: vollständig beenden. */
    @Override
    public void onTaskRemoved(Intent rootIntent) {
        finish();
    }
}

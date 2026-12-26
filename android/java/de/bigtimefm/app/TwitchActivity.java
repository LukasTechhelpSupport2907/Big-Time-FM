package de.bigtimefm.app;

import android.app.Activity;
import android.os.Bundle;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;

/** Eigenes Fenster mit dem offiziellen Twitch-Player. */
public class TwitchActivity extends Activity {
    private WebView web;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        web = new WebView(this);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        web.setWebChromeClient(new WebChromeClient());
        web.setBackgroundColor(0xff111114);
        String page = "<!doctype html><meta name=viewport content='width=device-width,initial-scale=1'>"
                + "<style>html,body,iframe{margin:0;width:100%;height:100%;border:0;background:#111114}</style>"
                + "<iframe src='https://player.twitch.tv/?channel=bigtimefm&parent=localhost' allow='autoplay; fullscreen' allowfullscreen></iframe>";
        web.loadDataWithBaseURL("https://localhost/", page, "text/html", "utf-8", null);
        setContentView(web);
    }

    @Override
    protected void onPause() {
        web.onPause();
        super.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.onResume();
    }

    @Override
    protected void onDestroy() {
        web.destroy();
        super.onDestroy();
    }
}

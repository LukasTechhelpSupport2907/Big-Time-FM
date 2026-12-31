package de.bigtimefm.app;

import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;
import android.util.Log;

/**
 * Startsymbol passend zum Tag. Umgeschaltet wird nur, wenn kein Fenster offen ist:
 * Android kann sonst die laufende App beenden.
 */
final class Icons {
    private static final String[] KEYS = {"standard", "silvester", "valentinstag", "karneval", "ostern", "halloween", "weihnachten", "winter", "fruehling", "sommer", "herbst"};

    static synchronized void apply(Context c) {
        try {
            String today = Core.theme();
            PackageManager pm = c.getPackageManager();
            boolean known = java.util.Arrays.asList(KEYS).contains(today);
            // Erst das neue einschalten, damit nie keines da ist
            set(c, pm, known ? today : "standard", true);
            for (String key : KEYS) {
                if (!key.equals(known ? today : "standard")) {
                    set(c, pm, key, false);
                }
            }
        } catch (Exception e) {
            Log.w("BigTimeFM", "Symbol", e);
        }
    }

    private static void set(Context c, PackageManager pm, String key, boolean on) {
        ComponentName name = new ComponentName(c, c.getPackageName() + ".Icon_" + key);
        int state = pm.getComponentEnabledSetting(name);
        boolean now = state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED
                || (state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && key.equals("standard"));
        if (now != on) {
            pm.setComponentEnabledSetting(name,
                    on ? PackageManager.COMPONENT_ENABLED_STATE_ENABLED : PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                    PackageManager.DONT_KILL_APP);
        }
    }
}

package de.bigtimefm.app;

/** Brücke zur Rust-Bibliothek. Die Logik liegt vollständig dort. */
final class Core {
    static {
        System.loadLibrary("bigtimefm");
    }
    static native void init(String dir, int reducedMotion);
    static native void control(String what, String argument);
    static native void insets(int top, int bottom);
    static native String poll();
    static native String tick(String dir, long now);
    static native String theme();
}

# BigTimeFM für Android

## APK installieren
1. `BigTimeFM.apk` aufs Handy kopieren (USB, Nextcloud, Messenger).
2. Datei antippen und die Installation aus dieser Quelle erlauben.
3. Warnt Android, die App sei für eine ältere Version gebaut, kannst du fortfahren.

## Weg 2: auf Kali Linux im Terminal bauen
    sudo apt update
    sudo apt install unzip aapt apksigner zipalign dalvik-exchange android-sdk-platform-23 default-jdk-headless
    unzip bigtimefm-android.zip -d bigtimefm-android
    cd bigtimefm-android
    sh build.sh
Ergebnis: `BigTimeFM.apk` im selben Ordner.
Auf Kali selbst ist das nicht ausprobiert. Findet apt ein Paket nicht, nimm Weg 3.

## Weg 3: mit GitHub Actions bauen (nichts installieren)
1. Auf github.com ein neues, privates Repository anlegen.
2. Die ZIP entpacken und den Inhalt hochladen, am einfachsten im Terminal:

       cd bigtimefm-android
       git init -b main
       git add .
       git commit -m "BigTimeFM Android"
       git remote add origin https://github.com/DEIN-NAME/DEIN-REPO.git
       git push -u origin main

   Zum Anmelden braucht GitHub statt des Passworts ein Token
   (Settings > Developer settings > Personal access tokens, Rechte: repo und workflow).
3. Im Repository den Reiter **Actions** öffnen und den Lauf „APK bauen“ abwarten.
4. Unten auf der Seite des Laufs **BigTimeFM-apk** herunterladen und entpacken.

## Updates installieren
Android aktualisiert nur, wenn der Schlüssel gleich ist. Bei einer APK von woanders
(oder jedem neuen GitHub-Lauf) vorher die alte App deinstallieren.
Außerdem in `AndroidManifest.xml` `versionCode` erhöhen.

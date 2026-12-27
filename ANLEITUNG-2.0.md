# BigTimeFM 2.0

Eine Rust-Codebasis für Linux, Windows und Android.

## Herunterladen
Am einfachsten über das [neueste Release](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest). Ersatzweise unter **Actions → App bauen und testen →** letzter grüner Lauf **→ Artifacts**:
`android` (APK), `windows` (Setup und EXE), `linux` (DEB und AppImage), jeweils mit Screenshots.

## Installieren
- **Android** (ab Version 8): Ältere BigTimeFM-App zuerst deinstallieren (anderer Signierschlüssel), dann die APK öffnen.
- **Windows:** `BigTimeFM-Setup.exe` starten. Die Datei ist nicht signiert, SmartScreen warnt: „Weitere Informationen → Trotzdem ausführen“. Deinstallation über „Apps“.
- **Linux:** `sudo apt install ./bigtimefm_2.0.0_amd64.deb` oder AppImage ausführbar machen und starten.

## Selbst bauen
`cargo test && cargo build --release`, Twitch-Fenster: `cd twitch && cargo build --release`.
Pakete: `sh packaging/linux.sh`, `makensis /DVERSION=2.0.0 windows\installer.nsi`, `sh android/build.sh`.
Benötigte Pakete stehen in `.github/workflows/build.yml`.

## Bekannte Einschränkungen
- Der Radiostream läuft in der App; Twitch nur im eigenen Fenster mit dem offiziellen Web-Player (ohne WebKit unter Linux: im Browser).
- Desktop-Benachrichtigungen kommen nur, solange die App läuft. „Beim Anmelden starten“ hält sie bereit.
- Android darf Wecker verzögern (Energiesparen); Erinnerungen können dann später als 10 Minuten vorher kommen. Sendeplanänderungen werden höchstens alle 15 Minuten geprüft, im Tiefschlaf seltener.
- Android: App aus der Übersicht wischen beendet sie ganz, auch die Wiedergabe.
- Unter Wayland wird das Fenster beim Schließen minimiert statt versteckt. GNOME zeigt ohne Erweiterung kein Symbol im Infobereich.
- Nicht automatisch getestet: hörbarer Ton auf echten Geräten, Anruf während der Wiedergabe, Windows-Benachrichtigungen und -Mediensteuerung, Infobereich, Autostart, Twitch-Wiedergabe.
- Instagram-Reels aus der Anforderung wurden nicht geprüft; Vorlage waren die angehängten Videos.

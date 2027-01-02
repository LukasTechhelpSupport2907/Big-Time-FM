<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/logo/dunkel.png"><img src="assets/logo/hell.png" width="360" alt="BigTimeFM"></picture>

### Das Webradio als App für Android, Windows und Linux

[![Build](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/actions/workflows/build.yml/badge.svg)](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/LukasTechhelpSupport2907/Big-Time-FM?color=f47100&label=Version)](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest)
![Plattformen](https://img.shields.io/badge/Android%20·%20Windows%20·%20Linux-333)
![Rust](https://img.shields.io/badge/Rust-333?logo=rust)

[**⬇️ Neueste Version herunterladen**](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest) · [Website des Senders](https://bigtimefm.de/)

<img src="docs/screenshots/2.0/radio.png" width="820" alt="Radio-Ansicht">

<sub>Screenshots der Linux-Version mit Testdaten</sub>

</div>

## 📦 Downloads – immer die neueste Version

Die Installationsdateien liegen im Repository unter **Releases**. Diese Links laden immer die aktuelle Fassung:

| Gerät | Direkt herunterladen |
|---|---|
| 📱 Android-Handy und -Tablet | [BigTimeFM.apk](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest/download/BigTimeFM.apk) |
| 📺 Fire TV (Fire OS, mit Fernbedienung) | [BigTimeFM_FireTV.apk](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest/download/BigTimeFM_FireTV.apk) |
| 🪟 Windows 10 / 11 | [BigTimeFM-Setup.exe](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest/download/BigTimeFM-Setup.exe) |
| 🐧 Debian, Ubuntu, Kali | [bigtimefm_amd64.deb](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest/download/bigtimefm_amd64.deb) |
| 🐧 Andere Linux-Systeme | [BigTimeFM-x86_64.AppImage](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest/download/BigTimeFM-x86_64.AppImage) |

**Fire TV:** Steuerkreuz bewegt die Auswahl, die Mitte-Taste wählt, bei Reglern ändern Links/Rechts (beim Equalizer Hoch/Runter) den Wert. Nicht für neuere Fire TVs mit Vega OS – die führen keine APKs aus.

## ✨ Funktionen

| | |
|---|---|
| 🎧 **Radio** | Livestream, aktueller Titel und Moderator, Equalizer, Lautsprecher-Auswahl, Schlaf-Timer |
| 🗓️ **Sendeplan** | Erinnerung 10 Minuten vor der Sendung, Meldung bei neuen, verschobenen und abgesagten Sendungen |
| 🟣 **Twitch** | Livestream in einem eigenen Fenster |
| 🔄 **Updates** | Neue Versionen werden erkannt; Windows und Linux installieren auf Knopfdruck, Android lädt über den Browser |
| 🎨 **Aussehen** | Hell und dunkel, Akzentfarben, Logos zur Jahreszeit |
| 🔔 **Hintergrund** | Läuft beim Schließen weiter, Steuerung über die Benachrichtigung |

<div align="center">
<img src="docs/screenshots/2.0/sendeplan.png" width="410" alt="Sendeplan"> <img src="docs/screenshots/2.0/optionen_hell.png" width="410" alt="Optionen, helles Design">
</div>

## ⬇️ Installieren

| Gerät | Datei im [neuesten Release](https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest) | So geht's |
|---|---|---|
| 📱 Android ab 8.0 | `.apk` | Datei antippen. Warnt Play Protect: **Weitere Details → Trotzdem installieren** |
| 🪟 Windows 10 / 11 | `BigTimeFM-Setup.exe` | Doppelklick. Bei SmartScreen: **Weitere Informationen → Trotzdem ausführen** |
| 🐧 Debian, Ubuntu, Kali | `.deb` | `sudo apt install ./bigtimefm_amd64.deb` |
| 🐧 Andere Linux | `.AppImage` | `chmod +x` und starten |

## 🛠️ Selbst bauen

Gemeinsamer Rust-Code in `src/`, dazu eine dünne Java-Schicht für Android.

```bash
cargo test
cargo run --release
```

Alles Weitere steht in [ANLEITUNG-2.0.md](ANLEITUNG-2.0.md). Die Ordner `1.0.0` bis `1.3.0` enthalten ältere Stände.

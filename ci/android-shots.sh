#!/bin/bash
# Läuft im Emulator: installieren, starten, bedienen, fotografieren.
set -u
mkdir -p out/shots
adb install -r out/android/BigTimeFM.apk || exit 1
adb shell pm grant de.bigtimefm.app android.permission.POST_NOTIFICATIONS
W=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1 | cut -dx -f1)
H=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1 | cut -dx -f2)
tap() { adb shell input tap $((W*$1/1000)) $((H*$2/1000)); sleep ${3:-3}; }
snap() { adb exec-out screencap -p > "out/shots/android-$1.png"; }
alive() { adb shell pidof de.bigtimefm.app >/dev/null || { echo "App abgestürzt ($1)"; adb logcat -d | grep -E 'FATAL|AndroidRuntime|RustPanic|panicked|bigtimefm|DEBUG' | tail -80; exit 1; }; }
adb logcat -c
# Startprobe: mehrmals frisch starten. Hängt die App, landet der Stacktrace im Protokoll.
adb root >/dev/null 2>&1; adb wait-for-device
haenger() {
  adb logcat -d | grep -q 'ANR in de.bigtimefm' || return 0
  echo "App hängt ($1)"
  adb logcat -d | grep -E 'ANR in|Reason:|Load:|TOTAL|bigtimefm|Choreographer' | tail -60
  adb shell 'cat /data/anr/*' | grep -A45 -E '^"|Cmd line: de.bigtimefm' | head -400
  exit 1
}
for i in 1 2 3 4 5; do
  adb shell am force-stop de.bigtimefm.app
  adb shell am start -W -n de.bigtimefm.app/de.bigtimefm.app.Icon_standard | grep -E 'Status|TotalTime' | tr '\n' ' '; echo " (Start $i)"
  sleep 20; haenger "Start $i"; alive "Start $i"
done
adb shell am force-stop de.bigtimefm.app
adb shell am start -W -n de.bigtimefm.app/de.bigtimefm.app.Icon_standard
sleep 20; alive start; snap radio
# Wiedergabe: Leertaste
adb shell input keyevent 62; sleep 10; alive play; snap player
adb shell dumpsys media_session | grep -A3 -i 'BigTimeFM' | head -20 | tee out/shots/android-mediensitzung.txt
# Hintergrund: Startbildschirm, dann Benachrichtigungsleiste
adb shell input keyevent 3; sleep 4; alive hintergrund
adb shell cmd statusbar expand-notifications; sleep 3; snap benachrichtigung
adb shell cmd statusbar collapse; sleep 2
adb shell dumpsys activity services de.bigtimefm.app | grep -E 'ServiceRecord|isForeground' | tee out/shots/android-dienst.txt
adb shell am start -W -n de.bigtimefm.app/de.bigtimefm.app.Icon_standard; sleep 5; alive zurueck; snap zurueck
# Untere Leiste: Plan, Team, Meldungen, Mehr
tap 300 940; snap sendeplan
tap 500 940; snap team
tap 700 940; snap meldungen
tap 900 940; snap mehr
alive navigation
adb shell dumpsys alarm | grep -c de.bigtimefm.app | tee out/shots/android-wecker.txt
# Zurück: erst Startseite, dann Hintergrund; danach wieder öffnen (darf nicht abstürzen)
adb shell input keyevent 4; sleep 2; adb shell input keyevent 4; sleep 3; alive zurueck-taste
adb shell am start -W -n de.bigtimefm.app/de.bigtimefm.app.Icon_standard; sleep 6; alive erneut; snap erneut
adb logcat -d | grep -E 'FATAL|panicked|AndroidRuntime' | tail -40 | tee out/shots/android-fehler.txt

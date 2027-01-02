#!/bin/bash
# Fire-TV-APK im Fernseher-Emulator mit altem Android: installieren, mit der „Fernbedienung“ bedienen.
# Aufruf: firetv-shots.sh <api>
set -u
api=$1
mkdir -p out/shots
adb install -r out/firetv/BigTimeFM_FireTV.apk || exit 1
snap() { adb exec-out screencap -p > "out/shots/firetv-$api-$1.png"; }
pid() { adb shell ps | tr -d '\r' | grep -E ' de.bigtimefm.app$'; }
alive() { pid >/dev/null || { echo "App abgestürzt ($1)"; adb logcat -d | grep -E 'FATAL|AndroidRuntime|UnsatisfiedLink|VerifyError|NoSuchMethod|NoClassDefFound|panicked|DEBUG|bigtimefm' | tail -80; exit 1; }; }
key() { adb shell input keyevent "$1"; sleep ${2:-3}; }
adb logcat -c
# Start über das Symbol, wie auf dem Gerät
adb shell am start -n de.bigtimefm.app/de.bigtimefm.app.Icon_standard
sleep 45; alive start; snap start
# Mitte-Taste: „Abspielen“ ist vorausgewählt
key 23 12; alive abspielen; snap abspielen
adb logcat -d | grep -iE 'AudioTrack' | tail -5
for k in 20 20 22 22 19 21; do key $k 2; done; alive steuerkreuz; snap steuerkreuz
# Die Auswahl muss der Fernbedienung wirklich folgen: mindestens drei verschiedene Stellen
adb logcat -d -s RadioTV | tr -d '\r' | grep -o 'Fokus .*' | tee out/shots/firetv-$api-fokus.txt
[ "$(sort -u out/shots/firetv-$api-fokus.txt | wc -l)" -ge 3 ] || { echo "Fernbedienung bewegt die Auswahl nicht"; exit 1; }
key 85 4; alive medientaste
key 4 4; key 4 4; alive zurueck
adb shell am start -n de.bigtimefm.app/de.bigtimefm.app.Icon_standard; sleep 8; alive erneut; snap erneut
adb logcat -d | grep -E 'FATAL|panicked|UnsatisfiedLink|VerifyError|NoSuchMethod|NoClassDefFound' | tail -40 | tee out/shots/firetv-$api-fehler.txt
! grep -qE 'FATAL|panicked' out/shots/firetv-$api-fehler.txt

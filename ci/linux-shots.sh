#!/bin/bash
# Installiert das fertige Paket (DEB oder AppImage) und fotografiert die laufende App.
# Aufruf unter xvfb-run: linux-shots.sh <deb|appimage>
set -u
kind=$1
mkdir -p out/shots
export PULSE_SERVER=unix:/tmp/pulse.sock
pulseaudio -n --exit-idle-time=-1 -L module-null-sink -L "module-native-protocol-unix socket=/tmp/pulse.sock auth-anonymous=1" --daemonize=yes || true
if [ "$kind" = deb ]; then app=/usr/bin/bigtimefm; else app="$PWD/out/linux/BigTimeFM-x86_64.AppImage"; chmod +x "$app"; export APPIMAGE_EXTRACT_AND_RUN=1; fi
shot() { # Name Reiter Breite Höhe Einstellungen [play]
  local home; home=$(mktemp -d); mkdir -p "$home/.local/share/bigtimefm"
  echo "$5" > "$home/.local/share/bigtimefm/daten.json"
  HOME=$home BTFM_TAB=$2 "$app" > "$home/log" 2>&1 &
  local pid=$!
  sleep 8
  local win; win=$(xdotool search --name '^BigTimeFM$' | head -1)
  [ -n "$win" ] || { echo "Kein Fenster für $1"; cat "$home/log"; exit 1; }
  xdotool windowmove "$win" 0 0 windowsize "$win" "$3" "$4"; sleep 1
  if [ "${6:-}" = play ]; then xdotool windowfocus "$win"; xdotool mousemove 5 $(($4-200)); xdotool key space; sleep 6; else sleep 2; fi
  import -window root -crop "$3x$4+0+0" +repage "out/shots/$kind-$1.png"
  kill $pid; wait $pid 2>/dev/null
  pkill -f bigtimefm 2>/dev/null; sleep 1
}
shot start radio 1200 820 '{}' play
shot sendeplan sendeplan 1200 820 '{}'
shot team team 1200 820 '{}'
shot optionen-hell optionen 1200 900 '{"theme":"Light","accent":"#7b5cf0"}'
if [ "$kind" = deb ]; then
  shot klang klang 1200 820 '{"accent":"#1f8ad6","eq":[6,3,-1,0,3,4]}' play
  shot meldungen meldungen 1200 820 '{"logo":"halloween","accent":"#1e9e6a"}'
  shot schmal radio 420 860 '{}' play
fi

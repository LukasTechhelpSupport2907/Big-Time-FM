#!/bin/sh
# Baut DEB und AppImage aus den fertigen Programmen. Aufruf im Projektordner nach
#   cargo build --release && (cd twitch && cargo build --release)
set -eu
cd "$(dirname "$0")/.."
VERSION=${BTFM_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}
OUT="$PWD/out/linux"
rm -rf "$OUT"
for root in "$OUT/deb" "$OUT/AppDir"; do
  install -Dm755 target/release/bigtimefm "$root/usr/bin/bigtimefm"
  install -Dm755 twitch/target/release/bigtimefm-twitch "$root/usr/bin/bigtimefm-twitch"
  install -Dm644 packaging/bigtimefm.desktop "$root/usr/share/applications/bigtimefm.desktop"
  install -Dm644 assets/icon/bigtimefm.png "$root/usr/share/icons/hicolor/512x512/apps/bigtimefm.png"
done

mkdir -p "$OUT/deb/DEBIAN"
cat > "$OUT/deb/DEBIAN/control" <<CONTROL
Package: bigtimefm
Version: $VERSION
Section: sound
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.35), libasound2 | libasound2t64, libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libx11-6, libxcursor1, libxi6, xdg-utils
Recommends: libwebkit2gtk-4.1-0
Maintainer: BigTimeFM App <noreply@bigtimefm.de>
Description: BigTimeFM Radio
 Webradio mit Sendeplan, Erinnerungen, Equalizer und Twitch-Fenster.
CONTROL
dpkg-deb --build --root-owner-group "$OUT/deb" "$OUT/bigtimefm_${VERSION}_amd64.deb"

cp packaging/bigtimefm.desktop assets/icon/bigtimefm.png "$OUT/AppDir/"
ln -s usr/bin/bigtimefm "$OUT/AppDir/AppRun"
TOOL="${APPIMAGETOOL:-$OUT/appimagetool}"
if [ ! -x "$TOOL" ]; then
  curl -sSL -o "$TOOL" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi
ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$OUT/AppDir" "$OUT/BigTimeFM-x86_64.AppImage"
rm -rf "$OUT/deb" "$OUT/AppDir" "$OUT/appimagetool"
ls -l "$OUT"

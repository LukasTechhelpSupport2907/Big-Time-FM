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
  curl -sSfL -o "$TOOL" https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi
# Der Starter landet in der ausgelieferten AppImage, deshalb ebenfalls fest
RUNTIME="$OUT/runtime"
curl -sSfL -o "$RUNTIME" https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
# Nur die bekannten Dateien verwenden
sha256sum -c - <<SUMMEN
ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0  $TOOL
2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $RUNTIME
SUMMEN
ARCH=x86_64 "$TOOL" --appimage-extract-and-run --runtime-file "$RUNTIME" "$OUT/AppDir" "$OUT/BigTimeFM-x86_64.AppImage"
rm -rf "$OUT/deb" "$OUT/AppDir" "$OUT/appimagetool" "$RUNTIME"
ls -l "$OUT"

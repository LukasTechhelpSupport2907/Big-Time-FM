#!/bin/sh
# Baut die APK. Braucht ANDROID_HOME (Platform 34, Build-Tools), ANDROID_NDK_HOME,
# Rust mit den Android-Zielen und cargo-ndk. Schlüssel: KEYSTORE/KEYPASS (sonst Testschlüssel).
set -eu
cd "$(dirname "$0")/.."
OUT="$PWD/out/android"
rm -rf "$OUT"
mkdir -p "$OUT/classes" "$OUT/dex" "$OUT/gen"
BT="$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)"
JAR="$ANDROID_HOME/platforms/android-34/android.jar"
ABIS="${ABIS:-arm64-v8a armeabi-v7a x86_64}"
# Selbst installieren nur mit festem Schlüssel: Testbuilds lassen sich nicht übereinander
# installieren und sollen Play Protect keinen zusätzlichen Grund zum Warnen geben
MANIFEST=android/AndroidManifest.xml
if [ -n "${KEYSTORE:-}" ]; then
  export BTFM_SILENT=1
  MANIFEST="$OUT/AndroidManifest.xml"
  sed 's|^\( *\)<uses-permission android:name="android.permission.INTERNET"/>|&\n\1<uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES"/>\n\1<uses-permission android:name="android.permission.UPDATE_PACKAGES_WITHOUT_USER_ACTION"/>|' android/AndroidManifest.xml >"$MANIFEST"
fi
for abi in $ABIS; do
  cargo ndk -t "$abi" -P 26 -o "$OUT/lib" build --release --lib
done
"$BT/aapt2" compile --dir android/res -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/unsigned.apk" -I "$JAR" --manifest "$MANIFEST" ${BTFM_VERSION:+--replace-version --version-name "$BTFM_VERSION" --version-code "$((${BTFM_VERSION##*.} + 100))"} --java "$OUT/gen" "$OUT/res.zip"
javac -source 8 -target 8 -encoding utf-8 -nowarn -classpath "$JAR" -d "$OUT/classes" android/java/de/bigtimefm/app/*.java "$OUT/gen/de/bigtimefm/app/R.java"
"$BT/d8" --release --min-api 26 --lib "$JAR" --output "$OUT/dex" $(find "$OUT/classes" -name '*.class')
(cd "$OUT/dex" && zip -q "$OUT/unsigned.apk" classes.dex)
(cd "$OUT" && zip -qr unsigned.apk lib)
"$BT/zipalign" -f -p 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
if [ -z "${KEYSTORE:-}" ]; then
  KEYSTORE="$OUT/test.jks"; KEYPASS=testtest
  keytool -genkeypair -keystore "$KEYSTORE" -storepass $KEYPASS -keypass $KEYPASS -alias app -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=BigTimeFM Test"
fi
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "pass:$KEYPASS" --out "$OUT/BigTimeFM.apk" "$OUT/aligned.apk"
"$BT/apksigner" verify "$OUT/BigTimeFM.apk"
echo "Fertig: $OUT/BigTimeFM.apk"

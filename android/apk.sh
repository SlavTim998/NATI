#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
bt="$BUILD_TOOLS"
android="$ANDROID_JAR"
mkdir -p out/classes out/assets
cp ../linux/THIRD-PARTY.txt out/assets/
java -m jdk.compiler/com.sun.tools.javac.Main -source 8 -target 8 -bootclasspath "$android:$bt/core-lambda-stubs.jar" -d out/classes Core.java Main.java
java -cp "$bt/lib/d8.jar" com.android.tools.r8.D8 --min-api 26 --lib "$android" --output out out/classes/online/mnati/archive/*.class
"$bt/aapt" package -f -M AndroidManifest.xml -S res -A out/assets -I "$android" -F out/app.zip
cd out
zip -q app.zip classes.dex lib/*/*.so
"$bt/zipalign" -f -P 16 4 app.zip aligned.apk
apk=NATI-Android-1.0.21.12.26.6.beta.apk
java -jar "$bt/lib/apksigner.jar" sign --ks "$NATI_KEYSTORE" --ks-pass env:NATI_PASS --out "$apk" aligned.apk
java -jar "$bt/lib/apksigner.jar" verify --verbose --print-certs "$apk"
"$bt/aapt" dump badging "$apk" | grep -E 'package:|sdkVersion|native-code|launchable-activity'

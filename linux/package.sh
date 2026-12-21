#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
v=1.0.20.12.26.5.beta
out="$PWD/dist"
mkdir -p "$out"
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
base=NATI-Linux-$v-x64
d="$t/$base"
b="$t/debian"
mkdir -p "$d" "$b/DEBIAN"
install -m755 target/release/nati "$d/nati"
install -m755 target/x86_64-unknown-linux-musl/release/nati "$d/nati-cli"
install -m644 linux/{README.txt,NATI-demo.nati,THIRD-PARTY.txt,nati.png} "$d/"
tar --owner=0 --group=0 -czf "$out/$base.tar.gz" -C "$t" "$base"
for f in nati nati-cli; do install -D "$d/$f" "$b/usr/bin/$f"; done
install -Dm644 linux/nati.desktop "$b/usr/share/applications/nati.desktop"
install -Dm644 linux/nati.xml "$b/usr/share/mime/packages/nati.xml"
install -Dm644 linux/nati.png "$b/usr/share/icons/hicolor/256x256/apps/nati.png"
install -Dm644 linux/THIRD-PARTY.txt "$b/usr/share/doc/nati/copyright"
install -m644 linux/{README.txt,NATI-demo.nati} "$b/usr/share/doc/nati/"
cat >"$b/DEBIAN/control" <<CONTROL
Package: nati
Version: 1.0.20.12.26.5~beta
Architecture: amd64
Maintainer: NATI <SlavTim998@users.noreply.github.com>
Homepage: https://github.com/SlavTim998/NATI
Depends: libc6 (>= 2.39), libgcc-s1, libx11-6, libxcursor1, libxi6, libxrandr2, libxkbcommon0, libgl1, libegl1, libwayland-client0
Recommends: xdg-desktop-portal, shared-mime-info
Description: NATI archive manager and command line tool
 Create, inspect, verify and extract .nati archives.
CONTROL
dpkg-deb --root-owner-group --build "$b" "$out/$base.deb"

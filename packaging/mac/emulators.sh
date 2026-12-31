#!/bin/bash
# Sees that each emulator's Mac download is there, unpacks with the Mac's own
# tools as Omoio unpacks it (src-tauri/src/backends/appimage.rs), and holds the
# program where Omoio looks for it.
#
#   packaging/mac/emulators.sh folder-to-work-in
set -uo pipefail

work=$1
mkdir -p "$work"
status=0

look() { # name url program-in-the-bundle
  local name=$1 url=$2 program=$3 folder="$work/$1" file
  file="$work/$(basename "$url")"
  mkdir -p "$folder"
  echo "== $name: $url"
  if ! curl -fsSL --retry 3 -o "$file" "$url"; then
    echo "no download"; status=1; return
  fi
  shasum -a 256 "$file"; stat -f '%z bytes' "$file"
  case "$file" in
    *.dmg)
      mkdir -p "$work/disk"
      yes | hdiutil attach -nobrowse -readonly -mountpoint "$work/disk" "$file" >/dev/null
      ls -la "$work/disk"
      find "$work/disk" -maxdepth 2 -name '*.app' -exec cp -R {} "$folder/" \;
      hdiutil detach "$work/disk" >/dev/null ;;
    *) /usr/bin/tar -xf "$file" -C "$folder" || status=1 ;;
  esac
  local bundle
  bundle=$(find "$folder" -maxdepth 2 -name '*.app' | head -1)
  if [ -x "$bundle/Contents/MacOS/$program" ]; then
    ls "$bundle/Contents/MacOS" "$bundle/Contents/Resources" | head -40
    lipo -archs "$bundle/Contents/MacOS/$program"
    codesign --verify --deep "$bundle" && echo "signature holds"
    defaults read "$bundle/Contents/Info.plist" LSMinimumSystemVersion
  else
    echo "$name isn't where Omoio looks for it"; status=1
  fi
}

rpcs3=$(curl -fsSL -H "Authorization: Bearer ${GH_TOKEN:-}" https://api.github.com/repos/RPCS3/rpcs3-binaries-mac-arm64/releases/latest |
  python3 -c 'import json, sys; print(next(a["browser_download_url"] for a in json.load(sys.stdin)["assets"] if a["name"].endswith("_macos_aarch64.7z")))')
look RPCS3 "$rpcs3" rpcs3
look Azahar https://github.com/azahar-emu/azahar/releases/download/2127.1.1/azahar-macos-arm64-2127.1.1.zip azahar
look Cemu https://github.com/cemu-project/Cemu/releases/download/v2.6/cemu-2.6-macos-12-x64.dmg Cemu
look Dolphin https://dl.dolphin-emu.org/releases/2612/dolphin-2612-universal.dmg Dolphin

# RPCS3 has to say its version: Omoio asks it after every install. This build
# of it runs on Apple Silicon alone.
if [ "$(uname -m)" = arm64 ]; then
  "$(find "$work/RPCS3" -maxdepth 2 -name '*.app' | head -1)/Contents/MacOS/rpcs3" --version || status=1
  # And each has to be up a while after it is started, with a home of its own.
  for one in RPCS3:rpcs3 Azahar:azahar Cemu:Cemu Dolphin:Dolphin; do
    name=${one%%:*} program=${one##*:}
    mkdir -p "$work/home-$name/Library/Application Support" "$work/home-$name/Library/Caches"
    exe="$(find "$work/$name" -maxdepth 2 -name '*.app' | head -1)/Contents/MacOS/$program"
    HOME="$work/home-$name" "$exe" >"$work/$name.txt" 2>&1 &
    pid=$!
    sleep 12
    if kill -0 "$pid" 2>/dev/null; then
      echo "$name started"
    else
      echo "$name ended by itself"; tail -20 "$work/$name.txt"; status=1
    fi
    kill "$pid" 2>/dev/null; sleep 1; kill -9 "$pid" 2>/dev/null
  done
fi
curl -sS 'https://update.rpcs3.net/?api=v3&c=00000000&os_type=macos&os_arch=arm64&os_version=15.0.0' | head -c 1500; echo
exit "$status"

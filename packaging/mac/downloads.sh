#!/bin/bash
# Looks at each emulator's Mac download from Linux, where a machine is always
# free: its checksum, and what lies where in it. That it unpacks and starts is
# for emulators.sh, on a Mac.
set -euo pipefail
work=$(mktemp -d)
rpcs3=$(curl -fsSL -H "Authorization: Bearer ${GH_TOKEN:-}" https://api.github.com/repos/RPCS3/rpcs3-binaries-mac-arm64/releases/latest |
  python3 -c 'import json, sys; print(next(a["browser_download_url"] for a in json.load(sys.stdin)["assets"] if a["name"].endswith("_macos_aarch64.7z")))')
status=0
while read -r url program; do
  file="$work/$(basename "$url")"
  echo "== $url"
  curl -fsSL --retry 3 -o "$file" "$url" || { status=1; continue; }
  sha256sum "$file" | cut -d' ' -f1
  stat -c '%s bytes' "$file"
  7z l -ba "$file" >"$file.list" 2>&1 || true
  grep -E 'Contents/MacOS/|/(Sys|gameProfiles|portable)$|\.app$|Info\.plist$' "$file.list" | grep -vE 'Frameworks|PlugIns' | head -20
  grep -q "Contents/MacOS/$program\$" "$file.list" || { echo "$program isn't where Omoio looks for it"; status=1; }
done <<END
$rpcs3 rpcs3
https://github.com/azahar-emu/azahar/releases/download/2127.1.1/azahar-macos-arm64-2127.1.1.zip azahar
https://github.com/cemu-project/Cemu/releases/download/v2.6/cemu-2.6-macos-12-x64.dmg Cemu
https://dl.dolphin-emu.org/releases/2612/dolphin-2612-universal.dmg Dolphin
END
echo "== RPCS3's own answer"
curl -sS 'https://update.rpcs3.net/?api=v3&c=00000000&os_type=macos&os_arch=arm64&os_version=15.0.0' | head -c 1500
exit "$status"

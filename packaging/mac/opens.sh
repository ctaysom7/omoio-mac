#!/bin/bash
# Starts Omoio.app and sees that it is still running, with a window, after a
# while. A picture of the screen and what Omoio wrote are kept in a folder.
#
#   packaging/mac/opens.sh Omoio.app folder
set -euo pipefail

app=$1
seen=$2
mkdir -p "$seen"

"$app/Contents/MacOS/omoio" >"$seen/output.txt" 2>&1 &
pid=$!
sleep 25

status=0
if ! kill -0 "$pid" 2>/dev/null; then
  echo "Omoio ended by itself."
  status=1
fi
screencapture -x "$seen/screen.png" || echo "No picture of the screen."

# The window server's own list, which takes no permission to read.
cat >"$seen/windows.swift" <<'SWIFT'
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
let own = all.filter { ($0["kCGWindowOwnerPID"] as? Int) == pid }
for window in own { print(window["kCGWindowBounds"] ?? "") }
print("windows: \(own.count)")
SWIFT
swift "$seen/windows.swift" "$pid" | tee "$seen/windows.txt" || true
rm "$seen/windows.swift"
if ! grep -qE 'windows: [1-9]' "$seen/windows.txt"; then
  echo "Omoio has no window on the screen."
  status=1
fi

kill "$pid" 2>/dev/null || true
cp -R "$HOME/Library/Application Support/Omoio/logs" "$seen/logs" 2>/dev/null || true
cp "$HOME/Library/Logs/DiagnosticReports/"omoio* "$seen/" 2>/dev/null || true
cat "$seen/output.txt"
find "$seen/logs" -type f -exec tail -n 40 {} + 2>/dev/null || true
# A small picture in the log too, for who can read that and not the files.
if sips -s format jpeg -s formatOptions 45 -Z 900 "$seen/screen.png" --out "$seen/small.jpg" >/dev/null 2>&1; then
  echo "--- small.jpg"
  base64 -i "$seen/small.jpg" | fold -w 200
  echo "--- end"
fi
exit "$status"

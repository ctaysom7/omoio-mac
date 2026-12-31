grep -q "Finished 1 bundle" "$P/build.txt" || { echo not built; exit 1; }
osascript -e 'tell application "Omoio" to quit'; sleep 4; pkill -x omoio; sleep 1
rm -rf /Applications/Omoio.app; ditto "$GITHUB_WORKSPACE/omoio/src-tauri/target/release/bundle/macos/Omoio.app" /Applications/Omoio.app; ls -la /Applications/Omoio.app/Contents/MacOS
open /Applications/Omoio.app; sleep 14; see shot $SEEN/18a.jpg
A=~/Library/Application\ Support/Omoio
for r in 1 2 3 4 5 6 7 8; do
 osascript -e 'tell application "Omoio" to activate'; sleep 1; see click 407 338 >/dev/null; sleep 2; see shot $SEEN/18-$r-a.jpg; see click 684 418 >/dev/null
 p=; for i in $(seq 100); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done
 t=$(date +%s); for i in $(seq 60); do kill -0 $p 2>/dev/null || break; sleep 0.1; done
 kill -0 $p 2>/dev/null && w=running || w=GONE; echo "run $r pid $p $w after $(( $(date +%s)-t ))s"; see shot $SEEN/18-$r-b.jpg
 [ $r -lt 8 ] && { kill $p; sleep 3; }
done
grep -h Omoio "$A"/logs/GSDE01-*.log | tail -8

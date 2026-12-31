for i in $(seq 100); do grep -q "Finished 1 bundle" "$P/build.txt" && break; sleep 2; done
grep -q "Finished 1 bundle" "$P/build.txt" || { echo not built; exit 1; }
pkill -f MacOS/Dolphin; osascript -e 'tell application "Omoio" to quit'; sleep 3; pkill -x omoio; sleep 1
rm -rf /Applications/Omoio.app; ditto "$GITHUB_WORKSPACE/omoio/src-tauri/target/release/bundle/macos/Omoio.app" /Applications/Omoio.app
A=~/Library/Application\ Support/Omoio; open /Applications/Omoio.app; sleep 12
for r in 1 2; do osascript -e 'tell application "Omoio" to activate'; sleep 1; see click 407 338 >/dev/null; sleep 2; see click 684 418 >/dev/null; sleep 9; see shot $SEEN/29-$r-a.jpg
p=$(pgrep -f MacOS/Dolphin | head -1); see click 1430 126 >/dev/null; for i in $(seq 120); do kill -0 $p 2>/dev/null || break; sleep 0.1; done; kill -0 $p 2>/dev/null && w=RUNNING || w=closed; echo "stop $r pid $p $w after $i tenths"; sleep 2; see shot $SEEN/29-$r-b.jpg
grep -h "^Omoio" "$(ls -t "$A"/logs/GSDE01-*.log | head -1)"; done

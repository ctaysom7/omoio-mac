pkill -f MacOS/Dolphin
cd "$GITHUB_WORKSPACE/omoio"; git fetch -q https://github.com/ctaysom7/omoio-mac mac-port && git checkout -q -f FETCH_HEAD; git log -1 --oneline
APPLE_SIGNING_IDENTITY=- nohup npx tauri build --bundles app > "$P/build.txt" 2>&1 </dev/null &
sleep 2; cat "$P/seen/19.txt" | tail -3 >/dev/null
cd "$P"; A=~/Library/Application\ Support/Omoio; sleep 2
osascript -e 'tell application "Omoio" to activate'; sleep 1; see click 407 338 >/dev/null; sleep 2; see click 684 418 >/dev/null; sleep 9
s() { see key $1 180 >/dev/null; sleep ${2:-1.5}; }
s return 3; n=0; for k in space space space space d s space d space w w space; do s $k 1.6; n=$((n+1)); for t in a b c; do see shot $SEEN/22-$(printf %02d $n)$t.jpg; sleep 0.3; done; done

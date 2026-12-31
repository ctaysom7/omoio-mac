A=~/Library/Application\ Support/Omoio
pkill -f MacOS/Dolphin; sleep 3; osascript -e 'tell application "Omoio" to activate'; sleep 1; see shot $SEEN/19a.jpg; see click 407 338 >/dev/null; sleep 2; see click 684 418 >/dev/null; sleep 9; see shot $SEEN/19b.jpg
s() { see key $1 180; sleep ${2:-1.5}; }
s return 3; see shot $SEEN/19c.jpg; s return 4; see shot $SEEN/19d.jpg; s return 5; see shot $SEEN/19e.jpg
n=0; for k in d d s space s space d space w space; do s $k; n=$((n+1)); see shot $SEEN/19-$n.jpg; done
osascript -e 'tell application "Omoio" to activate'; sleep 2; see shot $SEEN/19s.jpg; see ocr | head -50
tail -3 "$A/logs/omoio.log"; cat "$A/library.json" | tail -c 400; cat "$A/playtime.json"

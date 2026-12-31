A=~/Library/Application\ Support/Omoio
D="$A/dolphin/app/Dolphin.app/Contents/MacOS/Dolphin"
for r in 1 2 3 4 5 6; do
 q=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$q" ] && { kill $q; sleep 3; pgrep -f "MacOS/Dolphin" >/dev/null && echo "still there after a polite stop"; }
 osascript -e 'tell application "Omoio" to activate'; sleep 1; see shot $SEEN/08-$r-a.jpg; see click 407 338 >/dev/null; sleep 2; see click 684 418 >/dev/null
 p=; for i in $(seq 100); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done
 s=$(perl -MTime::HiRes=time -e 'print time'); for i in $(seq 100); do kill -0 $p 2>/dev/null || break; sleep 0.1; done
 echo "run $r pid $p lasted $(perl -MTime::HiRes=time -e "printf '%.1f', time-$s")"; see shot $SEEN/08-$r-b.jpg
 kill -0 $p 2>/dev/null || { log show --last 15s --info --debug --predicate "eventMessage CONTAINS \"$p\" OR processID == $p" 2>/dev/null | cut -c1-300 > $SEEN/08-$r.log; }
done
find "$A/logs" -name '*.log' -not -name omoio.log | tail -3 | while read -r f; do echo "== $f"; grep -v '^$' "$f" | head -50; done

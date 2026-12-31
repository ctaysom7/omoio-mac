A=~/Library/Application\ Support/Omoio; p=$(pgrep -f MacOS/Dolphin | head -1); see click 1430 126; for i in $(seq 100); do kill -0 $p 2>/dev/null || break; sleep 0.1; done; echo "gone after $i tenths"; sleep 2; see shot $SEEN/20a.jpg
grep -h "Omoio" "$(ls -t "$A"/logs/GSDE01-*.log | head -1)"
see click 407 338 >/dev/null; sleep 2; see shot $SEEN/20b.jpg; see click 684 418 >/dev/null; sleep 9
s() { see key $1 180 >/dev/null; sleep ${2:-1.5}; }
s return 3; n=0; for k in space space space space d s space d space w w space; do s $k 1.6; n=$((n+1)); for t in a b; do see shot $SEEN/20-$(printf %02d $n)$t.jpg; sleep 0.4; done; done

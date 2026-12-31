A=~/Library/Application\ Support/Omoio; p=$(pgrep -f MacOS/Dolphin | head -1); see click 1430 126; sleep 2; see shot $SEEN/21z.jpg; see click 1430 126; for i in $(seq 100); do kill -0 $p 2>/dev/null || break; sleep 0.1; done; echo "gone after $i tenths"; sleep 2; see shot $SEEN/21a.jpg
grep -h "Omoio" "$(ls -t "$A"/logs/GSDE01-*.log | head -1)"

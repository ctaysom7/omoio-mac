A=~/Library/Application\ Support/Omoio
osascript -e 'tell application "Omoio" to activate'; sleep 1; see click 715 330; sleep 3; see shot $SEEN/05b.jpg; date; see click 684 418
for i in $(seq 200); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done; echo "pid $p after $i"
[ -n "$p" ] && ps -E -ww -o pid,ppid,pgid,command -p $p | cut -c1-1500
sleep 7; see shot $SEEN/05c.jpg; ps -axo pid,command | grep -i dolphin | grep -v grep | cut -c1-200
find "$A/logs" -type f -mmin -1 | while read -r f; do echo "== $f"; tail -30 "$f"; done
find ~/Library/Logs/DiagnosticReports /Library/Logs/DiagnosticReports -mmin -2
log show --last 20s --info --debug --predicate "(process == \"Dolphin\" OR eventMessage CONTAINS \"$p\")" 2>/dev/null | cut -c1-260 > "$SEEN/05.log"; wc -l "$SEEN/05.log"
grep -iE "exit|kill|signal|tcc|denied|crash|abort" "$SEEN/05.log" | tail -20

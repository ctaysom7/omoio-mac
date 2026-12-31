A=~/Library/Application\ Support/Omoio
osascript -e 'tell application "Omoio" to activate'; sleep 1; see shot $SEEN/03a.jpg; see click 715 330; sleep 3; see shot $SEEN/03b.jpg; see click 684 418
for i in $(seq 200); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done; echo "pid $p after $i"
[ -n "$p" ] && { ps -E -ww -o pid,ppid,pgid,command -p $p; sudo launchctl procinfo $p 2>/dev/null | head -60; }
sleep 7; see shot $SEEN/03c.jpg
find "$A/logs" -type f -mmin -3 | while read -r f; do echo "== $f"; tail -45 "$f"; done
ls -lt ~/Library/Logs/DiagnosticReports | head -5
log show --last 30s --info --predicate "(process == \"Dolphin\" OR eventMessage CONTAINS \"$p\") AND NOT subsystem BEGINSWITH \"com.apple.AppKit\"" 2>/dev/null | cut -c1-230 | tail -60 > "$SEEN/03.log"
grep -iE "exit|kill|signal|tcc|denied|jetsam|crash|abort" "$SEEN/03.log" | tail -20

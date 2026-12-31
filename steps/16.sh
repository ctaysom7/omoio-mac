O=~/Library/Application\ Support/Omoio/dolphin; D="$O/app/Dolphin.app/Contents/MacOS/Dolphin"
t() { n=$1; shift; "$@" "$D" --user "$O/User" --batch --exec ~/Documents/SuDokuL.iso >h$n.txt 2>&1 </dev/null & p=$!; for i in $(seq 16); do sleep 0.5; kill -0 $p 2>/dev/null || break; done; if kill -0 $p 2>/dev/null; then echo "$n: still up after 8s"; kill -9 $p; wait $p 2>/dev/null; else wait $p; echo "$n: ended with $? after $i halves"; tail -4 h$n.txt; fi; }
t plain env
t locale env -u LANGUAGE LC_ALL=C.UTF-8
t userpath env DOLPHIN_EMU_USERPATH="$O/User/"
t both env LC_ALL=C.UTF-8 DOLPHIN_EMU_USERPATH="$O/User/"
echo ==== from omoio
see click 684 418
for i in $(seq 200); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done; echo "pid $p after $i"
ps -E -ww -o pid,ppid,pgid,command -p $p
lsof -p $p 2>/dev/null | awk '$4 ~ /^[0-9]+/' | head; sleep 6; see shot $SEEN/16a.jpg; ls -t ~/Library/Logs/DiagnosticReports /Library/Logs/DiagnosticReports | head

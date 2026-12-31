O=~/Library/Application\ Support/Omoio/dolphin; D="$O/app/Dolphin.app/Contents/MacOS/Dolphin"; H=$HOME
t() { n=$1; shift; "$@" "$D" --user "$O/User" --batch --exec $H/Documents/SuDokuL.iso >h$n.txt 2>&1 </dev/null & p=$!; for i in $(seq 16); do sleep 0.5; kill -0 $p 2>/dev/null || break; done; if kill -0 $p 2>/dev/null; then echo "$n: still up after 8s"; kill -9 $p; wait $p 2>/dev/null; else wait $p; echo "$n: ended with $? after $i halves"; tail -4 h$n.txt; fi; }
t home env HOME="$O"
t all env HOME="$O" LC_ALL=C.UTF-8 DOLPHIN_EMU_USERPATH="$O/User/"
echo ==== from omoio
osascript -e 'tell application "Omoio" to activate'; sleep 1; see click 684 418
for i in $(seq 200); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done; echo "pid $p after $i"
ps -E -ww -o pid,ppid,pgid,command -p $p
sudo lldb -p $p --batch -o "breakpoint set -n exit" -o "breakpoint set -n _exit" -o "breakpoint set -n abort" -o c -o "process status" -o "bt all" > l.txt 2>&1 & sleep 25; head -c 9000 l.txt; see shot $SEEN/17a.jpg
sudo pkill lldb

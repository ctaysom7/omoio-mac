O=~/Library/Application\ Support/Omoio/dolphin
osascript -e 'tell application "Omoio" to activate'; sleep 1; see tap "SuDokuL" 1; sleep 3; see click 684 418
for i in $(seq 60); do p=$(pgrep -f "MacOS/Dolphin" | head -1); [ -n "$p" ] && break; sleep 0.05; done
ps -E -ww -o pid,ppid,pgid,sess,command -p $p; ps -axo pid,ppid,stat,command | grep -i -E "omoio|dolphin" | grep -v grep | cut -c1-250
lsof -p $p 2>/dev/null | awk '$4 ~ /^[0-9]+/' | head -20
sudo lldb -p $p --batch -o "process handle -p true -s false SIGUSR1" -o "breakpoint set -n exit" -o "breakpoint set -n _exit" -o "breakpoint set -n abort" -o c -o "process status" -o "bt all" 2>&1 | head -150

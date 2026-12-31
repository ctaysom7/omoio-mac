O=~/Library/Application\ Support/Omoio/dolphin
osascript -e 'tell application "Omoio" to activate'; sleep 1; see shot $SEEN/14z.jpg; see click 684 418
for i in $(seq 50); do echo "$(perl -MTime::HiRes=time -e 'printf "%.1f",time' | tail -c 5) $(ps -axo pid,ppid,stat,comm | grep "MacOS/Dolphin" | grep -v grep | cut -c1-24 | tr '\n' ' ')"; sleep 0.3; case $i in 6|14|24|36) see shot $SEEN/14-$i.jpg;; esac; done | uniq -f1 -c
tail -8 "$O/User/Logs/dolphin.log"; tail -5 "$O/../logs/omoio.log"; log show --last 40s --predicate 'eventMessage CONTAINS[c] "dolphin" AND (eventMessage CONTAINS "exit" OR eventMessage CONTAINS "termin" OR eventMessage CONTAINS "signal")' 2>/dev/null | cut -c1-260 | tail -25

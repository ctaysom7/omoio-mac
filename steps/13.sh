O=~/Library/Application\ Support/Omoio/dolphin; D="$O/app/Dolphin.app/Contents/MacOS/Dolphin"
see click 715 330; sleep 3; see click 684 418
for i in $(seq 40); do echo "$(date +%S) $(ps -axo pid,ppid,stat,comm | grep -i "MacOS/Dolphin" | grep -v grep | tr '\n' ' ')"; sleep 0.5; [ $i = 16 ] && see shot $SEEN/13a.jpg; done
tail -8 "$O/User/Logs/dolphin.log"; echo ==== by hand
"$D" --user "$O/User" --batch --exec ~/Documents/SuDokuL.iso >h.txt 2>&1 & p=$!; for i in $(seq 24); do sleep 0.5; kill -0 $p 2>/dev/null || { wait $p; echo "ended with $? after $i halves"; break; }; [ $i = 20 ] && see shot $SEEN/13b.jpg; done; kill -9 $p 2>/dev/null
cat h.txt | tail -20; tail -8 "$O/User/Logs/dolphin.log"; cat "$O/User/Config/Dolphin.ini" | head -80

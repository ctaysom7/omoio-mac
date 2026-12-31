O=~/Library/Application\ Support/Omoio/dolphin; D="$O/app/Dolphin.app/Contents/MacOS/Dolphin"; H=$HOME
ls "$O" "$O/User" "$O/User/Config"
t() { n=$1; shift; "$@" "$D" --user "$O/User" --batch --exec $H/Documents/SuDokuL.iso >h$n.txt 2>&1 </dev/null & p=$!; for i in $(seq 16); do sleep 0.5; kill -0 $p 2>/dev/null || break; done; if kill -0 $p 2>/dev/null; then echo "$n: still up after 8s"; see shot $SEEN/02$n.jpg; kill -9 $p; else wait $p; echo "$n: ended with $? after $i halves"; tail -4 h$n.txt; fi; }
t plain env
t home env HOME="$O"
t all env HOME="$O" LC_ALL=C.UTF-8 DOLPHIN_EMU_USERPATH="$O/User/"
t files bash -c 'ulimit -n 256; exec "$@"' x
t plain2 env
ls -la "$O" "$O/Library" 2>&1 | head -30

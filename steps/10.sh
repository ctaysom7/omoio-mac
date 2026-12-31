A=~/Library/Application\ Support/Omoio; D="$A/dolphin/app/Dolphin.app/Contents/MacOS/Dolphin"
t() { n=$1; shift; env "$@" "$D" --user "$A/dolphin/User" --exec ~/Documents/SuDokuL.iso >h$n.txt 2>&1 </dev/null & p=$!; for i in $(seq 18); do sleep 0.5; kill -0 $p 2>/dev/null || break; done; if kill -0 $p 2>/dev/null; then echo "$n: up after 9s"; see shot $SEEN/10$n.jpg; see windows | grep -i dolphin; s=$(date +%s); kill $p; wait $p; echo "polite stop: code $? after $(( $(date +%s)-s ))s"; else wait $p; echo "$n: ended with $?"; tail -5 h$n.txt; fi; }
t xcb QT_QPA_PLATFORM=xcb
t cocoa QT_QPA_PLATFORM=cocoa
for c in "Dolphin.Core.CPUThread=False" "Graphics.Settings.InternalResolution=1"; do n=${c:0:9}; "$D" --user "$A/dolphin/User" --batch --config "$c" --exec ~/Documents/SuDokuL.iso >/dev/null 2>&1 & p=$!; sleep 8; n=$(echo $c | tr -dc A-Z); for i in 1 2 3; do see shot $SEEN/10-$n-$i.jpg; sleep 0.6; done; kill $p; wait $p; echo "$c $?"; done

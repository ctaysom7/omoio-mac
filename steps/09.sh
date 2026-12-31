A=~/Library/Application\ Support/Omoio; D="$A/dolphin/app/Dolphin.app/Contents/MacOS/Dolphin"
pkill -f "MacOS/Dolphin"; sleep 3
cat "$A/dolphin/User/Config/GFX.ini"
for b in Metal Vulkan OGL "Software Renderer"; do n=$(echo $b | cut -c1-3)
 "$D" --user "$A/dolphin/User" --batch --config "Dolphin.Core.GFXBackend=$b" --exec ~/Documents/SuDokuL.iso >/dev/null 2>&1 & p=$!; sleep 9
 for i in 1 2 3; do see shot $SEEN/09-$n-$i.jpg; sleep 0.7; done; see windows | grep -i dolphin; kill $p; sleep 3; kill -9 $p 2>/dev/null; done
"$D" --user "$A/dolphin/User" --batch --config Graphics.Settings.InternalResolution=1 --config Dolphin.Core.CPUThread=False --exec ~/Documents/SuDokuL.iso >/dev/null 2>&1 & p=$!; sleep 9
for i in 1 2 3; do see shot $SEEN/09-one-$i.jpg; sleep 0.7; done; kill $p

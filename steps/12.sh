tail -3 build.txt
A=~/Library/Application\ Support/Omoio; D="$A/dolphin/app/Dolphin.app/Contents/MacOS/Dolphin"
see tap Ignore
r() { n=$1; f=$2; shift 2; "$D" --user "$A/dolphin/User" --batch "$@" --exec "$f" >/dev/null 2>&1 & p=$!; sleep 9; for i in 1 2 3 4; do see shot $SEEN/12-$n-$i.jpg; sleep 0.5; done; kill $p; wait $p; echo "$n $?"; }
r dol "$P/disc/boot.dol"
r safe ~/Documents/SuDokuL.iso --config Graphics.Settings.SafeTextureCacheColorSamples=0
r inter ~/Documents/SuDokuL.iso --config Dolphin.Core.CPUCore=5
r vtx ~/Documents/SuDokuL.iso --config Graphics.Settings.EnableGPUTextureDecoding=False --config Graphics.Settings.BackendMultithreading=False --config Dolphin.Core.AccurateCPUCache=True
tail -3 build.txt

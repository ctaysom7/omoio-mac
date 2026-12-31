O=~/Library/Application\ Support/Omoio/dolphin; tail -40 "$O/User/Logs/dolphin.log"; find "$O/app" -maxdepth 2; ls -lt ~/Library/Logs/DiagnosticReports | head -5
D="$(find "$O/app" -path '*MacOS/Dolphin' | head -1)"; echo "$D"
"$D" -u $PWD/du -b -e $PWD/SuDokuL.iso >d.txt 2>&1 & p=$!; sleep 14; see shot $SEEN/12a.jpg; kill -0 $p && echo iso alive; kill -9 $p; tail -15 d.txt
"$D" -u $PWD/du -b -e $PWD/disc/boot.dol >d2.txt 2>&1 & p=$!; sleep 14; see shot $SEEN/12b.jpg; kill -0 $p && echo dol alive; kill -9 $p; tail -15 d2.txt

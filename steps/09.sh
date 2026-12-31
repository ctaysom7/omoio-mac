cp SuDokuL.iso ~/Documents/
osascript -e 'tell application "System Events" to keystroke "g" using {command down, shift down}'; sleep 2
see type "$HOME/Documents/SuDokuL.iso"; sleep 2; see shot $SEEN/09a.jpg; see key return; sleep 2; see shot $SEEN/09b.jpg; see click 1301 703; sleep 6
cat ~/Library/Application\ Support/Omoio/library.json 2>/dev/null | head -c 800; ls ~/Library/Application\ Support/Omoio

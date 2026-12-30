see tap "Import game" 0; sleep 3; see shot $SEEN/05a.jpg
see tap "Choose a file"; sleep 4; see shot $SEEN/05b.jpg
osascript -e 'tell application "System Events" to keystroke "g" using {command down, shift down}'; sleep 2
see type "$P/SuDokuL.iso"; sleep 1; see shot $SEEN/05c.jpg; see key return; sleep 2; see key return; sleep 6

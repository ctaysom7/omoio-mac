osascript -e 'tell application "Omoio" to activate'; sleep 1
see tap "Use keyboard and mouse"; sleep 3; see click 1251 763; sleep 3; see click 1251 763; sleep 4; see shot $SEEN/04a.jpg
see tap "Choose a file"; sleep 5
osascript -e 'tell application "System Events" to keystroke "g" using {command down, shift down}'; sleep 2
see type "$HOME/Documents/SuDokuL.iso"; sleep 2; see key return; sleep 2; see click 1301 703; sleep 6; see shot $SEEN/04b.jpg

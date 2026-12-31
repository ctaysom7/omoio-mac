# Open Omoio, install Dolphin, and import the game, as in the first playtest.
cp SuDokuL.iso ~/Documents/; open /Applications/Omoio.app; sleep 20
see tap GameCube || see tap Wii; sleep 1; see tap Continue; sleep 4
see tap Install; sleep 6; see wait Installed 200; see tap Continue; sleep 3
for i in 1 2 3; do see wait "Import game" 3 && see wait "first game" 3 && break; see tap "Skip for now" || see tap Continue; sleep 3; done
see shot $SEEN/01a.jpg; see tap "Use keyboard and mouse"; sleep 3; see shot $SEEN/01b.jpg

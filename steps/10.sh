see click 715 275; sleep 3; see shot $SEEN/10a.jpg; see ocr > o; cat o
see tap Play || true; for i in 1 2 3 4 5; do sleep 5; see shot $SEEN/10b$i.jpg; done
see windows | grep -A6 -i "omoio\|dolphin"; pgrep -lf "Dolphin|omoio"
ls -t ~/Library/Application\ Support/Omoio/logs | head; tail -40 "$(ls -t ~/Library/Application\ Support/Omoio/logs/* | head -1)"

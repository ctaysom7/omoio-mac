see tap Continue; sleep 3; see shot $SEEN/04a.jpg
for i in 1 2 3; do see wait "Import game" 3 && see wait "first game" 3 && break; see tap "Skip for now" || see tap Continue; sleep 3; see shot $SEEN/04b$i.jpg; done

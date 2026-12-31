pid=$1
at=$(born "$pid")
held=0
echo ready
while read -r word; do
    case $word in
        hold) held=1 ;;
        free) held=0 ;;
        leave) exit 0 ;;
    esac
done
if [ "$held" = 1 ] && [ -n "$at" ] && [ "$(born "$pid")" = "$at" ]; then
    kill -KILL "$pid"
fi

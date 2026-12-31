for i in $(seq 27); do pgrep -f "tauri build" >/dev/null || break; sleep 10; done; date; ps -axo etime,command | grep -E "rustc|tauri" | grep -v grep | cut -c1-90 | head -4; tail -5 "$P/build.txt"

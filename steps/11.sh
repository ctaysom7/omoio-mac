cd "$GITHUB_WORKSPACE/omoio"; git fetch -q https://github.com/ctaysom7/omoio-mac mac-port && git checkout -q -f FETCH_HEAD; git log -1 --oneline
APPLE_SIGNING_IDENTITY=- nohup npx tauri build --bundles app > "$P/build.txt" 2>&1 </dev/null &
sleep 240; tail -3 "$P/build.txt"

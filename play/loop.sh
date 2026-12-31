# Runs each new steps/NN.sh as it is pushed, and pushes what came of it.
p=$1; export P=$p PATH="$p:$PATH"
git config user.name playtest; git config user.email playtest@users.noreply.github.com
seen="$p/seen"; git worktree add -q --detach "$seen"; cd "$seen"; git checkout -q --orphan mac-port-playtest-seen-$KIND; git rm -rqf .; cd - >/dev/null
export SEEN="$seen"; idle=0
while [ $idle -lt 300 ]; do
  git fetch -q origin mac-port-playtest && git reset -q --hard FETCH_HEAD
  [ -e steps/end ] && exit 0
  ran=
  for s in steps/*.sh; do
    n=$(basename "$s" .sh); [ -e "$s" ] && [ ! -e "$seen/$n.txt" ] || continue
    ran=1; echo "== $n"; cp "$s" "$p/now.sh"
    (cd "$p"; perl -e '$t=shift; $k=fork; if(!$k){setpgrp(0,0); exec @ARGV} $SIG{ALRM}=sub{print "cut off after $t s\n"; system("sudo pkill -9 lldb"); kill "KILL",-$k; exit 99}; alarm $t; waitpid $k,0; exit $?>>8' 300 bash now.sh) >"$seen/$n.txt" 2>&1 </dev/null; echo "exit $?" >>"$seen/$n.txt"
    see shot "$seen/$n.jpg" >>"$seen/$n.txt" 2>&1; see ocr >"$seen/$n.ocr" 2>&1
    tail -c 3000 "$seen/$n.txt"
    (cd "$seen"; git add -A; git commit -qm "$n"; git push -qf origin HEAD:refs/heads/mac-port-playtest-seen-$KIND)
  done
  if [ -n "$ran" ]; then idle=0; else idle=$((idle+1)); sleep 6; fi
done

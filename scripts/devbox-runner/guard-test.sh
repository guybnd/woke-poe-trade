#!/bin/bash
# Checks the guard's answers on made-up events. Runs inside the image
# (devbox-runner.sh build), through the same bash the runner starts it with.
fails=0
own='{"repository":{"full_name":"guybnd/woke-poe-trade"},"sender":{"login":"guybnd"}}'
pr='{"pull_request":{"user":{"login":"guybnd"},"head":{"repo":{"full_name":"guybnd/woke-poe-trade"}},"base":{"repo":{"full_name":"guybnd/woke-poe-trade"}}}}'
push='{"pusher":{"name":"guybnd"},"ref":"refs/heads/master","after":"abc"}'
hand='{"workflow":".github/workflows/test.yml","ref":"refs/heads/x","inputs":null}'

# want, name, event name, actor, triggering actor, jq changes, events to merge
t () {
  local want=$1 name=$2 event=$3 actor=$4 again=$5 change=$6; shift 6
  printf '%s\n' "$@" | jq -s "add | $change" > /tmp/event.json
  run "$want" "$name" "$event" "$actor" "$again"
}
run () {
  local out code
  out=$(env GITHUB_REPOSITORY=guybnd/woke-poe-trade GITHUB_EVENT_NAME="$3" GITHUB_ACTOR="$4" GITHUB_TRIGGERING_ACTOR="$5" \
    /opt/woke-guard/bin/bash -e /opt/woke-guard/job-started.sh /tmp/event.json 2>&1); code=$?
  if { [ "$1" = yes ] && [ $code = 0 ]; } || { [ "$1" = no ] && [ $code != 0 ]; }; then echo "ok    $2: $out"
  else echo "WRONG $2: $out"; fails=$((fails + 1)); fi
}
g=guybnd
t yes "Guy's pull request" pull_request $g $g . "$own" "$pr"
t yes "Guy's push" push $g $g . "$own" "$push"
t yes "Guy's run by hand" workflow_dispatch $g $g . "$own" "$hand"
t no "a fork's pull request" pull_request eve eve '.sender.login="eve" | .pull_request.user.login="eve" | .pull_request.head.repo.full_name="eve/woke-poe-trade"' "$own" "$pr"
t no "a fork's pull request that Guy reopened" pull_request $g $g '.pull_request.user.login="eve" | .pull_request.head.repo.full_name="eve/woke-poe-trade"' "$own" "$pr"
t no "Guy's name in the variables, a fork in the event" push $g $g '.pull_request.head.repo.full_name="eve/woke-poe-trade"' "$own" "$pr"
t no "a deleted fork" pull_request $g $g '.pull_request.head.repo=null' "$own" "$pr"
t no "someone else's pull request in this repo" pull_request $g $g '.pull_request.user.login="eve"' "$own" "$pr"
t no "a bot's run by hand" workflow_dispatch 'github-actions[bot]' 'github-actions[bot]' '.sender.login="github-actions[bot]"' "$own" "$hand"
t no "a bot's event with Guy's name in the variables" workflow_dispatch $g $g '.sender.login="github-actions[bot]"' "$own" "$hand"
t no "started again by someone else" push $g eve . "$own" "$push"
t no "another repo" push $g $g '.repository.full_name="guybnd/HomeUp"' "$own" "$push"
t no "pull_request_target" pull_request_target $g $g . "$own" "$pr"
t no "a schedule" schedule $g $g '{schedule:"* * * * *"}' "$own"
t no "a comment" issue_comment $g $g '.comment={} | .issue={}' "$own"
t no "a finished workflow" workflow_run $g $g '.workflow={} | .workflow_run={} | .ref="x"' "$own"
t no "a similar name" push guybnd2 guybnd2 '.sender.login="guybnd2"' "$own" "$push"
echo '{' > /tmp/event.json; run no "a broken event" push $g $g
: > /tmp/event.json; run no "an empty event" push $g $g
echo '[]' > /tmp/event.json; run no "a list" push $g $g
rm /tmp/event.json; run no "no event" push $g $g

# What a workflow's `env:` could try before the guard's first line.
printf '%s\n' "$own" "$push" | jq -s add > /tmp/event.json
out=$(env BASH_ENV='$(touch /tmp/pwned)' LD_PRELOAD=/tmp/x.so PS4='$(touch /tmp/pwned)' SHELLOPTS=xtrace PATH=/tmp:$PATH GITHUB_REPOSITORY=guybnd/woke-poe-trade GITHUB_EVENT_NAME=push GITHUB_ACTOR=guybnd GITHUB_TRIGGERING_ACTOR=guybnd \
  /opt/woke-guard/bin/bash -e /opt/woke-guard/job-started.sh /tmp/event.json 2>&1)
if [ -e /tmp/pwned ] || [ "$out" != "Guard: guybnd's own job, allowed." ]; then echo "WRONG code from the job's env ran: $out"; fails=$((fails + 1)); else echo "ok    nothing from the job's env ran: $out"; fi
# The same with plain bash, so the check above is known to be able to fail.
BASH_ENV='$(touch /tmp/pwned)' /bin/bash -c : 2>/dev/null
if [ -e /tmp/pwned ]; then echo "ok    plain bash does run it"; else echo "WRONG the BASH_ENV check checks nothing"; fails=$((fails + 1)); fi
# A real refusal, as the runner starts it, with a stand-in worker: it must be
# dead afterwards, also when the guard can't write its log (a full disk).
cp /usr/bin/python3 /tmp/Runner.Worker
refuse () {
  /tmp/Runner.Worker -c 'import time; time.sleep(60)' &
  local w=$!
  sleep 0.5
  /opt/woke-guard/bin/bash -e /opt/woke-guard/job-started.sh > /dev/null 2>&1
  sleep 0.2
  if pgrep -x Runner.Worker > /dev/null; then echo "WRONG $1: the worker lives"; fails=$((fails + 1)); kill -9 $w
  else echo "ok    $1: the worker is dead"; fi
} 2>/dev/null
refuse "a refusal"
rm -f /runner/guard.log; mkdir /runner/guard.log
refuse "a refusal that can't be logged"
echo "$fails wrong"
exit $((fails > 0))

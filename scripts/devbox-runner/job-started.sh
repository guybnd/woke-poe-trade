#!/bin/bash
# The guard. GitHub's runner calls it before a job's first step
# (ACTIONS_RUNNER_HOOK_JOB_STARTED). It lets a job run only when all hold:
#   - the event is a pull request, a push or a run started by hand,
#   - it happened in guybnd/woke-poe-trade and guybnd did it,
#   - a pull request's branch is in that repo, not in a fork.
# Anything else, or anything it can't read, is refused.
#
# It decides on the event the runner has just written, at a fixed path. The
# GITHUB_* variables can only refuse a job, never allow one.
#
# A refusal kills the runner's worker. Failing this script isn't enough: the
# runner would still run every step marked `if: always()`.

# The runner starts this with `bash -e`: a command that fails (a full disk) must
# not end it before the kill.
set +e
trap '' INT TERM HUP PIPE

OWNER=guybnd
REPO=guybnd/woke-poe-trade
EVENT=${1:-/runner/_work/_temp/_github_workflow/event.json}

check () {
  [ -f "$EVENT" ] || { echo 'no event file'; return 1; }
  local why
  why=$(/usr/bin/jq -rs --arg owner "$OWNER" --arg repo "$REPO" '
    if length != 1 then "unreadable event" else .[0]
    | if type != "object" then "unreadable event"
      elif .repository.full_name != $repo then "repo is \(.repository.full_name)"
      elif .sender.login != $owner then "started by \(.sender.login)"
      elif has("pull_request") then
        if .pull_request.head.repo.full_name != $repo then "pull request from \(.pull_request.head.repo.full_name)"
        elif .pull_request.base.repo.full_name != $repo then "pull request into \(.pull_request.base.repo.full_name)"
        elif .pull_request.user.login != $owner then "pull request by \(.pull_request.user.login)"
        else "ok" end
      elif has("pusher") and has("ref") and has("after") then "ok"
      elif has("workflow") and has("ref") and (has("workflow_run") | not) then "ok"
      else "event is not a pull request, push or manual run" end
    end' "$EVENT" 2>/dev/null) || why='unreadable event'
  [ "$why" = ok ] || { echo "${why:-unreadable event}"; return 1; }
  [ "$GITHUB_REPOSITORY" = "$REPO" ] || { echo "repo is $GITHUB_REPOSITORY"; return 1; }
  [ "$GITHUB_ACTOR" = "$OWNER" ] || { echo "actor is $GITHUB_ACTOR"; return 1; }
  [ "$GITHUB_TRIGGERING_ACTOR" = "$OWNER" ] || { echo "started again by $GITHUB_TRIGGERING_ACTOR"; return 1; }
  case "$GITHUB_EVENT_NAME" in
    pull_request|push|workflow_dispatch) ;;
    *) echo "event is $GITHUB_EVENT_NAME"; return 1 ;;
  esac
}

if reason=$(check); then
  echo "Guard: $OWNER's own job, allowed."
  [ -n "$1" ] && exit 0
  case "$HOSTNAME" in *-small) exit 0 ;; esac
  # The machine is shared: a test job waits for room in its slot pool, which
  # all its CI runners and local runs use (/opt/slotpool, mounted read-only;
  # its state in /run/slotpool). The pool says how long a job may wait, and it
  # never fails the job: missing or broken, the job starts.
  if [ -x /usr/bin/python3 ] && [ -f /opt/slotpool/slots ] && [ -w /run/slotpool ]; then
    /usr/bin/timeout -k 5 3600 /usr/bin/python3 /opt/slotpool/slots hook-start --class woke
    exit 0
  fi
  # No pool: wait (10 minutes at most) until 4 GB are free, so this job isn't
  # the one that fills the machine up.
  for i in {1..40}; do
    free=$(/usr/bin/awk '/^MemAvailable/ { print int($2 / 1024) }' /proc/meminfo)
    [ "${free:-9999}" -ge 4096 ] && break
    echo "The devbox has ${free} MB free, waiting for 4096."
    /usr/bin/sleep 15
  done
  exit 0
fi
reason=$(printf '%s' "$reason" | /usr/bin/tr -cd '[:alnum:] ._/-' | /usr/bin/cut -c1-200)
echo "Guard: refused, $reason."
# The test calls it with an event file of its own and only wants the answer.
[ -n "$1" ] && exit 1
/usr/bin/sleep 1 # lets the line above reach the job's log
# Never returns while the worker lives, so no step can start.
until /usr/bin/pkill -KILL -x Runner.Worker; [ $? = 1 ]; do /usr/bin/sleep 0.2; done
echo "$(/usr/bin/date -u +%FT%TZ) refused run ${GITHUB_RUN_ID//[^0-9]/}: $reason" >> /runner/guard.log
exit 1

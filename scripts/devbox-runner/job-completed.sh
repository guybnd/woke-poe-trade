#!/bin/bash
# GitHub's runner calls it after a job (ACTIONS_RUNNER_HOOK_JOB_COMPLETED): gives
# the job's room in the machine's slot pool back (see job-started.sh). The pool
# also takes it back by itself once the job's worker has ended.
set +e
if [ -x /usr/bin/python3 ] && [ -f /opt/slotpool/slots ] && [ -w /run/slotpool ]; then
  /usr/bin/timeout -k 5 30 /usr/bin/python3 /opt/slotpool/slots hook-end
fi
exit 0

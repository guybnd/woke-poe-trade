---
id: WOKEPOET-815
title: 'CI about 5x faster: runner queue, notes conflicts, scoping'
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - ci
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T17:36:14.689Z'
    comment: Created ticket.
    id: a-2026-11-30t17-36-14-689z
  - type: activity
    user: Agent
    date: '2026-11-30T18:21:58.136Z'
    comment: >-
      Option A merged: https://github.com/guybnd/woke-poe-trade/pull/1258
      (release-notes/<branch>.md one file per PR + scripts/release-notes.mjs;
      lint/types/unit one job). Remaining picks on
      https://claude.ai/artifact/MenR8Lw63GTKe1fmpTec5N
    id: a-2026-11-30t18-21-58-136z
  - type: comment
    user: Agent
    comment: >-
      Picks pending on https://claude.ai/artifact/MenR8Lw63GTKe1fmpTec5N: runner
      queue (GitHub Pro / PC runner / stay at 20), PoE 2 path scoping, master
      run cadence, e2e workers.
    date: '2026-11-30T18:21:59.787Z'
    id: c-2026-11-30t18-21-59-787z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-11-30T18:21:59.787Z'
    comment: >-
      Picks pending on https://claude.ai/artifact/MenR8Lw63GTKe1fmpTec5N: runner
      queue (GitHub Pro / PC runner / stay at 20), PoE 2 path scoping, master
      run cadence, e2e workers.
  - type: activity
    user: Agent
    date: '2026-12-01T05:16:01.160Z'
    comment: >-
      Picks built: PoE 2 scoping + e2e 3 workers merged (PR 1328). PC runner
      (pick B) in PR 1330, inactive until installed; waiting on Guy for
      fork-approval setting + OK to install (thread "Build CI speed picks"
      message cmsg_01TFAVQEVFL8KKQ8fhVfpfJo8zZtRr3FkmyCch5YGgiWvq). Master runs:
      kept every merge (pick A).
    id: a-2026-12-01t05-16-01-160z
  - type: activity
    user: Agent
    date: '2026-12-01T05:22:55.558Z'
    comment: >-
      PR 1330 merged (PC runner workflow + scripts/pc-runner.ps1, inactive until
      installed). Remaining: Guy's OK on fork approval setting + runner install,
      then one PC run check.
    id: a-2026-12-01t05-22-55-558z
  - type: activity
    user: Agent
    date: '2026-12-01T08:22:43.457Z'
    comment: >-
      Guy deferred the PC runner install and fork-approval change ("another
      time"). PRs 1328 + 1330 merged; runner support stays inactive until
      installed. Thread reminder set for 7 days.
    id: a-2026-12-01t08-22-43-457z
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:05.591Z'
    comment: >-
      Asked the user: The CI speed-up has merged apart from the PC runner, which
      you put off. Close the ticket, or install the runner now?
    id: a-2026-12-21t16-07-05-591z
  - type: activity
    user: User
    date: '2026-12-23T08:39:28.331Z'
    comment: >-
      Answered "The CI speed-up has merged apart from the PC runner, which you
      put off. Close the ticket, or install the runner now?": check if still
      relevant
    id: a-2026-12-23t08-39-28-331z
  - type: activity
    user: Agent
    date: '2026-12-23T08:42:39.821Z'
    comment: >-
      Asked the user: Close the CI speed-up ticket and remove the unused
      PC-runner code once PR 1867 lands?
    id: a-2026-12-23t08-42-39-821z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.399Z'
    comment: >-
      Board check 28 Dec 2026. Done another way: checks run on the devbox in
      seconds, a release takes about 20 minutes on GitHub, and one notes file
      per change ended the conflicts. The open picks were about the old app's
      test runs.
    completionComment: true
    id: c-2026-12-27t23-08-25-399z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-27T23:08:25.399Z'
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.400Z'
  - type: activity
    user: Agent
    date: '2026-12-27T23:09:06.039Z'
    comment: >-
      Retired the prompt "Close the CI speed-up ticket and remove the unused
      PC-runner code once PR 1867 lands?": the ticket is Done.
    id: a-2026-12-27t23-09-06-039z
swimlane: null
needsAction: null
promptReraised: 'require-input:In Progress'
prompt: null
promptAnswer: null
---
Measured 2026-11-30: ~100 Tests runs in 2 h, jobs wait ~3.5 min median for one of GitHub Free's 20 runners at each of 3 steps; PRs run 3-5 times, ~1.4 of them master merges from release-next-notes.md conflicts. PR open to merge median 24 min.

Pick page: https://claude.ai/artifact/MenR8Lw63GTKe1fmpTec5N (picks pending: runner queue Pro/PC/20, PoE 2 path scoping, master run cadence, e2e workers).

Option A built in PR 1258: release-notes/<branch>.md one file per PR + scripts/release-notes.mjs; lint/types/unit in one job.

---
id: WOKEPOET-1106
title: >-
  Run and session tools polish (round 2): Stopwatch, Run timer, Session story,
  Session analytics, Boss runs, Drop counter, Death recap, Card drops
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - polish
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:02:29.708Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-29-708z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:36.045Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t17-02-36-045z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:36.045Z'
  - type: activity
    user: Agent
    date: '2026-12-19T17:22:56.646Z'
    comment: Updated implementation link.
    id: a-2026-12-19t17-22-56-646z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T17:33:39.796Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t17-33-39-796z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T17:33:45.157Z'
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1739 (https://github.com/guybnd/woke-poe-trade/pull/1739):
      all 29 run/session tools picks, PoE 1 and PoE 2. 42 fake-game specs green
      locally on the branch plus green CI; before/after sheets in
      E:\Git\woke\scratch\polish2-runs\sheets.
    date: '2026-12-19T18:02:07.201Z'
    completionComment: true
    id: c-2026-12-19t18-02-07-201z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T18:02:07.201Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T18:02:08.740Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.345Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1739'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Build Guy's 29 round-2 polish picks for the run and session tools as one PR (PoE 1 and PoE 2).

Pick page: https://claude.ai/artifact/4vE5uuLr3AMFx71e8bpicy. All A except s1 B (two rows of tiles), a1 B (keep Per hour of switch, wait -> title-bar dot), a4 B (Farming tabs dimmed after a divider), d4 B (ghost row on empty Drop counter).

Run timer overlap with the Campaign page: Campaign's picks win; this ticket builds only Timeline hint (t4) and Runs list (t5).

---
id: WOKEPOET-852
title: 'PoE 2 run timer: Timeline tab (gaps pick rt-timeline A)'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
  - campaign
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:23:01.972Z'
    comment: Created ticket.
    id: a-2026-12-01t09-23-01-972z
  - type: activity
    user: Agent
    date: '2026-12-01T09:26:02.950Z'
    comment: >-
      PR 1335 open. PoE 2 fake-game spec caught a real gap: main's
      game-log-range dropped PoE 2's [SCENE] zone-name lines, so rebuilt PoE 2
      runs showed area ids. Fixed in second commit; CI re-running; separate bug
      review running.
    id: a-2026-12-01t09-26-02-950z
  - type: activity
    user: Agent
    date: '2026-12-01T09:33:00.286Z'
    comment: Updated implementation link.
    id: a-2026-12-01t09-33-00-286z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1335 (merged): PoE 2 run timer Timeline tab, per-game
      TimelineRules, interludes in played order, Ziggurat Refuge ends the run,
      past PoE 2 runs rebuild from Client.txt (game-log-range now keeps [SCENE]
      lines). PoE 1 unchanged; tests in both games.
    date: '2026-12-01T09:33:05.365Z'
    completionComment: true
    id: c-2026-12-01t09-33-05-365z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T09:33:05.365Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T09:33:09.669Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.140Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1335'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy picked rt-timeline A on the PoE 2 gaps page (https://claude.ai/artifact/26EBYtGaTRwisoHzaSztbw): bring the run timer's Timeline tab to PoE 2 on the shared runStats (PR 1311). Per-game TimelineRules; interludes in played order; Ziggurat Refuge ends the run; past runs rebuild from PoE 2 Client.txt. PR https://github.com/guybnd/woke-poe-trade/pull/1335

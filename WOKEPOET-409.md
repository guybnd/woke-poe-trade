---
id: WOKEPOET-409
title: Alt+T dead with PoB builds off (atlas drawing lost too)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-20T04:27:03.627Z'
    comment: Created ticket.
    id: a-2026-11-20t04-27-03-627z
  - type: activity
    user: Agent
    date: '2026-12-01T16:36:55.360Z'
    comment: Updated implementation link.
    id: a-2026-12-01t16-36-55-360z
  - type: comment
    user: Agent
    comment: 'Board cleanup: fixed in PR 669 (merged 2026-11-20).'
    date: '2026-12-01T16:36:57.348Z'
    completionComment: true
    id: c-2026-12-01t16-36-57-348z
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-12-01T16:36:57.348Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.939Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/669'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's Alt+T stopped working on 2026-11-20. Cause: the tree key was registered only by the PoB builds widget, and PoB builds is switched off in his live config. Fix in PR https://github.com/guybnd/woke-poe-trade/pull/669: register once while PoB builds or Atlas strategies is on.

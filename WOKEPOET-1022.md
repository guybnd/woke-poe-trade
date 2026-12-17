---
id: WOKEPOET-1022
title: 'PoE 2: no influence icon on listing mods ("Hunter''s" Accuracy)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T07:43:41.686Z'
    comment: Created ticket.
    id: a-2026-12-16t07-43-41-686z
  - type: activity
    user: Agent
    date: '2026-12-16T07:43:43.505Z'
    comment: Updated implementation link.
    id: a-2026-12-16t07-43-43-505z
  - type: comment
    user: Agent
    comment: >-
      Merged in #1622 with CI green; new test fails on master in PoE 2, passes
      on the branch; PoE 1 icons unchanged.
    date: '2026-12-16T07:43:44.656Z'
    completionComment: true
    id: c-2026-12-16t07-43-44-656z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T07:43:44.656Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T07:43:46.303Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:08.032Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1622'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** PoE 2 trade listing tooltips showed PoE 1 influence icons on mods whose name sounds like one ("Hunter's" Accuracy). modSource now runs in PoE 1 only. Shipped in #1622.

---
id: WOKEPOET-956
title: >-
  PoE 2 gem tooltips: full 1.0 data, Ctrl+Space gem side as tooltip + level
  table
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T02:48:45.126Z'
    comment: Created ticket.
    id: a-2026-12-12t02-48-45-126z
  - type: activity
    user: Agent
    date: '2026-12-12T04:13:05.994Z'
    comment: Updated implementation link.
    id: a-2026-12-12t04-13-05-994z
  - type: comment
    user: Agent
    comment: >-
      PR 1491 merged. PoE 2 gems now show their real tooltip with a wheel level
      bar, and the level table goes to 40 using game-file data. The 59 removed
      0.5 gems are hidden, empty rows are gone, and recommended supports are
      removed. A test fails if any listed gem lacks data.
    date: '2026-12-12T04:13:07.442Z'
    completionComment: true
    id: c-2026-12-12t04-13-07-442z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T04:13:07.442Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T04:13:16.974Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:09.220Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1491'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy: Rapid Attacks III tooltip thin, empty rows in Ctrl+Space gem side, Hidden duplicates, drop Recommended supports, show real gem tooltip / level scaling.

Cause: 59 PoE 2 gems in items.ndjson are 0.5 gems removed in 1.0.
Pick page: https://claude.ai/artifact/RA7KSyM5728ZECV3HmD7F4
Branch: poe2-gem-tips

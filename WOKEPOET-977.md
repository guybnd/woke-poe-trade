---
id: WOKEPOET-977
title: Read every unique mod line in PoE 1 and PoE 2 (sweep + guard test)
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
    date: '2026-12-13T05:09:34.950Z'
    comment: Created ticket.
    id: a-2026-12-13t05-09-34-950z
  - type: activity
    user: Agent
    date: '2026-12-13T05:49:04.224Z'
    comment: Updated implementation link.
    id: a-2026-12-13t05-49-04-224z
  - type: comment
    user: Agent
    comment: >-
      PR 1521 merged. Every PoE 1 and PoE 2 unique line the trade site lists now
      reads (guard test unique-mod-sweep.test.ts). Lines with no trade filter
      show plainly. Greentusk is fixed too: wordings broken after a space are
      now read.
    date: '2026-12-13T05:49:07.280Z'
    completionComment: true
    id: c-2026-12-13t05-49-07-280z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T05:49:07.280Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T05:49:07.813Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:01.915Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1521'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy kept hitting "Not recognized modifier" on PoE 2 uniques (The Wanderer). Sweep all unique mods from the game files, fix matching, untradable lines shown plain, guard test test/woke/unique-mod-sweep.test.ts. PR https://github.com/guybnd/woke-poe-trade/pull/1521

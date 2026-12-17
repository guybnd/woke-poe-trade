---
id: WOKEPOET-973
title: 'Price check: DPS roll bar looks empty on low rolls'
status: Released
priority: Low
effort: None
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T03:05:07.518Z'
    comment: Created ticket.
    id: a-2026-12-13t03-05-07-518z
  - type: activity
    user: Agent
    date: '2026-12-13T03:18:19.185Z'
    comment: Updated implementation link.
    id: a-2026-12-13t03-18-19-185z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1515: lit tick at the fill's end on the stat header's big roll
      bars (PoE 1 + PoE 2 spec).
    date: '2026-12-13T03:18:21.846Z'
    completionComment: true
    id: c-2026-12-13t03-18-21-846z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T03:18:21.846Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T03:18:23.851Z'
  - type: activity
    user: Agent
    date: '2026-12-13T03:38:27.930Z'
    comment: >-
      Follow-up PR 1518 merged: picked header numbers (DPS always) keep their
      bar and range; PR 1484 had hidden them.
    id: a-2026-12-13t03-38-27-930z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:03.876Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1515'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy: 288 DPS (278-347) bar looked empty. Fill was right (14%). Fix: lit tick at the fill's end on the big numbers' bars. PR https://github.com/guybnd/woke-poe-trade/pull/1515

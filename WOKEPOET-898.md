---
id: WOKEPOET-898
title: 'PoE 2 areas, route, drop levels, Vaal outcomes from game files'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-890
history:
  - type: activity
    user: Agent
    date: '2026-12-03T01:15:58.627Z'
    comment: Created ticket.
    id: a-2026-12-03t01-15-58-627z
  - type: activity
    user: Agent
    date: '2026-12-03T01:15:58.627Z'
    comment: Created as subtask of WOKEPOET-890.
    id: a-2026-12-03t01-15-58-627z
  - type: activity
    user: Agent
    date: '2026-12-03T01:16:00.525Z'
    comment: Updated implementation link.
    id: a-2026-12-03t01-16-00-525z
  - type: comment
    user: Agent
    comment: Shipped in PR 1404. These four PoE 2 builds now read the game's files.
    date: '2026-12-03T01:16:01.522Z'
    completionComment: true
    id: c-2026-12-03t01-16-01-522z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T01:16:01.522Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T01:16:01.918Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.455Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1404'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
PR https://github.com/guybnd/woke-poe-trade/pull/1404: areas.json, campaign-route areas, base-drops.json and corruption.json are built from the game's WorldAreas, BaseItemTypes and Mods tables. The output is identical except for the source lines. --repoe is kept as a fallback.

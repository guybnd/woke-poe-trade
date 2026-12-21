---
id: WOKEPOET-658
title: 'Run tracker: remember more than the last map instance'
status: Released
priority: Low
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-27T11:31:11.201Z'
    comment: Created ticket.
    id: a-2026-11-27t11-31-11-201z
  - type: activity
    user: Agent
    date: '2026-12-01T17:12:04.062Z'
    comment: Updated implementation link.
    id: a-2026-12-01t17-12-04-062z
  - type: comment
    user: Agent
    comment: >-
      Fixed in PR 1369: Drop counter remembers the last 16 map instances
      (shared/map-runs.ts countNewMap), so A -> B -> A counts A once.
    date: '2026-12-01T17:12:10.908Z'
    completionComment: true
    id: c-2026-12-01t17-12-10-908z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T17:12:10.908Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T17:12:18.291Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.770Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1369'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
countNewMap (renderer/src/web/woke/shared/map-areas.ts:39-46) keeps only one lastMapInstance (areaId:seed), so map A → map B → back to A counts A twice. A log line with no seed also counts every re-entry.

Fix idea: keep a short list of recent instance keys.

Guy: may matter more for campaign runs, where you go back and forth between zones. No work for now.

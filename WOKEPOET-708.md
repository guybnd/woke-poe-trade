---
id: WOKEPOET-708
title: 'Loot filter: "Every page" global step row restored'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-649
history:
  - type: activity
    user: Agent
    date: '2026-11-28T05:45:23.490Z'
    comment: Created ticket.
    id: a-2026-11-28t05-45-23-490z
  - type: activity
    user: Agent
    date: '2026-11-28T05:45:23.490Z'
    comment: Created as subtask of WOKEPOET-649.
    id: a-2026-11-28t05-45-23-490z
  - type: comment
    user: Agent
    comment: Merged at 89950b2; dev build reloaded.
    completionComment: true
    date: '2026-11-28T05:45:29.987Z'
    id: c-2026-11-28t05-45-29-987z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-28T05:45:30.997Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:06.520Z'
baselineCommit: a717ec34993c84c76511c3a3c34d120fd5288bb7
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1058'
swimlane: null
diffSummary:
  - file: renderer/src/web/woke/pob-builds/BuildDetail.vue
    additions: 4
    deletions: 4
  - file: renderer/src/web/woke/pob-builds/build-model.ts
    additions: 14
    deletions: 0
  - file: renderer/test/woke/pob-builds.test.ts
    additions: 39
    deletions: 1
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
An "Every page" step row above the page and section ones. PR: https://github.com/guybnd/woke-poe-trade/pull/1058 (89950b2).

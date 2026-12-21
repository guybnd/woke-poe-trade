---
id: WOKEPOET-712
title: 'Recipes: rows default to the reward''s live price'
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
    date: '2026-11-28T07:21:31.798Z'
    comment: Created ticket.
    id: a-2026-11-28t07-21-31-798z
  - type: activity
    user: Agent
    date: '2026-11-28T07:21:31.798Z'
    comment: Created as subtask of WOKEPOET-649.
    id: a-2026-11-28t07-21-31-798z
  - type: comment
    user: Agent
    comment: PR 1064 merged.
    completionComment: true
    date: '2026-11-28T07:21:35.787Z'
    id: c-2026-11-28t07-21-35-787z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-28T07:21:36.507Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:06.398Z'
baselineCommit: a717ec34993c84c76511c3a3c34d120fd5288bb7
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1064'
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
Built in PR 1064.

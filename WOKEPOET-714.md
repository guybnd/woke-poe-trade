---
id: WOKEPOET-714
title: >-
  Originator maps recognised and priced; guessed special maps never hide on a
  step that's off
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
    date: '2026-11-28T07:36:08.396Z'
    comment: Created ticket.
    id: a-2026-11-28t07-36-08-396z
  - type: activity
    user: Agent
    date: '2026-11-28T07:36:08.396Z'
    comment: Created as subtask of WOKEPOET-649.
    id: a-2026-11-28t07-36-08-396z
  - type: comment
    user: Agent
    comment: PR 1078 merged.
    completionComment: true
    date: '2026-11-28T07:36:12.363Z'
    id: c-2026-11-28t07-36-12-363z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-28T07:36:12.922Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:06.382Z'
baselineCommit: a717ec34993c84c76511c3a3c34d120fd5288bb7
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1078'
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
Built in PR 1078.

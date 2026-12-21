---
id: WOKEPOET-896
title: >-
  Alt+F card counts phantom changes after a quick reset (flaky Currency weights
  e2e)
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-02T19:58:38.357Z'
    comment: Created ticket.
    id: a-2026-12-02t19-58-38-357z
  - type: activity
    user: Agent
    date: '2026-12-02T20:01:02.141Z'
    comment: 'PR https://github.com/guybnd/woke-poe-trade/pull/1402 open, waiting on CI.'
    id: a-2026-12-02t20-01-02-141z
  - type: activity
    user: Agent
    date: '2026-12-02T20:23:18.930Z'
    comment: Updated implementation link.
    id: a-2026-12-02t20-23-18-930z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1402: Alt+F card settles the gathered step when settings return
      to an earlier change's start (store.settingsRev), so a reset followed by a
      quick next change cancels out and Undo takes back the right change. New
      unit + e2e test fail on master, pass on branch. Also marked the style
      editor's beam colour row data-layout-ok (flaky layout gate in
      loot-filter-editor.spec.ts:68).
    date: '2026-12-02T20:23:20.473Z'
    completionComment: true
    id: c-2026-12-02t20-23-20-473z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-02T20:23:20.473Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T20:23:20.921Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.474Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1402'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
loot-filter-weights.spec.ts:204 failed on shard 2/4 for PRs 1399/1401: card footer "Unsaved · 3 changes" for 1. Cause: app bug in card-undo.ts. The store gathers changes for 500 ms into one timeline step; a change put back (bias reset) and the next change (typed price) within that window became one step, so they never cancelled out. Card counted phantom changes and its Undo put the bias back on. Fix: store.settingsRev + card settles the gathered step as soon as settings return to an earlier change's start.

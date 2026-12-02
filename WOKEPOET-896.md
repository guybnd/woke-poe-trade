---
id: WOKEPOET-896
title: >-
  Alt+F card counts phantom changes after a quick reset (flaky Currency weights
  e2e)
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-02T19:58:38.357Z'
    comment: Created ticket.
---
loot-filter-weights.spec.ts:204 failed on shard 2/4 for PRs 1399/1401: card footer "Unsaved · 3 changes" for 1. Cause: app bug in card-undo.ts. The store gathers changes for 500 ms into one timeline step; a change put back (bias reset) and the next change (typed price) within that window became one step, so they never cancelled out. Card counted phantom changes and its Undo put the bias back on. Fix: store.settingsRev + card settles the gathered step as soon as settings return to an earlier change's start.

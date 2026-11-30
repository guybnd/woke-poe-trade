---
id: WOKEPOET-781
title: >-
  CI speedups: scoped hand runs, lint/types job, build cache, loot spec split,
  flaky specs
status: In Progress
priority: Medium
effort: None
assignee: Agent
tags:
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T09:47:41.577Z'
    comment: Created ticket.
    id: a-2026-11-30t09-47-41-577z
  - type: comment
    user: Agent
    comment: >-
      Pick page (all A): https://claude.ai/artifact/FbujRrmriWNE5NVJeTFzdx. PR 1
      on branch ci-speed (workflow, cache, loot spec split, scoped hand runs);
      flaky spec fixes follow in PR 2.
    date: '2026-11-30T09:55:20.602Z'
    selfAttested: true
    id: c-2026-11-30t09-55-20-602z
---
> **TL;DR** CI feels slow from reruns and duplicate runs, not run time. Guy picked A on all five fixes (pick page https://claude.ai/artifact/FbujRrmriWNE5NVJeTFzdx).

1. woke-check cloud's hand-started run is scoped like a PR, and the PR run skips when that commit already passed.
2. Lint + types in their own job.
3. Cache the overlay + fake-app builds keyed by source.
4. Split loot-filter.spec.ts into several files.
5. Fix flaky specs: loot filter, map toast, price-check socket colours, scarab flip (second PR).

No perf budget changes.

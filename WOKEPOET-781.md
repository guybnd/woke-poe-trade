---
id: WOKEPOET-781
title: >-
  CI speedups: scoped hand runs, lint/types job, build cache, loot spec split,
  flaky specs
status: Released
priority: Medium
effort: None
assignee: Agent
tags:
  - feature
createdBy: Agent
updatedBy: You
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
  - type: comment
    user: Agent
    comment: 'Merged in PRs #1204 and #1205 (all five A picks).'
    date: '2026-11-30T10:23:19.103Z'
    completionComment: true
    id: c-2026-11-30t10-23-19-103z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T10:23:19.103Z'
  - type: comment
    user: Agent
    comment: >-
      Both PRs are merged. #1204: hand-started runs are scoped to what the
      branch changed, and a PR whose commit already passed (with master's tip in
      it) skips its own run. Lint and types now run beside the unit tests. The
      overlay build and Chromium are cached. The loot filter spec is split into
      4 files. #1205: fixes for the map toast, dock undo (plus a unit test),
      glance bar and scarab flip flakes. A branch's hand run went from about 7.7
      min to 3–4 min, and a full run from 7.5 to 6.3 min.
    completionComment: true
    date: '2026-11-30T10:23:23.302Z'
    id: c-2026-11-30t10-23-23-302z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T10:23:25.746Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.227Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1205'
swimlane: null
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** CI feels slow from reruns and duplicate runs, not run time. Guy picked A on all five fixes (pick page https://claude.ai/artifact/FbujRrmriWNE5NVJeTFzdx).

1. woke-check cloud's hand-started run is scoped like a PR, and the PR run skips when that commit already passed.
2. Lint + types in their own job.
3. Cache the overlay + fake-app builds keyed by source.
4. Split loot-filter.spec.ts into several files.
5. Fix flaky specs: loot filter, map toast, price-check socket colours, scarab flip (second PR).

No perf budget changes.

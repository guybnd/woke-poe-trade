---
id: WOKEPOET-1008
title: 'Bug hunt 2026-12-15: 22 bugs in #1557–#1580'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
  - epic
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:32.313Z'
    comment: Created ticket.
    id: a-2026-12-15t07-33-32-313z
  - type: activity
    user: Agent
    date: '2026-12-15T07:34:35.903Z'
    comment: >-
      Four fixers started, one per subtask: fix/doubt-lookup (1009),
      fix/review-hold (1010), fix/poe2-weights-fixes (1011), fix/loot-pin-wheel
      (1012). Worktrees under E:\Git\woke\wt\. Each opens a PR with Proof; the
      coordinator reviews and merges.
    id: a-2026-12-15t07-34-35-903z
  - type: activity
    user: Agent
    date: '2026-12-15T08:04:04.820Z'
    comment: >-
      Follow-up found while fixing 1009: PoE 2 Alt+F listed unique flasks as
      unpriced (same variant-only lookup in Loot2Card.vue). Fixed and merged in
      https://github.com/guybnd/woke-poe-trade/pull/1590.
    id: a-2026-12-15t08-04-04-820z
  - type: activity
    user: Agent
    date: '2026-12-15T08:50:22.372Z'
    comment: Updated implementation link.
    id: a-2026-12-15t08-50-22-372z
  - type: comment
    user: Agent
    comment: >-
      All 22 bugs fixed and merged: #1587 (1009), #1589 (1010), #1592 (1011),
      #1588 (1012), plus follow-up #1590 (PoE 2 Alt+F unique flask prices). Left
      for Guy: What's new lines loot-filter-price-review and
      loot-always-show-pin show in PoE 1 only; profiles saved before v9 keep
      weights off; hovered number boxes no longer take the wheel (page scrolls).
    date: '2026-12-15T08:50:24.263Z'
    completionComment: true
    id: c-2026-12-15t08-50-24-263z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T08:50:24.263Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T08:50:24.792Z'
  - type: activity
    user: Agent
    date: '2026-12-15T09:00:46.543Z'
    comment: >-
      Guy chose to show both lines in PoE 2: the loot-filter-price-review and
      loot-always-show-pin What's new lines now name both games. Merged in
      https://github.com/guybnd/woke-poe-trade/pull/1593.
    id: a-2026-12-15t09-00-46-543z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:19.944Z'
subtasks:
  - WOKEPOET-1009
  - WOKEPOET-1010
  - WOKEPOET-1011
  - WOKEPOET-1012
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1588'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** A read-through of today's 23 merged PRs found 22 bugs (10 high). Fixed in four PRs, one per subtask.

Full findings with file:line and scenarios: `E:\Git\woke\scratch\bughunt-1215\findings.md`.

Worst: price doubt checks almost never find poe.ninja's row; PoE 2 Extra socket shows corrupted gear; new PoE 2 players get Rare weights off; switching league wipes the price review and applies waiting drops; Show me for price review lands on the Loot tab.

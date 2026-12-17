---
id: WOKEPOET-993
title: 'Prices tab polish: art, labels, folds, tick boxes, trust signals'
status: Released
priority: High
effort: None
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-14T15:55:16.353Z'
    comment: Created ticket.
    id: a-2026-12-14t15-55-16-353z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-14T16:03:35.663Z'
  - type: activity
    user: Agent
    date: '2026-12-14T16:03:37.153Z'
    comment: >-
      Picks in (https://claude.ai/artifact/8GwAmirJw561664hZJTWPE): A on all
      five, plus Build for drops-only, snooze and kept drift. Skipped: looted
      count and smarter dock count. Building on branch prices-tab-polish.
    id: a-2026-12-14t16-03-37-153z
  - type: activity
    user: Agent
    date: '2026-12-14T16:39:45.330Z'
    comment: Updated implementation link.
    id: a-2026-12-14t16-39-45-330z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1562: item art and before/after labels, Going up/Going down
      folds and section chips, tick boxes, %/7-day line/doubt chip, catch-up
      card, Review drops mode, Tomorrow (24 h snooze), kept drift, Undo, and no
      more Big→Big rows. Works in both games, with a fake-game spec for each.
    date: '2026-12-14T16:39:46.873Z'
    completionComment: true
    id: c-2026-12-14t16-39-46-873z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-14T16:39:46.873Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-14T16:39:48.592Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:27.165Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1562'
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
Guy found the new Prices review tab (PR 1558) plain next to the old PoE 1 Apply/Keep tab. Pick page: https://claude.ai/artifact/8GwAmirJw561664hZJTWPE (5 sections). Fixing regardless: mismatched text sizes, Big → Big rows, Undo for Apply/Keep. Build in both games once picked.

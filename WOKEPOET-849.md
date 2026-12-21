---
id: WOKEPOET-849
title: 'PoE 2 fake-game specs: 9 tools + price check (tests-tools A, tests-pc B)'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - poe2
  - tests
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:08:37.440Z'
    comment: Created ticket.
    id: a-2026-12-01t09-08-37-440z
  - type: activity
    user: Agent
    date: '2026-12-01T10:21:59.799Z'
    comment: Updated implementation link.
    id: a-2026-12-01t10-21-59-799z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1342. It adds PoE 2 fake-game specs for drop counter, boss
      runs, session story, death recap, the PoE 2 loot filter, Megalomaniac,
      item lookup, new item search and the Claude link (11 tests), and PoE
      2-only price check specs for listings, bulk, mod filters, the instant card
      and the window (5 tests). Fixed tradeUrl: in PoE 2 it opened PoE 1's trade
      site, which affected new items, the item menu's Trade button and PoB 2
      gear rows. CI is green in both games.
    date: '2026-12-01T10:22:01.959Z'
    completionComment: true
    id: c-2026-12-01t10-22-01-959z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T10:22:01.959Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T10:22:16.416Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.088Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1342'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's picks on the PoE 2 gaps page (26EBYtGaTRwisoHzaSztbw): tests-tools A, tests-pc B.

- PoE 2 fake-game spec with real PoE 2 items / Client.txt lines for: drop counter, boss runs, session story, death recap, PoE 2 loot filter widget, Megalomaniac, item lookup, new item search, Claude link.
- New PoE 2-only price check specs: listings, bulk, mod filters, instant card, window.
- Fix real bugs found. Mind CI time, never raise perf budgets.

Branch poe2-tool-specs, worktree wt\poe2-tool-specs.

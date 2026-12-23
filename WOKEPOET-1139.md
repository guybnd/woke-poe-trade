---
id: WOKEPOET-1139
title: 'Bug hunt 23 Dec: whole app, everything since 13 Dec'
status: Done
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
type: bug
history:
  - type: activity
    user: Agent
    date: '2026-12-23T01:51:15.984Z'
    comment: Created ticket.
    id: a-2026-12-23t01-51-15-984z
  - type: comment
    user: Agent
    comment: >-
      Picks page for Guy (10 questions):
      https://claude.ai/artifact/73F1qA7ZzSpQzqu7eTN89r
    date: '2026-12-23T02:27:04.879Z'
    selfAttested: true
    id: c-2026-12-23t02-27-04-879z
  - type: activity
    user: Agent
    date: '2026-12-23T05:28:10.356Z'
    comment: Updated implementation link.
    id: a-2026-12-23t05-28-10-356z
  - type: comment
    user: Agent
    comment: >-
      Whole-app bug hunt shipped in three PRs:
      https://github.com/guybnd/woke-poe-trade/pull/1845 (sure bugs, both
      games), https://github.com/guybnd/woke-poe-trade/pull/1854 (installed
      1.330.46 apps searched hand-added "reduced" mods with the wrong sign on
      1845's data) and https://github.com/guybnd/woke-poe-trade/pull/1860 (Guy's
      ten picks, all A, and the leftovers). Nothing was checked in the real
      game; open points are listed in PR 1860.
    date: '2026-12-23T05:28:12.075Z'
    completionComment: true
    id: c-2026-12-23t05-28-12-075z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-23T05:28:12.076Z'
  - type: comment
    user: Agent
    comment: 'Merged as PRs 1845, 1854 and 1860.'
    date: '2026-12-23T05:29:01.382Z'
    completionComment: true
    id: c-2026-12-23t05-29-01-382z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-23T05:29:01.382Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1860'
needsAction: null
reviewState: null
---
Guy picked this on the Big tasks page (https://claude.ai/artifact/TxbQDTY7pmn886HBkoxGkH, section 1).

- Ten hunters, one per area, PoE 1 and PoE 2.
- Sure bugs fixed in one batch PR, each with a test that fails without the fix.
- Taste questions go on a pick page. Unproven items stay listed as open.
- Not touched: price check weapon/armour stats box, test setup, timeless jewel tool (other threads).

Worktree wt\bug-hunt-1223, branch bug-hunt-1223, reports in scratch\hunt-1223.

---
id: WOKEPOET-1032
title: 'Price check: shorter mod list, more room for listings'
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T13:13:32.401Z'
    comment: Created ticket.
    id: a-2026-12-16t13-13-32-401z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-16T14:10:18.911Z'
  - type: activity
    user: Agent
    date: '2026-12-16T14:19:22.475Z'
    comment: Updated implementation link.
    id: a-2026-12-16t14-19-22-475z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1635 (squash 69f2d3981d). Tooltip lines: the item's numbers
      sit on one header line with an inline range. Sockets, runes and skills are
      chips (PoE 2). A picked number or chip is a one-line row. Picked mod rows
      are one line, with the slider on hover. The tier ladder opens from the
      tier only. Only Prefixes/Suffixes headings are left. Pre/Suf caps are
      removed. The slider and kind hover cards are dropped. CI green; tested in
      PoE 1 and PoE 2.
    date: '2026-12-16T15:21:09.504Z'
    completionComment: true
    id: c-2026-12-16t15-21-09-504z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T15:21:09.504Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T15:21:11.371Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:03.932Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1635'
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Guy (2026-12-17): the price check's mod list grew noisy and "barely leaves room for the listings". Pick page with five changes (item numbers in the header only, sockets/runes as chips, one-line picked rows, only Prefixes/Suffixes headings, drop Pre ≤ / Suf ≤): https://claude.ai/artifact/KpwDTEpUG2jyg4PT3jEbpS

Builds on WOKEPOET-1028 (PR 1629). Waiting on picks.

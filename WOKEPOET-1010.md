---
id: WOKEPOET-1010
title: >-
  Price review: hold kept per league, honest kept labels, ticks that follow the
  row, Show me to Prices
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
  - prices
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-1008
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:38.906Z'
    comment: Created ticket.
    id: a-2026-12-15t07-33-38-906z
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:38.906Z'
    comment: Created as subtask of WOKEPOET-1008.
    id: a-2026-12-15t07-33-38-906z
  - type: activity
    user: Agent
    date: '2026-12-15T08:15:35.615Z'
    comment: Updated implementation link.
    id: a-2026-12-15t08-15-35-615z
  - type: comment
    user: Agent
    comment: >-
      Shipped in #1589: hold kept per league (last 4 aside, old shape reads as
      before); kept/later labels only for what review held; a Keep remembers its
      from-step; Undo only this league's answers; default ticks re-read for
      untouched rows; folded rows count in Apply; section chip resets to All;
      each price notice picks its own tab, Show me lands on Prices. 20 new tests
      (PoE 1 card + PoE 2 omen), 19 fail on master; e2e steps in
      price-review.spec.ts. Note: the loot-filter-price-review What's new line
      has no games field, so it shows in PoE 1 only.
    date: '2026-12-15T08:15:37.997Z'
    completionComment: true
    id: c-2026-12-15t08-15-37-997z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T08:15:37.997Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T08:15:38.457Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:20.885Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1589'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Switching league wipes Keeps and applies waiting drops; Show me and the moves notice open the Loot tab; ticks go stale; kept/later labels show on items not kept. Fix the hold state and the Prices tab's ticks and chips.

Findings 5, 6, 9, 10, 14, 15, 19, 22a in `E:\Git\woke\scratch\bughunt-1215\findings.md` (group A2).

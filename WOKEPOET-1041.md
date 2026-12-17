---
id: WOKEPOET-1041
title: >-
  Ctrl+Space: 8 new search lists (uniques, bases, mods, skills, passives,
  charms, quality, regex, trade from words)
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - search
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T05:18:08.573Z'
    comment: Created ticket.
    id: a-2026-12-17t05-18-08-573z
  - type: activity
    user: Agent
    date: '2026-12-17T05:18:12.055Z'
    comment: Updated implementation link.
    id: a-2026-12-17t05-18-12-055z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1652, which adds the new Ctrl+Space searches in PoE 1 and PoE 2:
      unique lists (by class, by level, chase, budget), bases, slot mods with
      source chips, skills, stat sources, trade from words, keystones and
      ascendancy notables, charms and flasks (PoE 2), quality and catalysts, and
      regex strings. It also adds 10 What's new lines with Show me samples, a
      release note, unit tests on real data from both games, and a fake-game
      spec run in both games. CI is green.
    date: '2026-12-17T05:18:25.964Z'
    completionComment: true
    id: c-2026-12-17t05-18-25-964z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T05:18:25.964Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T05:18:28.721Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:01.492Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1652'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Ctrl+Space now answers "unique crossbow", "uniques lvl 30", "chase weapons", "bow under 5 div", "crossbow bases", "ring mods", "crossbow skills", "spirit", "trade ring 70 life", "keystones", ascendancy names, "charms", "quality ring" and "regex movement speed 25", in PoE 1 and PoE 2. These are Guy's A picks from 17 Dec.

Shipped in PR https://github.com/guybnd/woke-poe-trade/pull/1652.

Later (B picks): dps compare, xp, price history, item compare.

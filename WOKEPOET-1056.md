---
id: WOKEPOET-1056
title: 'Pale Sovereign finder (PoE 2): tick tags, see every Affinity, search trade'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-17T12:36:26.317Z'
    comment: Created ticket.
    id: a-2026-12-17t12-36-26-317z
  - type: comment
    user: Agent
    comment: >-
      Picks in (17 Dec). Where: the Megalomaniac searcher becomes a Jewel
      searcher with tabs. PoE 2 gets Megalomaniac and Pale Sovereign; PoE 1 gets
      Megalomaniac and Forbidden Flame/Flesh, with the Forbidden window folded
      in. Layout: rows grouped by tag, with L/M/G boxes. Search: one per tier by
      default, Any N as an option. Gear counts: not now.
    date: '2026-12-17T13:12:37.013Z'
    id: c-2026-12-17t13-12-37-013z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-17T13:12:37.013Z'
  - type: comment
    user: Agent
    comment: >-
      Board cleanup (Guy approved 2026-12-22): shipped in the Jewel searcher
      (#1680, #1705).
    date: '2026-12-21T16:09:14.345Z'
    completionComment: true
    id: c-2026-12-21t16-09-14-345z
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-12-21T16:09:14.345Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.753Z'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** A PoE 2 tool for Pale Sovereign's Demand: tick the Affinity tags you want (Attack, Fire, Minion...), see every Affinity the jewel can roll for them, tick the ones you want and search trade. Waiting on 4 picks.

Pick page: https://claude.ai/artifact/YGhzBb9iAJo4ch83LAJNaE (where it lives, list layout, search rule, gear counts).

Data: 97 Affinities (19 Lesser, 59 Moderate, 19 Greater), names already in `renderer/public/data/poe2/en/stats.ndjson`; tags and bonus lines from poe2db (17 Dec). Model on the Watcher's Eye finder and the PoE 2 Megalomaniac searcher (`megalo/poe2`). PoE 2 only.

Open: how many equipped items unlock each bonus line is not on poe2db.

Follows WOKEPOET-1054 (price check now ticks the jewel's Affinities, PR #1675).

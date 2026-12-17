---
id: WOKEPOET-1056
title: 'Pale Sovereign finder (PoE 2): tick tags, see every Affinity, search trade'
status: Require Input
priority: Medium
effort: M
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T12:36:26.317Z'
    comment: Created ticket.
---
> **TL;DR:** A PoE 2 tool for Pale Sovereign's Demand: tick the Affinity tags you want (Attack, Fire, Minion...), see every Affinity the jewel can roll for them, tick the ones you want and search trade. Waiting on 4 picks.

Pick page: https://claude.ai/artifact/YGhzBb9iAJo4ch83LAJNaE (where it lives, list layout, search rule, gear counts).

Data: 97 Affinities (19 Lesser, 59 Moderate, 19 Greater), names already in `renderer/public/data/poe2/en/stats.ndjson`; tags and bonus lines from poe2db (17 Dec). Model on the Watcher's Eye finder and the PoE 2 Megalomaniac searcher (`megalo/poe2`). PoE 2 only.

Open: how many equipped items unlock each bonus line is not on poe2db.

Follows WOKEPOET-1054 (price check now ticks the jewel's Affinities, PR #1675).

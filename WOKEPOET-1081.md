---
id: WOKEPOET-1081
title: 'Price check: The Taming (PoE 2) keeps the previous item in the window'
status: In Progress
priority: High
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T08:53:29.400Z'
    comment: Created ticket.
    id: a-2026-12-19t08-53-29-400z
  - type: activity
    user: Agent
    date: '2026-12-19T08:53:54.332Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1716 open; unit test
      fails on master (Error: never), passes on branch. CI and review running.
    id: a-2026-12-19t08-53-54-332z
---
> **TL;DR:** Price checking The Taming in PoE 2 left the window on the previous item (name, mods, ilvl, quality), with only the base changed. A stat with only fixed-value wordings threw while building mod rows.

Guy, 2026-12-19: The Taming after The Searing Touch showed "The Searing Touch Prismatic Ring" with Solar Orb mods.

Cause: PoE 2's "Wind Skills which can be boosted by Elemental Ground Surfaces have #% chance…" stat has `value: 0` on every wording in stats.ndjson, so `translateStatWithRoll` found no wording for a rolled 31% and threw `never` inside `initUiModFilters`.

Fix: fall back to the stat's first wording. Branch fix/taming-price-check.

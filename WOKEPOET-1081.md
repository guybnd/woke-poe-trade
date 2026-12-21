---
id: WOKEPOET-1081
title: 'Price check: The Taming (PoE 2) keeps the previous item in the window'
status: Released
priority: High
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-19T09:14:26.280Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-14-26-280z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1716 (96e7cea68): a roll no fixed wording fits now uses the
      stat's first wording instead of throwing, so The Taming (PoE 2) opens its
      own price check. Proved by a unit test (PoE 1 + PoE 2) and a fake-game
      spec that fails on master with Error: never and passes on the branch.
    date: '2026-12-19T09:14:29.192Z'
    completionComment: true
    id: c-2026-12-19t09-14-29-192z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T09:14:29.192Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T09:14:41.319Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.597Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1716'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Price checking The Taming in PoE 2 left the window on the previous item (name, mods, ilvl, quality), with only the base changed. A stat with only fixed-value wordings threw while building mod rows.

Guy, 2026-12-19: The Taming after The Searing Touch showed "The Searing Touch Prismatic Ring" with Solar Orb mods.

Cause: PoE 2's "Wind Skills which can be boosted by Elemental Ground Surfaces have #% chance…" stat has `value: 0` on every wording in stats.ndjson, so `translateStatWithRoll` found no wording for a rolled 31% and threw `never` inside `initUiModFilters`.

Fix: fall back to the stat's first wording. Branch fix/taming-price-check.

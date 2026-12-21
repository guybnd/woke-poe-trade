---
id: WOKEPOET-1063
title: >-
  Loot filter (PoE 2): Precursor tablets + Unique tablets sections, always
  shown; unpriced items always show
status: Released
priority: High
effort: S
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T09:52:28.907Z'
    comment: Created ticket.
    id: a-2026-12-18t09-52-28-907z
  - type: activity
    user: Agent
    date: '2026-12-18T10:05:35.050Z'
    comment: Updated implementation link.
    id: a-2026-12-18t10-05-35-050z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1695 (merged 9f7c5639). PoE 2: Precursor tablets section
      (Fragments) and Unique tablets section (Uniques), both Always show; plain
      tablet rows skip uniques; items with no price now or last league always
      show at least Small. PoE 1 unchanged. Tests: poe2/loot-tablets-always (5),
      loot-unpriced-shows (4), PoE 2 loot folder 790/790, CI green.
    date: '2026-12-18T10:05:38.679Z'
    completionComment: true
    id: c-2026-12-18t10-05-38-679z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T10:05:38.679Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T10:05:48.502Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.768Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1695'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Tablets hid on price (0.3 ex Irradiated Tablet with Small off). Tablets and unique tablets now have their own Always show sections, and any item with no price now or last league shows at least Small.

Guy 18 Dec: "tablets should be always on on all tiers", "a sub section specifically for just tablets, and unique tablets separately too", "that section must be always on", "all of these calamity fragments etc, should also be shown, we should show if we do not know price!"

PR: https://github.com/guybnd/woke-poe-trade/pull/1695

Open: the no-price rule applies to PoE 1 too (Guy's 30 Nov rule hid unpriced items past 1c at high Strictness).

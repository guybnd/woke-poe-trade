---
id: WOKEPOET-1046
title: 'Unique tooltips missing mods (PoE 2 0.5 amulets, PoE 1 Covens)'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T06:48:29.058Z'
    comment: Created ticket.
    id: a-2026-12-17t06-48-29-058z
  - type: activity
    user: Agent
    date: '2026-12-17T06:52:32.598Z'
    comment: Updated implementation link.
    id: a-2026-12-17t06-52-32-598z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1659. PoE 2: in-game uniques without tooltip mods went from 35
      to 5, and all six 0.5 amulets now have mods (Fellflight, Bonemeld,
      Dreadroar, Hinekora's Will, Nighthowl, Reins of the Lord). PoE 1: 61
      uniques gained text, mostly Covens idols, through the new --add-only
      top-up; no existing entry changed. Both builders now keep in-game uniques
      the source drops. Coverage test added. Still open: 5 PoE 2 uniques with no
      wiki page yet; 87 PoE 1 uniques, of which 26 are idols or contracts
      poe.ninja doesn't list and 61 are old name-only entries such as Atziri's
      Reign, which need another source.
    date: '2026-12-17T07:13:55.645Z'
    completionComment: true
    id: c-2026-12-17t07-13-55-645z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T07:13:55.645Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T07:13:57.344Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:59.944Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1659'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Hovering some uniques (Fellflight, Bonemeld…) showed only the name and price, no mods. Their tooltip data was never fetched; refreshed both games' unique data and made rebuilds keep entries.

Guy, 2026-12-17: "we missing a lot of tooltip info for uniques, just going over amulets i found like 10 missing" (ninja list, Fellflight hover).

- PoE 2: 35 in-game uniques had no poe2wiki entry → 6 after refresh (wiki has no page yet: Aegis Aurora, Aerisvane's Wings, Infernoclasp, Kingsguard, The Dancing Mirage).
- PoE 1: 65 → 53 (Covens Minor Idols and contracts poe.ninja doesn't list).
- Builders keep in-game uniques from the previous file; coverage test added.

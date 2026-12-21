---
id: WOKEPOET-1061
title: >-
  Loot filter (PoE 2): search jumps go nowhere; logbooks purple with keys;
  rarity chips on currency
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T06:50:16.915Z'
    comment: Created ticket.
    id: a-2026-12-18t06-50-16-915z
  - type: activity
    user: Agent
    date: '2026-12-18T07:04:03.330Z'
    comment: Updated implementation link.
    id: a-2026-12-18t07-04-03-330z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1693 (c2d897fc7). PoE 2 search/Alt+F/price-check jumps to Loot
      rows land (lootFocus read only letters in a section id). PoE 2 logbooks:
      own orange League section "Expedition logbooks", Always on; keys fold
      renamed "Reliquary keys and sagas". Search box offers no rarity for PoE 2
      currency, keys, fragments, logbooks. Proof: loot-logbook-jump.test.ts 6/6
      (4 fail on master), PoE 1 cases unchanged; CI green. Not clicked through
      in the real app.
    date: '2026-12-18T07:04:10.443Z'
    completionComment: true
    id: c-2026-12-18t07-04-10-443z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T07:04:10.443Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T07:04:12.252Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.787Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1693'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** In PoE 2, clicking a search result on the Loot tab did nothing, the Expedition Logbook showed purple (grouped with keys), and the search offered Normal/Magic/Rare for currency, keys and logbooks. Fix all three.

Guy 2026-12-18: "does expedition logbook not have a filter category", "shows purple", "pressing on it didnt travel to where it is".

- `lootFocus` read `cat:<id>:` with `[a-z]+`; every PoE 2 id ends in 2, so every PoE 2 jump was dropped.
- PoE 2 logbooks: own League section `logbook2`, orange pentagon like PoE 1's `lgexped`, Always on. Keys fold renamed "Reliquary keys and sagas".
- item-search: PoE 2 non-gear craft categories (Currency, Omen, VaultKey, ExpeditionLogbook…) no longer count as gear.

Branch `fix/poe2-loot-jump`.

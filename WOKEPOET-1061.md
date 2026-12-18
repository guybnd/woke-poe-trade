---
id: WOKEPOET-1061
title: >-
  Loot filter (PoE 2): search jumps go nowhere; logbooks purple with keys;
  rarity chips on currency
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-18T06:50:16.915Z'
    comment: Created ticket.
---
> **TL;DR:** In PoE 2, clicking a search result on the Loot tab did nothing, the Expedition Logbook showed purple (grouped with keys), and the search offered Normal/Magic/Rare for currency, keys and logbooks. Fix all three.

Guy 2026-12-18: "does expedition logbook not have a filter category", "shows purple", "pressing on it didnt travel to where it is".

- `lootFocus` read `cat:<id>:` with `[a-z]+`; every PoE 2 id ends in 2, so every PoE 2 jump was dropped.
- PoE 2 logbooks: own League section `logbook2`, orange pentagon like PoE 1's `lgexped`, Always on. Keys fold renamed "Reliquary keys and sagas".
- item-search: PoE 2 non-gear craft categories (Currency, Omen, VaultKey, ExpeditionLogbook…) no longer count as gear.

Branch `fix/poe2-loot-jump`.

---
id: WOKEPOET-1101
title: 'Price check (PoE 2): exclude and add rune / soul core (Augment) lines'
status: In Progress
priority: Medium
effort: M
assignee: unassigned
tags:
  - price-check
  - poe2
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:40:59.498Z'
    comment: Created ticket.
    id: a-2026-12-19t14-40-59-498z
  - type: activity
    user: Agent
    date: '2026-12-19T14:53:18.860Z'
    comment: Updated implementation link.
    id: a-2026-12-19t14-53-18-860z
  - type: status_change
    from: Todo
    to: In Progress
    user: Agent
    date: '2026-12-19T14:53:20.652Z'
  - type: activity
    user: Agent
    date: '2026-12-19T14:53:24.429Z'
    comment: >-
      Pick page https://claude.ai/artifact/3C3YxBbKDqNZ5czAUKNXAd (chip A, add
      B, label A). Built on woke/pc-augment-lines, PR
      https://github.com/guybnd/woke-poe-trade/pull/1733. Unit tests 56 pass
      locally (PoE 1 + PoE 2); fake-game spec runs in CI; adversarial review
      running.
    id: a-2026-12-19t14-53-24-429z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1733'
needsAction: null
---
> **TL;DR** — In the PoE 2 price check, right-click a rune chip → "Exclude it" (Alt + Click), and "Add a mod" offers Augment lines, also found by rune name ("iron rune"). PoE 1 unchanged.

Picks (2026-12-19, https://claude.ai/artifact/3C3YxBbKDqNZ5czAUKNXAd): chip=A, add=B, label=A.

## Plan
1. **Add a mod:** new kind `augment` (trade ids `rune.stat_*`, already in stats data) in `ADD_KINDS`, PoE 2 only. Typing a rune or soul core name lists `<Rune> · <line for this gear>` with its icon (items.ndjson `augment[]` by category); picking adds an Augment row with the rune's value as min.
2. **Rune chips:** right-click opens the mod row menu with "Exclude it" (Alt + Click too). Excluded chip: red, struck through, "Not" word. Left click unchanged.
3. **Augment rows:** name the line; hover lists the runes that give it ("Given by Lesser, normal, Greater and Perfect Iron Rune").
4. Tests: unit for the search + query (Not group with `rune.stat_3523867985`), fake-game spec PoE 2 (ArmourHighValueRareItem) and PoE 1 unchanged.

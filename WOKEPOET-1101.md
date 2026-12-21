---
id: WOKEPOET-1101
title: 'Price check (PoE 2): exclude and add rune / soul core (Augment) lines'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - price-check
  - poe2
  - feature
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-19T15:46:06.226Z'
    comment: Updated implementation link.
    id: a-2026-12-19t15-46-06-226z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1733 (merged be63d91): PoE 2 rune chips get right-click
      Exclude it / Alt + Click (Not group on the rune.stat_* line), Add a mod
      has an Augment kind and finds lines by rune or soul core name with the
      rune's value as min, and hovers name the runes behind a line. PoE 1
      unchanged (no Augment kind). Unit tests + fake-game spec in both games, CI
      green.
    date: '2026-12-19T15:46:13.514Z'
    completionComment: true
    id: c-2026-12-19t15-46-13-514z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T15:46:13.515Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T15:46:15.853Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.375Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1733'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** — In the PoE 2 price check, right-click a rune chip → "Exclude it" (Alt + Click), and "Add a mod" offers Augment lines, also found by rune name ("iron rune"). PoE 1 unchanged.

Picks (2026-12-19, https://claude.ai/artifact/3C3YxBbKDqNZ5czAUKNXAd): chip=A, add=B, label=A.

## Plan
1. **Add a mod:** new kind `augment` (trade ids `rune.stat_*`, already in stats data) in `ADD_KINDS`, PoE 2 only. Typing a rune or soul core name lists `<Rune> · <line for this gear>` with its icon (items.ndjson `augment[]` by category); picking adds an Augment row with the rune's value as min.
2. **Rune chips:** right-click opens the mod row menu with "Exclude it" (Alt + Click too). Excluded chip: red, struck through, "Not" word. Left click unchanged.
3. **Augment rows:** name the line; hover lists the runes that give it ("Given by Lesser, normal, Greater and Perfect Iron Rune").
4. Tests: unit for the search + query (Not group with `rune.stat_3523867985`), fake-game spec PoE 2 (ArmourHighValueRareItem) and PoE 1 unchanged.

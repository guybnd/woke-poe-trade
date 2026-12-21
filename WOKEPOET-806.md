---
id: WOKEPOET-806
title: 'PoE 2 mod tiers, weights and essences from poe2db'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:57:39.729Z'
    comment: Created ticket.
    id: a-2026-11-30t14-57-39-729z
  - type: activity
    user: Agent
    date: '2026-11-30T15:10:24.535Z'
    comment: Updated implementation link.
    id: a-2026-11-30t15-10-24-535z
  - type: comment
    user: Agent
    comment: 'PR 1240 reviewed, CI green, merged.'
    date: '2026-11-30T16:14:59.524Z'
    completionComment: true
    id: c-2026-11-30t16-14-59-524z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T16:14:59.524Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1240. Added data/poe2/mod-tiers.json (63 kinds of gear: tiers,
      levels, spawn weights, essence and desecrated mods), a rerunnable cached
      poe2db scraper (npm run poe2-mod-tiers), and a PoE 2-only loader
      (src/assets/data/poe2/mod-tiers.ts). 52 of 54 fixture tiers match. Still
      open: the crossbow "of the Drought" tier differs from an older fixture.
      Not wired into the price check UI yet.
    completionComment: true
    date: '2026-11-30T16:15:40.979Z'
    id: c-2026-11-30t16-15-40-979z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T16:17:05.022Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.913Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1240'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
swimlane: null
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Rerunnable, cached, rate-limited poe2db scraper (renderer/scripts/build-poe2-mod-tiers.mjs, `npm run poe2-mod-tiers`) writing renderer/public/data/poe2/mod-tiers.json: every prefix/suffix per kind of gear with tier, level, spawn weight; essence and desecrated mods. PoE 2-only loader in src/assets/data/poe2/mod-tiers.ts (kindOf, find, chance, essences). For tier labels and craft hints in PoE 2 price check. Branch poe2-mod-tiers.

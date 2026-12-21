---
id: WOKEPOET-1103
title: 'Loot filter (PoE 2): Chase uniques = Mythic list, not a price test'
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
    date: '2026-12-19T14:44:38.478Z'
    comment: Created ticket.
    id: a-2026-12-19t14-44-38-478z
  - type: activity
    user: Agent
    date: '2026-12-19T14:45:07.156Z'
    comment: Changed effort to S.
    id: a-2026-12-19t14-45-07-156z
  - type: activity
    user: Agent
    date: '2026-12-19T14:57:44.372Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1734 open; local checks
      pass, waiting on CI. Pick page:
      https://claude.ai/artifact/N6fTAajYSEEn34YyZrFHYv
    id: a-2026-12-19t14-57-44-372z
  - type: activity
    user: Agent
    date: '2026-12-19T15:25:46.136Z'
    comment: Updated implementation link.
    id: a-2026-12-19t15-25-46-136z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1734: PoE 2 Chase uniques are Guy's 14 Mythic picks
      (mythic2.ts), by name, priced or not; Rite of Passage's Golden Charm is a
      chase base. PoE 1 unchanged. Open: Mjölner marked Not though GGG calls it
      Mythic.
    date: '2026-12-19T15:25:50.028Z'
    completionComment: true
    id: c-2026-12-19t15-25-50-028z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T15:25:50.028Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T15:25:53.882Z'
  - type: comment
    user: Agent
    comment: >-
      Guy 2026-12-20: Mjölner stays out of the PoE 2 chase list. Shipped list
      unchanged.
    date: '2026-12-20T02:01:11.980Z'
    selfAttested: true
    id: c-2026-12-20t02-01-11-980z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.162Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1734'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2's Chase uniques showed only Irongrasp: the price test (10× the base's median, 2+ uniques) could never pick Headhunter or Mageblood. Now a chase is a unique on Guy's Mythic list, priced or not.

Guy 2026-12-19: "chase unique should be anything that can be t0, not based on price". PoE 2's top drop tier is Mythic; GGG publishes no list. Guy picked 14 from the game's top UniqueGoldPrices group on the pick page https://claude.ai/artifact/N6fTAajYSEEn34YyZrFHYv (Headhunter, Mageblood, Astramentis, Defiance of Destiny, Berek's Grip/Pass/Respite, Cadiro's Gambit, Marohi Erqi, Lioneye's Glare, The Hammer of Faith, Lavianga's Spirits, The Fallen Formation, Rite of Passage).

Open: Mjölner marked Not although GGG's devblog calls it Mythic (asked Guy).

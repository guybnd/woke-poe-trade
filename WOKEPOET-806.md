---
id: WOKEPOET-806
title: 'PoE 2 mod tiers, weights and essences from poe2db'
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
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
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1240'
---
Rerunnable, cached, rate-limited poe2db scraper (renderer/scripts/build-poe2-mod-tiers.mjs, `npm run poe2-mod-tiers`) writing renderer/public/data/poe2/mod-tiers.json: every prefix/suffix per kind of gear with tier, level, spawn weight; essence and desecrated mods. PoE 2-only loader in src/assets/data/poe2/mod-tiers.ts (kindOf, find, chance, essences). For tier labels and craft hints in PoE 2 price check. Branch poe2-mod-tiers.

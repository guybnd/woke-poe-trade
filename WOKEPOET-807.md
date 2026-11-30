---
id: WOKEPOET-807
title: 'PoE 2 wiki data: uniques, gems, currency text, bosses by area (poe2wiki)'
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
    date: '2026-11-30T14:57:44.205Z'
    comment: Created ticket.
---
Cached, rate-limited script `renderer/scripts/build-poe2-wiki-data.mjs` (`npm run poe2-wiki-data`) reads poe2wiki.net's Cargo API + boss pages into `data/poe2/uniques.json`, `item-text.json` (Ctrl+Space pack: gems, currency/omens/runes/soul cores) and `bosses.json` (boss → area ids, area id → bosses). Loaders in `src/assets/data/poe2/wiki.ts`, PoE 2 only. Branch poe2-wiki.

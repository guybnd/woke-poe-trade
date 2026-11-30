---
id: WOKEPOET-771
title: 'Loot: game-art icon on every section row'
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T03:04:23.423Z'
    comment: Created ticket.
    id: a-2026-11-30t03-04-23-423z
  - type: activity
    user: Agent
    date: '2026-11-30T03:04:35.730Z'
    comment: >-
      Pick page posted to Guy in the project thread:
      https://claude.ai/artifact/HLSbLeRLNAgDcUvfaEhfNF — waiting for picks +
      "build".
    id: a-2026-11-30t03-04-35-730z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-30T03:18:43.453Z'
  - type: activity
    user: Agent
    date: '2026-11-30T03:18:43.877Z'
    comment: Updated implementation link.
    id: a-2026-11-30t03-18-43-877z
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1184'
---
Section rows on the Loot pages (and Gear › Special gear) are missing icons or show plain base art. Cause: CurrencyTab section header looks art up as namespace ITEM only, so card, gem and unique-map arts are blank; Gold, Viscera and Enshrouded have no art in data. Levelling headings have none.

Pick page for Guy: https://claude.ai/artifact/HLSbLeRLNAgDcUvfaEhfNF (db `picks`). Build only after Guy says build. Branch loot-section-icons (wt\loot-section-icons).

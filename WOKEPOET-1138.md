---
id: WOKEPOET-1138
title: >-
  Timeless jewel seed finder: pick a jewel, a socket and stats, get the best
  seeds, search trade
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - feature
  - poe2
createdBy: Agent
updatedBy: Agent
type: feature
history:
  - type: activity
    user: Agent
    date: '2026-12-23T01:50:59.440Z'
    comment: Created ticket.
    id: a-2026-12-23t01-50-59-440z
  - type: comment
    user: Agent
    comment: >-
      Mockups waiting for Guy's picks:
      https://claude.ai/artifact/M7L5WZ1PgZQifVys8n6Erd
    date: '2026-12-23T01:56:44.197Z'
    selfAttested: true
    id: c-2026-12-23t01-56-44-197z
  - type: comment
    user: Agent
    comment: >-
      PR 1843 is merged (Timeless tab:
      https://github.com/guybnd/woke-poe-trade/pull/1843). Still open: PR 1856,
      game icons in its lists, on stats and passives
      (https://github.com/guybnd/woke-poe-trade/pull/1856). The ticket moves to
      Done when that merges.
    date: '2026-12-23T04:50:15.299Z'
    selfAttested: true
    id: c-2026-12-23t04-50-15-299z
  - type: activity
    user: Agent
    date: '2026-12-23T04:50:15.924Z'
    comment: Updated implementation link.
    id: a-2026-12-23t04-50-15-924z
  - type: comment
    user: Agent
    comment: >-
      Also open: Zorath's jewel (Reclaimed Malevolence), which Guy marked Fix on
      the Delivered page. Branch zorath-jewel, in review. The ticket moves to
      Done when that and PR 1856 are merged.
    date: '2026-12-23T04:51:55.286Z'
    selfAttested: true
    id: c-2026-12-23t04-51-55-286z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1843'
---
Guy picked this on the Big tasks page (section 4). A tool of its own like Path of Building's: jewel + socket + wanted stats -> ranked seeds -> trade searches. Seed tables are read from the Path of Building install (main/src/woke/pob-timeless.ts). Mocks first. Loads only when opened (perf budgets nearly full). PoE 2 (Heroic Tragedy, Undying Hate): results must be calculated from the seed; unproven, check against real jewels before offering it.

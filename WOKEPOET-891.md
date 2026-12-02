---
id: WOKEPOET-891
title: 'Tooltip, bestiary and map-bonus data from game tables'
status: Todo
priority: None
effort: L
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: Event Horizon
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:50.228Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-50-228z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:50.228Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-50-228z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-02T16:28:49.211Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-02t16-28-49-211z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-02T16:28:49.211Z'
  - type: activity
    user: Agent
    date: '2026-12-02T16:28:50.662Z'
    comment: >-
      Gems done: PR 1392 merged (tips/gems.json from game files).
      Bases/items/tattoos: PR 1394 open
      (https://github.com/guybnd/woke-poe-trade/pull/1394), drops RePoE
      base_items, PoB tattoos and the poedb hand list. Left: essences, pantheon,
      vestigial, corpses, base-extras, bestiary, map bonuses.
    id: a-2026-12-02t16-28-50-662z
  - type: activity
    user: Agent
    date: '2026-12-02T16:54:03.648Z'
    comment: >-
      PR 1394 merged (https://github.com/guybnd/woke-poe-trade/pull/1394): item,
      currency, card, tattoo and base tooltips from game files. Next batch on
      branch own-essence (essences, base extras, pantheon, corpses, Blood Altar
      recipes, map bonuses), under review. Vestigial blocked: unique mods are
      not in the client files (892 spike result).
    id: a-2026-12-02t16-54-03-648z
  - type: activity
    user: Event Horizon
    date: '2026-12-02T16:58:54.158Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-02t16-58-54-158z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-02T16:58:54.161Z'
needsAction: null
---
Owner: thread "Audit licences and plan dropping the fork".

Goal of the epic: prove feature-complete PoE 1 systems run on our own game-file extraction, no third party.

Build tooltip data from game tables: bases, base-extras, gems, items text, essences, pantheon, vestigial, corpses. Also bestiary recipes and map-bonuses (hidden map mod stats).

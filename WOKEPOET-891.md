---
id: WOKEPOET-891
title: 'Tooltip, bestiary and map-bonus data from game tables'
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-02T19:26:31.981Z'
    comment: Updated implementation link.
    id: a-2026-12-02t19-26-31-981z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1397 (merged, 59c3f4c): essences, base extras, pantheon,
      corpses, Blood Altar recipes and map bonuses now come from the game files.
      With PRs 1392/1394, all of this ticket is done except Vestigial, which
      can't be: unique mods aren't in the client files (892 spike).
    date: '2026-12-02T19:26:36.140Z'
    completionComment: true
    id: c-2026-12-02t19-26-36-140z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-02T19:26:36.140Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T19:26:38.067Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.508Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1397'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Owner: thread "Audit licences and plan dropping the fork".

Goal of the epic: prove feature-complete PoE 1 systems run on our own game-file extraction, no third party.

Build tooltip data from game tables: bases, base-extras, gems, items text, essences, pantheon, vestigial, corpses. Also bestiary recipes and map-bonuses (hidden map mod stats).

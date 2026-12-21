---
id: WOKEPOET-889
title: 'Own PoE 1 stat wording parser, RePoE out of tier and craft data'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:46.232Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-46-232z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:46.232Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-46-232z
  - type: status_change
    from: Todo
    to: In Progress
    user: Agent
    date: '2026-12-02T12:45:58.556Z'
  - type: activity
    user: Agent
    date: '2026-12-02T13:02:00.938Z'
    comment: Updated implementation link.
    id: a-2026-12-02t13-02-00-938z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1386 (merged 11bdc25): our own stat description parser +
      game table joins replace RePoE for PoE 1 mod tiers, affix tiers (weekly
      workflow ran green on CI reading the game files), implicit sources, bench
      and gem colours. Mod tiers byte-identical to a RePoE build; 56,469 app
      tier checks unchanged. Fixed '!0' conditions (Bleed mods) and the eldritch
      type names on the way. Open: Blade Trap transfigured gems back in the
      Divine Font list per the game files; unconfirmed in game.
    date: '2026-12-02T13:02:03.271Z'
    completionComment: true
    id: c-2026-12-02t13-02-03-271z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-02T13:02:03.271Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T13:02:03.795Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.606Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1386'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Owner: thread "Audit licences and plan dropping the fork".

Goal of the epic: prove feature-complete PoE 1 systems run on our own game-file extraction, no third party.

Extend our stat wording parser (scripts/game-data/stat-descriptions.mjs already parses PoE 2) to PoE 1, so RePoE drops out of mod-tiers, affix-tiers, implicit-sources, gem-colors and craft-data.

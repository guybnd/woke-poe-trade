---
id: WOKEPOET-822
title: 'PoE 2 price check: searches crash / missing rows / exalt prices'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T19:56:46.359Z'
    comment: Created ticket.
    id: a-2026-11-30t19-56-46-359z
  - type: comment
    user: Agent
    comment: >-
      All five PRs are merged (1224, 1225, 1226, 1227, 1242). The picks on
      https://claude.ai/artifact/EVoLSGNYgDZdBabE7Rgw5g are still pending;
      option A of each is built.
    date: '2026-11-30T19:56:54.433Z'
    completionComment: true
    id: c-2026-11-30t19-56-54-433z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T19:56:54.433Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PRs 1224, 1225, 1226, 1227, 1242 (PoE 2 waystone/Mageblood crash,
      thin doubt, pseudo rows, exalt prices, skill-level options). Picks pending
      on https://claude.ai/artifact/EVoLSGNYgDZdBabE7Rgw5g (A built).
    completionComment: true
    date: '2026-11-30T19:56:58.907Z'
    id: c-2026-11-30t19-56-58-907z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T19:56:59.998Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.679Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1224'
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
PoE 2 price check fixes from Guy's live reports (2026-11-30).

- PR 1224: waystones + Mageblood crashed createPresets (window kept last item); waystone props on map_filters; option stats one line per wording.
- PR 1225: no false Thin market doubt on PoE 2 poe.ninja prices.
- PR 1226: no pseudo stats in PoE 2 (Spell/Fire Damage rows vanished).
- PR 1227: exalt rate line + stack in exalts on the instant card.
- PR 1242: skill-level options search choice + min level.

Pick page (exalt layout, waystone ticks; A built): https://claude.ai/artifact/EVoLSGNYgDZdBabE7Rgw5g

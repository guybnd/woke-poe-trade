---
id: WOKEPOET-793
title: >-
  Step panel on/off everywhere, Gold steps can be turned off, popups close on
  alt-tab
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T13:33:44.219Z'
    comment: Created ticket.
    id: a-2026-11-30t13-33-44-219z
  - type: comment
    user: Agent
    comment: >-
      Merged as 090632c: on/off switch first in every step popover, Gold ruler
      eyes + offBy.gold, caption removed, close-on-hide for teleported popups.
      PR 1218 (e975216) fixed master's font-floor test.
    completionComment: true
    date: '2026-11-30T13:33:50.068Z'
    id: c-2026-11-30t13-33-50-068z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T13:33:51.675Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1219'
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
---
Guy 2026-11-30 ("why cant i turn this off"; popover left over the game after alt-tab). PR https://github.com/guybnd/woke-poe-trade/pull/1219. Font-floor master fix: PR 1218.

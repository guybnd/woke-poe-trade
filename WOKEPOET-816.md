---
id: WOKEPOET-816
title: 'PoE 2 Claude link: per-game tool list and wording (brief 22)'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T17:48:04.980Z'
    comment: Created ticket.
    id: a-2026-11-30t17-48-04-980z
  - type: activity
    user: Agent
    date: '2026-11-30T18:05:28.170Z'
    comment: Updated implementation link.
    id: a-2026-11-30t18-05-28-170z
  - type: comment
    user: Agent
    comment: >-
      PR 1266 merged (233f91f). Claude link in PoE 2: own tool list and wording,
      PoE 2 league, per-game price checks, suggestions and settings, trade2
      links.
    date: '2026-11-30T18:48:06.161Z'
    completionComment: true
    id: c-2026-11-30t18-48-06-161z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T18:48:06.161Z'
  - type: comment
    user: Agent
    comment: >-
      Claude link in PoE 2: own tool list (8 tools) and wording via
      poe2/tools.ts, PoE 2 league, PoE 2-marked price checks and suggestions,
      PoE 2 settings only, trade2 links. Follow-ups: add prices once PoE 2
      Market lands (brief 17) and saved_searches once PoE 2 Trade searches lands
      (PR 1245) to POE2_TOOLS; new PoE 2 woke windows go in POE2_WIDGETS.
    completionComment: true
    date: '2026-11-30T18:48:15.971Z'
    id: c-2026-11-30t18-48-15-971z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T18:48:17.649Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.804Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1266'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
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
Claude link in PoE 2: its own tool list (main/src/woke/claude-link/poe2/tools.ts, import() only in PoE 2) and wording. Status, last item, PoE 2 price checks, trade search on trade2, settings of PoE 2 tools, suggestions per game. Left out until their PoE 2 data lands: prices (Market, brief 17), saved_searches (Trade searches, PR 1245), stash/net worth, PoB/character, atlas, filter changes. Worktree wt\claude-link-poe2, branch poe2-claude-link.

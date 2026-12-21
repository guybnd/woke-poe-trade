---
id: WOKEPOET-841
title: 'Net worth Per hour card numbers don''t add up (Today, + Hideout, + Inflation)'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - net-worth
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T03:40:13.889Z'
    comment: Created ticket.
    id: a-2026-12-01t03-40-13-889z
  - type: comment
    user: Agent
    comment: 'PR 1321 merged (061ef01a). Open: inflation measured in chaos shown in div.'
    date: '2026-12-01T03:49:17.821Z'
    completionComment: true
    id: c-2026-12-01t03-49-17-821z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T03:49:17.822Z'
  - type: comment
    user: Agent
    comment: >-
      Per hour reads Client.txt back to the first read's start; inflation
      prorated over known time; Played/Net hovers + incl. inflation line. Open:
      chaos-based inflation shown in div.
    completionComment: true
    date: '2026-12-01T03:49:24.727Z'
    id: c-2026-12-01t03-49-24-727z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T03:49:37.157Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.275Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1321'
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
Guy's screenshot 2026-12-01: Played 44m vs bar Maps 20m + Hideout 32m, Net +199 not explained by Sold/Stash, +272/h.

Found with his real data (CDP): Client.txt was read only from the windows' start - 2h (22:00). The first read today began 21:22 last night, so (a) its whole overnight price move (~156 div) counted in full on today, (b) hideout time 00:00-02:00 counted as closed. Fixed: read back to that read's start; prorate inflation over the known part. Played/Net hovers say what they add up from; Net shows "incl. X inflation". Branch session-card-sums.

Open: inflation is measured in chaos and shown in divines, so a divine price rise counts as inflation even when you hold divines.

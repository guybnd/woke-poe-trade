---
id: WOKEPOET-1083
title: 'Loot filter: gold''s Small step can''t be turned on at Very strict'
status: Done
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T09:32:48.298Z'
    comment: Created ticket.
    id: a-2026-12-19t09-32-48-298z
  - type: activity
    user: Agent
    date: '2026-12-19T09:39:52.885Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-39-52-885z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1720: gold's Small switch on the Gold ruler turns Small back
      on at Very strict and up (saved as goldSmall), off goes back to
      Strictness. Unit test (PoE 1 + PoE 2) fails 4/4 on master, passes on
      branch; fake-game click test green on CI.
    date: '2026-12-19T09:40:08.327Z'
    completionComment: true
    id: c-2026-12-19t09-40-08-327z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T09:40:08.327Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T09:40:09.832Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1720'
needsAction: null
reviewState: null
---
> **TL;DR:** From Very strict up, Strictness squeezes gold's Small out and its switch on the Gold ruler did nothing. Fixed in PR 1720: the switch turns Small on again (saved), off goes back to Strictness.

Guy 2026-12-19: "check why i cant press on small on gold to enable it".

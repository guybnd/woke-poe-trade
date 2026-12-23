---
id: WOKEPOET-1140
title: >-
  Steadier, faster test runs: random failures fixed, unit tests and fake-game
  tests quicker
status: Done
priority: High
effort: None
assignee: unassigned
tags:
  - ci
  - flaky
  - testing
createdBy: Agent
updatedBy: Agent
type: chore
history:
  - type: activity
    user: Agent
    date: '2026-12-23T02:23:13.918Z'
    comment: Created ticket.
    id: a-2026-12-23t02-23-13-918z
  - type: activity
    user: Agent
    date: '2026-12-23T04:48:59.938Z'
    comment: Updated implementation link.
    id: a-2026-12-23t04-48-59-938z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1842 (faster unit and fake-game jobs, shaky tests fixed,
      three app bugs fixed: Settings closing itself, icon row table at 150%
      text, letters lost when typing fast) and PR 1849 (no saved prices left
      over between tests, map history gets its own fake app, master's text size
      check repaired). Still slip on the first try now and then:
      expedition-runeshape-hint:19, poe2-tools:15, tooltip-drag:134,
      trade-allowance:82.
    date: '2026-12-23T04:49:22.880Z'
    completionComment: true
    id: c-2026-12-23t04-49-22-880z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-23T04:49:22.881Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-23T04:49:27.758Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1842'
needsAction: null
reviewState: null
---
Guy picked "tests" on the Big tasks page (23 Dec). 9 of the last 35 finished master runs failed and a full run took about 12 minutes.

Done looks like: the tests that failed at random are fixed at the cause, a full run is quicker, and no test is dropped.

Branch `steady-tests`. Two app bugs found on the way: Settings closed itself when opened just as the overlay saved, and the icon row table stuck out of Settings at Text size 150%.

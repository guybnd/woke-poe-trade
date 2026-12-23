---
id: WOKEPOET-1140
title: >-
  Steadier, faster test runs: random failures fixed, unit tests and fake-game
  tests quicker
status: In Progress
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
---
Guy picked "tests" on the Big tasks page (23 Dec). 9 of the last 35 finished master runs failed and a full run took about 12 minutes.

Done looks like: the tests that failed at random are fixed at the cause, a full run is quicker, and no test is dropped.

Branch `steady-tests`. Two app bugs found on the way: Settings closed itself when opened just as the overlay saved, and the icon row table stuck out of Settings at Text size 150%.

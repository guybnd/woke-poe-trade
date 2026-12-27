---
id: WOKEPOET-1145
title: >-
  Map mods: saved search list jumps as you click it, and four tests that need a
  second try
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - map-mods
  - flaky
  - testing
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-23T04:50:22.457Z'
    comment: Created ticket.
    id: a-2026-12-23t04-50-22-457z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.608Z'
    comment: >-
      Board check 28 Dec 2026. Won't do: the jumping list and the four tests are
      the old app's pages, which are no longer worked on. Map mods is a native
      window now.
    completionComment: true
    id: c-2026-12-27t23-08-25-608z
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.611Z'
needsAction: null
---
Left over from WOKEPOET-1140. The Save box's saved search list in Map mods moves about 80 px as it is clicked on a slow machine. Tests: expedition-runeshape-hint:19, poe2-tools:15, tooltip-drag:134, trade-allowance:82.

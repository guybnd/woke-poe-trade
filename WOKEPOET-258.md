---
id: WOKEPOET-258
title: 'Flips: outline Catalysts and Runegrafts in stash tabs'
status: Done
priority: Low
effort: S
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-13T01:55:49.800Z'
    comment: Created ticket.
    id: a-2026-11-13t01-55-49-800z
  - type: activity
    user: Agent
    date: '2026-11-13T01:55:58.107Z'
    comment: Linked under WOKEPOET-110.
    id: a-2026-11-13t01-55-58-107z
  - type: comment
    user: Agent
    comment: 'Guy 2026-11-13: build now.'
    date: '2026-11-13T03:02:40.048Z'
    selfAttested: true
    id: c-2026-11-13t03-02-40-048z
  - type: status_change
    from: Backlog
    to: Todo
    user: Agent
    date: '2026-11-13T03:02:41.834Z'
  - type: comment
    user: Agent
    comment: >-
      Need two screenshots before I can build this: the Currency stash tab
      opened on its Catalysts section, and wherever Runegrafts sit in your
      stash. Full-screen 2560x1440 captures, stash panel at its usual top-left
      spot, mouse off the tab, ideally with a few slots filled and a few empty.
      The reader places every slot from a real picture of the tab (same as
      Scarab, Delirium, Delve, Essence and Blight), so it can't be done from
      item data alone.
    date: '2026-11-13T03:12:35.809Z'
    id: c-2026-11-13t03-12-35-809z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-11-13T03:12:35.809Z'
    comment: >-
      Need two screenshots before I can build this: the Currency stash tab
      opened on its Catalysts section, and wherever Runegrafts sit in your
      stash. Full-screen 2560x1440 captures, stash panel at its usual top-left
      spot, mouse off the tab, ideally with a few slots filled and a few empty.
      The reader places every slot from a real picture of the tab (same as
      Scarab, Delirium, Delve, Essence and Blight), so it can't be done from
      item data alone.
  - type: activity
    user: Agent
    date: '2026-12-21T16:06:21.830Z'
    comment: >-
      Asked the user: Will you send screenshots of your Catalyst and Runegraft
      stash tabs for the Flips outlines?
    id: a-2026-12-21t16-06-21-830z
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:05.508Z'
    comment: >-
      Asked the user: Will you send screenshots of your Catalyst and Runegraft
      stash tabs for the Flips outlines?
    id: a-2026-12-21t16-07-05-508z
  - type: activity
    user: User
    date: '2026-12-21T16:07:23.417Z'
    comment: >-
      Answered "Will you send screenshots of your Catalyst and Runegraft stash
      tabs for the Flips outlines?": Backlog
    id: a-2026-12-21t16-07-23-417z
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:29.514Z'
    comment: >-
      No longer waiting on the user: Guy: Backlog until there are stash
      screenshots.
    id: a-2026-12-21t16-07-29-514z
  - type: comment
    user: Agent
    comment: >-
      Guy 2026-12-22: Backlog until the Catalyst/Runegraft stash screenshots are
      available.
    date: '2026-12-21T16:08:15.340Z'
    id: c-2026-12-21t16-08-15-340z
  - type: status_change
    from: Todo
    to: Backlog
    user: Agent
    date: '2026-12-21T16:08:15.340Z'
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.178Z'
    comment: >-
      Board check 28 Dec 2026. No longer wanted: Flips stopped drawing outlines
      over the stash (PR 1936, one of your cuts of 24 Dec).
    completionComment: true
    id: c-2026-12-27t23-08-25-178z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.179Z'
parentId: WOKEPOET-110
needsAction: null
swimlane: null
promptReraised: 'require-input:Todo'
prompt: null
promptAnswer:
  ask: >-
    Will you send screenshots of your Catalyst and Runegraft stash tabs for the
    Flips outlines?
  choice: Backlog
  at: '2026-12-21T16:07:23.417Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-258 ("Will you send screenshots of
    your Catalyst and Runegraft stash tabs for the Flips outlines?"): Backlog.
    Act on it.
---
Follow-up from WOKEPOET-110 (closed 2026-11-13). Flips stash outlines already read Scarab, Delirium, Delve, Essence and Blight tabs, with stack totals (#198, #204, #205, #207, #215). Catalysts and Runegrafts are not mapped yet.

Do: slot table and tab marker for the Catalyst tab and wherever Runegrafts sit, priced with each family's flip method (catalysts: vendor or Harvest). Reader design: main/src/woke/stash-read.ts; slot generator testing/tools/make-stash-slots.py. Needs real screenshots of those tabs from Guy.

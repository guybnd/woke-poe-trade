---
id: WOKEPOET-892
title: 'Spike: unique item text from game files'
status: Done
priority: None
effort: S
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:51.620Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-51-620z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:51.620Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-51-620z
  - type: activity
    user: Agent
    date: '2026-12-02T19:26:38.757Z'
    comment: Updated implementation link.
    id: a-2026-12-02t19-26-38-757z
  - type: comment
    user: Agent
    comment: >-
      Spike result: unique item mods are not in the client files. Words and
      UniqueStashLayout only name the uniques, and KeywordPopupItemReference has
      no mods either; the unique list lives server side. Unique text and
      Vestigial stay on their current source. Recorded in PR 1397's notes.
    date: '2026-12-02T19:26:52.716Z'
    completionComment: true
    id: c-2026-12-02t19-26-52-716z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-02T19:26:52.716Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T19:26:54.462Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1397'
needsAction: null
reviewState: null
---
Owner: thread "Audit licences and plan dropping the fork".

Spike: can unique item text (mods, flavour) be built from the game files instead of an outside source? Report what's there and what's missing.

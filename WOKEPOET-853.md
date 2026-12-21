---
id: WOKEPOET-853
title: >-
  PoE 2: own loot filter in shadow mode (NeverSink stays live, log
  disagreements)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:24:20.639Z'
    comment: Created ticket.
    id: a-2026-12-01t09-24-20-639z
  - type: activity
    user: Agent
    date: '2026-12-01T09:26:26.167Z'
    comment: >-
      Pick page: https://claude.ai/artifact/Co6gTpZy2kR4xJy1rGwSLd (choice/<id>:
      drops, differs, review, switch, start, edits). Building all-A meanwhile on
      branch poe2-filter-shadow (wt\poe2-shadow).
    id: a-2026-12-01t09-26-26-167z
  - type: activity
    user: Agent
    date: '2026-12-01T10:03:33.075Z'
    comment: Updated implementation link.
    id: a-2026-12-01t10-03-33-075z
  - type: comment
    user: Agent
    comment: >-
      PR 1341 merged: own PoE 2 filter in shadow beside NeverSink (Shadow page,
      sweep, live log from price check + Alt+F, price check chip, locked Switch
      checklist), AlwaysShow matcher fix. Picks on
      https://claude.ai/artifact/Co6gTpZy2kR4xJy1rGwSLd still pending (all A
      built).
    date: '2026-12-01T10:29:54.056Z'
    completionComment: true
    id: c-2026-12-01t10-29-54-056z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T10:29:54.057Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T10:30:01.269Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.087Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1341'
needsAction: null
reviewState: null
subtasks:
  - WOKEPOET-872
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Our own PoE 2 filter built from the PoE 1 engine, run in shadow beside NeverSink 2. Every item the app sees is judged by both; disagreements logged for Guy to review. In-game filter unchanged until Guy says switch. PoE 1 filter untouched.

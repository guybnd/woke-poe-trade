---
id: WOKEPOET-893
title: Loot filter round-trip tests + proof-before-merge rule
status: Done
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
  - tests
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:55:53.276Z'
    comment: Created ticket.
    id: a-2026-12-02t12-55-53-276z
  - type: activity
    user: Agent
    date: '2026-12-02T13:05:38.313Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1387 open, local checks
      pass, review done; CI running. Proof rule added to E:\Git\woke\CLAUDE.md.
    id: a-2026-12-02t13-05-38-313z
  - type: activity
    user: Agent
    date: '2026-12-02T13:11:03.227Z'
    comment: Updated implementation link.
    id: a-2026-12-02t13-11-03-227z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1387: round-trip tests on all NeverSink PoE 1 + PoE 2 filters
      with real items from both games, seeded random line check, and a quoting
      fix it found. Proof-before-merge rule added to E:\Git\woke\CLAUDE.md.
    date: '2026-12-02T13:11:06.277Z'
    completionComment: true
    id: c-2026-12-02t13-11-06-277z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-02T13:11:06.277Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T13:11:08.782Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1387'
needsAction: null
reviewState: null
---
Parse → serialize → parse property tests on real NeverSink PoE 1 + PoE 2 filters (every strictness), real item copies from both games matching the same rule after a rewrite, seeded random rule-line check. Plus the "show proof before merge" rule in E:\Git\woke\CLAUDE.md. Branch lf-roundtrip.

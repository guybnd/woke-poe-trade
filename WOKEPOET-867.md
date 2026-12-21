---
id: WOKEPOET-867
title: 'PoE 2 loot filter: league start mode + sticky steps'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T14:06:08.307Z'
    comment: Created ticket.
    id: a-2026-12-01t14-06-08-307z
  - type: comment
    user: Agent
    comment: 'Pick page (all A built): https://claude.ai/artifact/Hkbx3mf3DTeaJrDhzzH5ER'
    date: '2026-12-01T14:08:43.008Z'
    selfAttested: true
    id: c-2026-12-01t14-08-43-008z
  - type: activity
    user: Agent
    date: '2026-12-01T14:38:30.649Z'
    comment: Updated implementation link.
    id: a-2026-12-01t14-38-30-649z
  - type: comment
    user: Agent
    comment: >-
      PR 1356 merged: PoE 2 league start mode (date table, Semi-strict cap,
      currency/fragments/runes shown, chip) + sticky steps on our own PoE 2
      filter. Pick page all-A built, picks pending.
    date: '2026-12-01T14:38:34.858Z'
    completionComment: true
    id: c-2026-12-01t14-38-34-858z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T14:38:34.858Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T14:38:38.158Z'
  - type: comment
    user: Agent
    comment: >-
      Guy's picks (2026-12-02): cap C (no Strictness cap), shows A, dates A,
      sticky A, chip A. Cap C built in PR 1376.
    date: '2026-12-02T01:15:15.244Z'
    selfAttested: true
    id: c-2026-12-02t01-15-15-244z
  - type: comment
    user: Agent
    comment: >-
      PR 1376 merged: no Strictness cap in PoE 2 league start (pick 1C). All
      picks built.
    date: '2026-12-02T01:24:05.418Z'
    selfAttested: true
    id: c-2026-12-02t01-24-05-418z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.684Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1356'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Port PoE 1's league start mode (PR 1344) and sticky steps (PR 1343) to the PoE 2 loot filter for 1.0 (Dec 11). Branch poe2-lf-start, worktree wt\poe2-lf-start.

- League start: PoE 2 has no league start date in any API (trade2 leagues, GGG leagues, poe.ninja index-state), so a table in poe2/league-start2.ts (Forbidden Rites = 2026-12-11 21:00 UTC, hour unconfirmed). NeverSink 2 read no stricter than Semi-strict; its hidden currency/fragment/rune steps shown; chip in editor + dock; settled from our own daily price record.
- Sticky steps: NeverSink 2 holds no prices, so only our own PoE 2 filter (shadow mode) gets them (shadow/step-hold2.ts).

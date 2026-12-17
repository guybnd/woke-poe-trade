---
id: WOKEPOET-949
title: 'PoE 2 parity audit: what else is half done (1.0)'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-11T14:31:27.584Z'
    comment: Created ticket.
    id: a-2026-12-11t14-31-27-584z
  - type: activity
    user: Agent
    date: '2026-12-11T14:52:12.890Z'
    comment: >-
      Audit done: 68 gaps (scratch/poe2-parity/bug-list.md). ~30 sure fixes
      being built on poe2-parity-audit. Pick page (17 questions):
      https://claude.ai/artifact/UEZU74MRLf25vEaAT2U5jd
    id: a-2026-12-11t14-52-12-890z
  - type: activity
    user: Agent
    date: '2026-12-11T16:10:45.980Z'
    comment: Updated implementation link.
    id: a-2026-12-11t16-10-45-980z
  - type: activity
    user: Agent
    date: '2026-12-11T16:10:53.808Z'
    comment: >-
      Batch fixes merged in PR 1465 (b5c4c42f58). Pick builds done on branches
      p2-base-tips, p2-last-league, p2-session-league, p2-stash-listed,
      p2-regex-poe2re, p2-altf-card (stage 3 in progress); p2-lf-ranks and
      p2-item-art still building. Next: rebase each, review, PRs, Delivered
      page.
    id: a-2026-12-11t16-10-53-808z
  - type: activity
    user: Agent
    date: '2026-12-11T18:05:21.827Z'
    comment: Updated implementation link.
    id: a-2026-12-11t18-05-21-827z
  - type: comment
    user: Agent
    comment: >-
      Shipped: the batch of sure-bug fixes (PR 1465), then the picks: last
      league (1467), loot filter ranks and the safety net (1468), item art
      (1469), session, league and bosses (1470), stash Listed (1471), base
      tooltips and 1.0 augments (1472), regex library and poe2.re (1473), Alt+F
      card and NeverSink auto-update (1476). Plus a startup JS trim (1474).
    date: '2026-12-11T18:05:24.686Z'
    completionComment: true
    id: c-2026-12-11t18-05-24-686z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-11T18:05:24.686Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-11T18:05:26.168Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:12.828Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1465'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (12 Dec, after PoE 2 1.0): "what else is half assed?" Audit every PoE 2 feature for shallow/missing parity vs PoE 1 and in-game info. Excludes PoB import, gem tooltips, weapon sets (Audit PoB import thread). Sure fixes in one batch PR, design questions on a pick page, recommended options built overnight. Worktree wt\poe2-parity, branch poe2-parity-audit.

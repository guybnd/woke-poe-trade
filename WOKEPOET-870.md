---
id: WOKEPOET-870
title: 'Loot filter tuning switch: Standard default (NeverSink parity) vs Woke tuned'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T16:36:46.862Z'
    comment: Created ticket.
    id: a-2026-12-01t16-36-46-862z
  - type: activity
    user: Agent
    date: '2026-12-01T16:38:57.519Z'
    comment: Updated title.
    id: a-2026-12-01t16-38-57-519z
  - type: activity
    user: Agent
    date: '2026-12-01T18:41:33.741Z'
    comment: Updated implementation link.
    id: a-2026-12-01t18-41-33-741z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1372: Standard / Woke tuned switch on the Loot tab's All
      loot line; Standard calibrated to NeverSink 8.21.2 (6,687 vs Woke 7,957
      item-levels apart on 5,173 items) with Woke's price floors; per-setting
      page for Guy https://claude.ai/artifact/CdALSJSfyD5PsL26wFX4Kt (picks
      pending).
    date: '2026-12-01T18:41:35.588Z'
    completionComment: true
    id: c-2026-12-01t18-41-35-588z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T18:41:35.588Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T18:41:36.103Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.730Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1372'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's picks 2026-12-02 (https://claude.ai/artifact/F9BhdcbuM23ikaFa7Rk8xU): one switch beside Strictness; default as close to NeverSink 8.21.2 as possible square by square; new players get the default. Calibrate the default's numbers on the strictness corpus (wider item set), then a per-setting comparison page for Guy to decide how Woke tuned adjusts. Branch filter-tuning.

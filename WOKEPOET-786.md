---
id: WOKEPOET-786
title: 'Runs: held 3.30 maps aren''t priced or matched to the stash key'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T11:23:34.527Z'
    comment: Created ticket.
    id: a-2026-11-30t11-23-34-527z
  - type: comment
    user: Agent
    comment: >-
      PR 1209 merged (24e23d6e8c): held 3.30 maps keyed and priced like the
      stash (boss from mods), sales matched by kept mods. Review fix in, CI
      green.
    date: '2026-11-30T11:40:47.979Z'
    completionComment: true
    id: c-2026-11-30t11-40-47-979z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T11:40:47.979Z'
  - type: activity
    user: Agent
    date: '2026-12-01T16:37:04.420Z'
    comment: Updated implementation link.
    id: a-2026-12-01t16-37-04-420z
  - type: comment
    user: Agent
    comment: >-
      Board cleanup: PR 1209 merged (held 3.30 maps keyed and priced like the
      stash).
    date: '2026-12-01T16:37:07.070Z'
    completionComment: true
    id: c-2026-12-01t16-37-07-070z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T16:37:07.070Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.938Z'
needsAction: null
reviewState: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1209'
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Follow-up from PR 1207's review. The run hotkey parses "Map (Tier 16)" as base "Map" + tier 16, so it found no poe.ninja price (not held) and would key R:Map|T16, never the stash's R:<Boss> Map (Tier 16). Fix in stashLike + faustus isHeld (saleMods). Worktree wt\hold-boss-map, branch fix/hold-boss-map.

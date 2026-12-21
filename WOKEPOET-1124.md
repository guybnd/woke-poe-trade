---
id: WOKEPOET-1124
title: 'PoE 2 Rare jewels: list desecrated and Liquid Emotion mods'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T02:21:02.307Z'
    comment: Created ticket.
    id: a-2026-12-20t02-21-02-307z
  - type: activity
    user: Agent
    date: '2026-12-20T02:21:06.910Z'
    comment: Updated implementation link.
    id: a-2026-12-20t02-21-06-910z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1755: Rare jewels (PoE 2) lists desecrated mods and Liquid
      Emotion instilled mods as their own rows, searched by desecrated./crafted.
      ids; PoE 1 unchanged. Tests on the player's real Ruby, fail on master,
      pass on branch.
    date: '2026-12-20T02:21:08.360Z'
    completionComment: true
    id: c-2026-12-20t02-21-08-360z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T02:21:08.360Z'
  - type: comment
    user: Agent
    comment: Merged.
    date: '2026-12-20T02:21:08.999Z'
    completionComment: true
    id: c-2026-12-20t02-21-08-999z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T02:21:08.999Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.160Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1755'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** A player couldn't pick "increased Effect of Suffixes" (Delirium instilled) or "% increased Strength" (desecrated) in the PoE 2 Rare jewels tab. Both kinds are now rows, searched as crafted / desecrated ids.

PR: https://github.com/guybnd/woke-poe-trade/pull/1755
Open: Diamond-only emotion and desecrated mods aren't listed (columns are Ruby/Emerald/Sapphire).

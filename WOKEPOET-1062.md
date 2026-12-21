---
id: WOKEPOET-1062
title: >-
  Loot filter: chancing bases on their own page, a tick per base, no
  Runemastered/Runeforged
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T09:51:04.684Z'
    comment: Created ticket.
    id: a-2026-12-18t09-51-04-684z
  - type: activity
    user: Agent
    date: '2026-12-18T10:16:58.461Z'
    comment: Updated implementation link.
    id: a-2026-12-18t10-16-58-461z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1696: Chancing bases is now its own page on the Loot rail,
      with a tick per base (untick one at the line, or tick one under it).
      Runemastered and Runeforged bases are left out. Works in PoE 1 and PoE 2,
      and CI is green.
    date: '2026-12-18T10:17:02.785Z'
    completionComment: true
    id: c-2026-12-18t10-17-02-785z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T10:17:02.785Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T10:17:05.122Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.748Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1696'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Chancing bases move off the Uniques page to their own "Chancing bases" row on the Loot rail. Each base gets a tick (untick one at the line, tick one under it). Runemastered and Runeforged bases are left out. PoE 1 and PoE 2.

Guy 2026-12-18 on the chancing list (WOKEPOET-1045 follow-up): "this should allow to turn individually on off, and shouldn't have runeforged stuff, and should be its own separate category altogether".

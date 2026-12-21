---
id: WOKEPOET-1130
title: 'Craft: tidier mod rows and Delirium list spacing'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T06:45:39.142Z'
    comment: Created ticket.
    id: a-2026-12-20t06-45-39-142z
  - type: activity
    user: Agent
    date: '2026-12-20T06:54:09.076Z'
    comment: >-
      Pick page now has 3 sections (mod rows, Delirium list, normal jewels +
      other lists): https://claude.ai/artifact/PBB9UmabAsbu9vPR9ErCRq
    id: a-2026-12-20t06-54-09-076z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-20T07:15:31.157Z'
  - type: activity
    user: Agent
    date: '2026-12-20T07:46:33.380Z'
    comment: Updated implementation link.
    id: a-2026-12-20t07-46-33-380z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1771 (picks B/C/A): tier/odds columns hide or hug per list,
      radius Notable/Small tag, Delirium grouped by side. Tests PoE 1 + PoE 2.
    date: '2026-12-20T07:46:34.579Z'
    completionComment: true
    id: c-2026-12-20t07-46-34-579z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T07:46:34.579Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T07:46:35.071Z'
  - type: activity
    user: Agent
    date: '2026-12-20T08:10:21.642Z'
    comment: >-
      Follow-up from the Delivered page picks merged in PR 1773: a resize bar
      between the left side and the lists, the tier column sized to its labels,
      and the Delirium grade moved under the name.
    id: a-2026-12-20t08-10-21-642z
  - type: activity
    user: Agent
    date: '2026-12-20T11:28:40.576Z'
    comment: >-
      Bug fix merged in PR 1774: right after Craft opens from its key, the
      number keys go to Craft, not to type-to-search.
    id: a-2026-12-20t11-28-40-576z
  - type: activity
    user: Agent
    date: '2026-12-20T13:35:07.025Z'
    comment: >-
      Bug fix merged in PR 1778: the Craft essence list now splits rows by side.
      Perfect Command, Battle and Ruin in PoE 2 sit under the side they really
      add to.
    id: a-2026-12-20t13-35-07-025z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.935Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1771'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Craft window on PoE 2 jewels: mod rows waste space (lone T1 column, "–" odds, repeated radius wording) and the Delirium list puts mods far from names with a faint P/S mark. Pick page out: https://claude.ai/artifact/PBB9UmabAsbu9vPR9ErCRq

Files: renderer/src/web/woke/craft/CraftWindow.vue (.row), craft/poe2/CraftEmotions.vue.

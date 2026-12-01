---
id: WOKEPOET-864
title: >-
  PoE 2 loot filter: Gear, Weights, Charms, Preview, Style editor, Always on
  pages
status: In Progress
priority: Medium
effort: XL
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: claude-code@guy-pc
history:
  - type: activity
    user: Agent
    date: '2026-12-01T13:44:19.083Z'
    comment: Created ticket.
    id: a-2026-12-01t13-44-19-083z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T13:44:20.694Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t13-44-20-694z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T13:44:20.694Z'
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-01T13:44:20.694Z'
  expiresAt: '2026-12-01T14:14:20.694Z'
---
Overnight project (pick page VKhLvZkvJZ9LaFaumQh6Y6, choice/lf-editor, recommended A built while Guy sleeps).

Port PoE 1's loot editor pages to the PoE 2 editor (loot-filter/poe2): Gear (rare/normal gear ranks), Weights (score ruler + test drops), Charms (PoE 2 flasks/charms), Preview, Style editor, Always on page. Reuse shared PoE 1 components; non-poe2 code only `import type` from poe2/. Base filter stays NeverSink 2 (own-filter switch untouched). Fake-game spec with game: 'poe2' per page; PoE 1 editor unchanged.

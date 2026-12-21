---
id: WOKEPOET-864
title: >-
  PoE 2 loot filter: Gear, Weights, Charms, Preview, Style editor, Always on
  pages
status: Released
priority: Medium
effort: XL
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Event Horizon
    date: '2026-12-01T14:16:17.814Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t14-16-17-814z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T14:16:34.472Z'
  - type: activity
    user: Agent
    date: '2026-12-01T14:37:33.609Z'
    comment: >-
      PR 1/3 merged: https://github.com/guybnd/woke-poe-trade/pull/1357 (Preview
      page, Style page, step Style editor). PR 2 (Charms + Always on) in
      testing, PR 3 (Gear + Weights) next.
    id: a-2026-12-01t14-37-33-609z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T14:37:39.612Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t14-37-39-612z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T14:37:39.612Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-01T15:08:50.071Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t15-08-50-071z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T15:08:50.138Z'
  - type: activity
    user: Agent
    date: '2026-12-01T15:20:57.582Z'
    comment: Updated implementation link.
    id: a-2026-12-01t15-20-57-582z
  - type: comment
    user: Agent
    comment: >-
      Shipped in three merged PRs: #1357 (Preview page, Style page, step Style
      editor), #1362 (Charms page, Always on page), #1364 (Gear ranks page,
      Weights page, off by default). Plus #1359 (master fix: What's new spot for
      the league start line). PoE 2 only; NeverSink 2 stays the base. Weights
      default points/line are a guess for Guy to confirm.
    date: '2026-12-01T15:20:59.160Z'
    completionComment: true
    id: c-2026-12-01t15-20-59-160z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T15:20:59.160Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T15:20:59.788Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.940Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1364'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Overnight project (pick page VKhLvZkvJZ9LaFaumQh6Y6, choice/lf-editor, recommended A built while Guy sleeps).

Port PoE 1's loot editor pages to the PoE 2 editor (loot-filter/poe2): Gear (rare/normal gear ranks), Weights (score ruler + test drops), Charms (PoE 2 flasks/charms), Preview, Style editor, Always on page. Reuse shared PoE 1 components; non-poe2 code only `import type` from poe2/. Base filter stays NeverSink 2 (own-filter switch untouched). Fake-game spec with game: 'poe2' per page; PoE 1 editor unchanged.

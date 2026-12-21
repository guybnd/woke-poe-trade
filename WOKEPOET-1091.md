---
id: WOKEPOET-1091
title: >-
  Price check polish: wait strip, steady loading, one count, stack rows, divine
  chip, banners
status: Released
priority: Medium
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:00:41.343Z'
    comment: Created ticket.
    id: a-2026-12-19t14-00-41-343z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T14:00:51.665Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t14-00-51-665z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T14:00:51.665Z'
  - type: activity
    user: Agent
    date: '2026-12-19T14:33:11.751Z'
    comment: >-
      PR open: https://github.com/guybnd/woke-poe-trade/pull/1728. The review
      fixes and CI fixes are pushed: same-item restore, "last search" marker,
      count chip as wide as Search so the online popover no longer opens over
      the rows, text-scale and scope map fixed. Waiting on CI.
    id: a-2026-12-19t14-33-11-751z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T15:48:38.787Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t15-48-38-787z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T15:48:38.792Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T15:56:47.496Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t15-56-47-496z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T15:56:47.496Z'
  - type: activity
    user: Agent
    date: '2026-12-19T16:06:14.615Z'
    comment: Updated implementation link.
    id: a-2026-12-19t16-06-14-615z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1728 (squash 44f27db65), all six of Guy's A picks, PoE 1 and
      PoE 2:

      - trade-site wait strip that keeps the listings undimmed and searches
      again by itself;

      - steady loading skeletons;

      - one shown/found count chip;

      - game-look stack rows;

      - the same divine chip in both games;

      - WBanner messages with Try again.


      Also fixed along the way:

      - Craft packs right of the league crest;

      - the count chip is as wide as Search, so the online popover can't open
      over the rows;

      - the fake-game harness no longer waits 15 s on a navigation-cut poe.ninja
      download.


      Pin-a-trade-search is WOKEPOET-1092, waiting in Require Input.
    date: '2026-12-19T16:06:20.778Z'
    completionComment: true
    id: c-2026-12-19t16-06-20-778z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T16:06:20.778Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T16:06:22.470Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.374Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1728'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's six picks (all A) from the Price check polish pick page in one PR, in PoE 1 and PoE 2.

Pick page: https://claude.ai/artifact/DCYybHqdGf4wctiSB5v9ff

1. Trade site limit: listings stay (NOT dimmed, Guy: "I may still want to interact with them"); a "Trade site wait" strip with a draining bar counts down and searches again at 0. The grey "Rate limiting" tab goes (policy numbers into the allowance card).
2. Loading holds its final size: PriceTrend card, PricePrediction, UnidentifiedResolver note.
3. One "shown / found" count chip in the listings toolbar; the foot line only for why rows are hidden or old.
4. StackValue / DustValue as game-look rows with coins in the user's unit.
5. Divine rate chip same in both games: "1 div = N" in the user's unit, hover ladder, right-click unit menu; PoE 2 click-flip goes.
6. Game-look banners for BackgroundInfo messages and the Related items error (with Try again); one offline/AFK colour pair.

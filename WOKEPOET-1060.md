---
id: WOKEPOET-1060
title: 'Loot filter: PoE 2 step prices in exalts; calmer unique Big'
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
    date: '2026-12-18T06:07:30.413Z'
    comment: Created ticket.
    id: a-2026-12-18t06-07-30-413z
  - type: comment
    user: Agent
    comment: >-
      Big's look is changed in wt\poe2-step-prices (light brown on deep brown).
      Two things to settle before going further:

      1. Step prices: my "9x too cheap" was wrong. A PoE 2 chaos is about 1/24
      div, but PoE 1's chaos is about 1/200 div. Measured against a divine, PoE
      2's 1/3/10/60 ex is close to PoE 1's 1/3/10/60c. The Coming Calamity is
      0.072 div = 16 ex on poe.ninja (4,673 listings), so it's priced right.
      Should Big start higher in PoE 2 anyway (say 25 ex), or should the ladder
      stay?

      2. Big's sound: every class plays game sound 1 on Big. PoE 2's sound bank
      isn't on this PC, so I can't hear which sound is the Tink-like one. Which
      should Big play: Decent's sound 3, or sound 1 at a lower volume?
    date: '2026-12-18T06:08:53.003Z'
    id: c-2026-12-18t06-08-53-003z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-18T06:08:53.003Z'
    comment: >-
      Big's look is changed in wt\poe2-step-prices (light brown on deep brown).
      Two things to settle before going further:

      1. Step prices: my "9x too cheap" was wrong. A PoE 2 chaos is about 1/24
      div, but PoE 1's chaos is about 1/200 div. Measured against a divine, PoE
      2's 1/3/10/60 ex is close to PoE 1's 1/3/10/60c. The Coming Calamity is
      0.072 div = 16 ex on poe.ninja (4,673 listings), so it's priced right.
      Should Big start higher in PoE 2 anyway (say 25 ex), or should the ladder
      stay?

      2. Big's sound: every class plays game sound 1 on Big. PoE 2's sound bank
      isn't on this PC, so I can't hear which sound is the Tink-like one. Which
      should Big play: Decent's sound 3, or sound 1 at a lower volume?
  - type: comment
    user: Agent
    comment: 'Guy: PoE 2 Big starts at 25 ex from Strict up, 50 ex from Uber.'
    date: '2026-12-18T06:27:34.496Z'
    id: c-2026-12-18t06-27-34-496z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-18T06:27:34.496Z'
    comment: 'Guy: PoE 2 Big starts at 25 ex from Strict up, 50 ex from Uber.'
  - type: activity
    user: Agent
    date: '2026-12-18T06:42:20.237Z'
    comment: Updated implementation link.
    id: a-2026-12-18t06-42-20-237z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1692: PoE 2 Big starts at 25 ex from Strict and 50 ex from
      Uber strict (main and section rulers). Unique Big is now light brown on
      deep brown in both games. Still open: Big's sound (game sound 1).
    date: '2026-12-18T06:42:26.110Z'
    completionComment: true
    id: c-2026-12-18t06-42-26-110z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T06:42:26.110Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T06:42:28.095Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up shipped: https://github.com/guybnd/woke-poe-trade/pull/1694. Big
      now plays game sound 3 instead of 1, for both currency and gear, in PoE 1
      and PoE 2. Tink keeps sound 6. Tested in filter-big-sound.test.ts: 2/2
      pass, and both fail against master's code.
    date: '2026-12-18T08:18:53.049Z'
    selfAttested: true
    id: c-2026-12-18t08-18-53-049z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.787Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1692'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2 used PoE 1's chaos step prices (1/3/10/60) as exalts, so ~2c uniques showed Big. And unique Big (brown on white) looked and sounded too much like Tink.

- PoE 2 default step ladder in exalts, saved PoE 2 settings moved once.
- Filter rule window prices follow the chaos/ex pick.
- Unique Big: calmer look (light text on deep brown) and a softer sound.

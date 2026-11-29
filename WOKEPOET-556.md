---
id: WOKEPOET-556
title: Mercenary Warrant support ladder
status: Backlog
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-24T07:24:57.568Z'
    comment: Created ticket.
    id: a-2026-11-24t07-24-57-568z
  - type: activity
    user: Agent
    date: '2026-11-24T07:25:04.600Z'
    comment: Updated implementation link.
    id: a-2026-11-24t07-25-04-600z
  - type: activity
    user: Agent
    date: '2026-11-24T12:16:35.209Z'
    comment: >-
      Archived the auto-made duplicate PR-864; this ticket is the one for PR 864
      (open as of 2026-11-24 12:16Z).
    id: a-2026-11-24t12-16-35-209z
  - type: comment
    user: Agent
    comment: >-
      PR 864 merged (93b37f5). The in-map merc panel reader is still waiting on
      Guy's screenshot (not part of this PR).
    date: '2026-11-24T12:33:13.537Z'
    completionComment: true
    id: c-2026-11-24t12-33-13-537z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-24T12:33:13.537Z'
  - type: comment
    user: Agent
    comment: >-
      Merged at 93b37f5; dev build reloaded. In-map merc panel reader still
      waits on Guy's screenshot.
    completionComment: true
    date: '2026-11-24T12:33:16.853Z'
    id: c-2026-11-24t12-33-16-853z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-24T12:33:17.404Z'
  - type: status_change
    from: Done
    to: In Progress
    user: Agent
    date: '2026-11-24T12:37:48.374Z'
  - type: comment
    user: Agent
    comment: >-
      Reopened: PR 864 (merged as 93b37f5) is being reverted at Guy's call. Link
      the revert PR here when it's up.
    date: '2026-11-24T12:37:52.288Z'
    selfAttested: true
    pin: true
    id: c-2026-11-24t12-37-52-288z
  - type: comment
    user: Agent
    comment: >-
      Ladder removed in PR 878
      (https://github.com/guybnd/woke-poe-trade/pull/878, merged 452e444); the
      gem tooltips stay. Ticket stays In Progress.
    date: '2026-11-24T12:47:39.512Z'
    selfAttested: true
    pin: true
    id: c-2026-11-24t12-47-39-512z
  - type: comment
    user: Agent
    comment: >-
      Merc in-map reader (parked by Guy 2026-11-30). Goal: one key press with a
      merc's panel open prices its warrant before you duel. Panel: build name,
      level and the six skill names are text (OCR works). Supports are icons
      only, with tier as a Roman numeral. Each skill has 6–11 possible supports
      (stats.ndjson mercenary.supports). The trade API names supports and tiers
      but has no support icons (E:\Git\woke\scratch-merc\warrant-fetch.json).
      Options: A) extract support icons from game files once and ship them
      (recommended, ~1 day, redo when a league adds supports); B) self-learning
      icon crops labelled on later Ctrl+C (weak at first); C) skills only
      (quick, misses what drives value); D) drop it. Considerations: one press
      only, no stepping through supports; most warrants ~5c, so value is in
      specific combos; no searches without a key press; lazy-load for the
      startup JS budget. Done so far: support ladder #864 built, then removed in
      #878 (any single support +0 against a 5c floor); merc skill rows got the
      gem tooltip. Mockups: https://claude.ai/artifact/A6ajETUWPTs94s154TKhSX
    date: '2026-11-29T14:46:08.613Z'
    selfAttested: true
    summary: >-
      Merc in-map reader parked by Guy 2026-11-30; options A (ship support
      icons, recommended) / B / C / D; mockups linked.
    pin: true
    id: c-2026-11-29t14-46-08-613z
  - type: status_change
    from: In Progress
    to: Backlog
    user: Agent
    date: '2026-11-29T14:46:09.129Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/864'
needsAction: null
baselineCommit: a717ec34993c84c76511c3a3c34d120fd5288bb7
swimlane: null
diffSummary:
  - file: renderer/src/web/woke/pob-builds/BuildDetail.vue
    additions: 4
    deletions: 4
  - file: renderer/src/web/woke/pob-builds/build-model.ts
    additions: 14
    deletions: 0
  - file: renderer/test/woke/pob-builds.test.ts
    additions: 39
    deletions: 1
---
The price check ranks a Mercenary Warrant's supports by what buyers pay: a live search plus a local ledger. PR: https://github.com/guybnd/woke-poe-trade/pull/864

The in-map reader is still waiting on a merc panel screenshot from Guy.

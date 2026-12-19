---
id: WOKEPOET-1095
title: >-
  Net worth polish: PoE 2 window tabs, reading states, icon footers, help-card
  hovers, Per hour tidy, Share in Total
status: Todo
priority: Medium
effort: L
assignee: unassigned
tags:
  - net-worth
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:17:55.116Z'
    comment: Created ticket.
    id: a-2026-12-19t14-17-55-116z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T14:17:57.962Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t14-17-57-962z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T14:17:57.962Z'
  - type: comment
    user: Agent
    comment: >-
      Stat strip (pick "strip" A): you said to use it "for the hover context
      icon that's always on screen", not the window. Which icon is that? I'm
      taking it to be the Net worth icon on the dock (its hover card: total,
      today, per hour, sold today, At Faustus/Priced, run as labelled cells). If
      you meant something else (for example the Net worth widget pinned on
      screen), say which. Everything else is being built meanwhile.
    date: '2026-12-19T14:18:33.546Z'
    id: c-2026-12-19t14-18-33-546z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T14:18:33.546Z'
    comment: >-
      Stat strip (pick "strip" A): you said to use it "for the hover context
      icon that's always on screen", not the window. Which icon is that? I'm
      taking it to be the Net worth icon on the dock (its hover card: total,
      today, per hour, sold today, At Faustus/Priced, run as labelled cells). If
      you meant something else (for example the Net worth widget pinned on
      screen), say which. Everything else is being built meanwhile.
  - type: activity
    user: Event Horizon
    date: '2026-12-19T15:00:38.522Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t15-00-38-522z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T15:00:39.059Z'
  - type: comment
    user: Agent
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1736 was closed without a
      comment at 15:24 while the merge ran. Reopened and green. Merge, or say
      why it was closed. (Also still open: which always-on icon gets the stat
      strip; it's on the Net worth dock icon's hover card for now.)
    date: '2026-12-19T15:28:09.191Z'
    selfAttested: true
    pin: true
    id: c-2026-12-19t15-28-09-191z
  - type: comment
    user: Agent
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1736 was closed without a
      comment at 15:24 while the merge ran. Reopened and green (9bb7f4f80, all
      checks pass, Proof in the body). Merge, or say why it was closed. Also
      open: which always-on icon gets the stat strip? It's on the Net worth dock
      icon's hover card for now.
    date: '2026-12-19T15:37:35.212Z'
    id: c-2026-12-19t15-37-35-212z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T15:37:35.212Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1736 was closed without a
      comment at 15:24 while the merge ran. Reopened and green (9bb7f4f80, all
      checks pass, Proof in the body). Merge, or say why it was closed. Also
      open: which always-on icon gets the stat strip? It's on the Net worth dock
      icon's hover card for now.
needsAction: null
swimlane: require-input
---
> **TL;DR:** Build Guy's Net worth polish picks (all A) in both games: PoE 2's views as window tabs, empty/reading states with buttons and progress, footers as icon cues, game-look help cards instead of OS tooltips, a tidier Per hour box, and Share folded into Total (rows stay one line). The stat strip for the always-on Net worth icon's hover card waits on which icon Guy meant.

Pick page: https://claude.ai/artifact/RZsTsaDcR1QpQSGKbSNPpJ

- poe2tabs A: PoE 2 Stash/Listed/Sales -> WTabs, PoE 1 names and order (Holdings, Sales, Listed); Sync now stays in the title bar.
- states A: empty states carry their button; first read shows progress; re-read shows a thin bar under the summary. Same in Sales, Listed and PoE 2 sync.
- footers A: icon cues + freshness dot; hint sentences into hovers; all tabs, both games.
- hovers A: themed help card instead of title= across Net worth.
- perhour A: Play/Loot behind one chip with a menu; legend inside the time bar; basket as two arrows with the sentence in hover.
- table A: Share as a hairline bar under Total inside the row's height (never a taller row); 24h coloured from 2%.
- strip A: on the dock icon's hover card, not the window. Open question: which icon.

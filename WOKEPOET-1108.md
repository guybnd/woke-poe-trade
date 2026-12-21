---
id: WOKEPOET-1108
title: 'Market & trade tools polish (round 2 picks, all A)'
status: Released
priority: Medium
effort: XL
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:02:34.367Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-34-367z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:55.599Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t17-02-55-599z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:55.599Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-19T17:33:39.796Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t17-33-39-796z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T17:33:46.347Z'
  - type: activity
    user: Agent
    date: '2026-12-19T18:09:39.302Z'
    comment: Updated implementation link.
    id: a-2026-12-19t18-09-39-302z
  - type: comment
    user: Agent
    comment: >-
      PR #1745 has all 26 picks built (all A) and is not merged. Perf is the
      only red check: All JS is 7143.8 KB against the 7100 budget. That is
      master's 7104.8 plus about 39 KB from this PR. Startup JS is 1740 KB of
      1850.


      Green: unit tests, lint, types and e2e shards 1–4, in PoE 1 and PoE 2. The
      ## Proof section is in the PR body.


      The question for Guy is on WOKEPOET-1113: raise All JS to 7200 KB? Once
      it's raised, this PR merges as it is. No picks were trimmed.
      https://github.com/guybnd/woke-poe-trade/pull/1745
    date: '2026-12-19T18:36:05.349Z'
    id: c-2026-12-19t18-36-05-349z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T18:36:05.349Z'
    comment: >-
      PR #1745 has all 26 picks built (all A) and is not merged. Perf is the
      only red check: All JS is 7143.8 KB against the 7100 budget. That is
      master's 7104.8 plus about 39 KB from this PR. Startup JS is 1740 KB of
      1850.


      Green: unit tests, lint, types and e2e shards 1–4, in PoE 1 and PoE 2. The
      ## Proof section is in the PR body.


      The question for Guy is on WOKEPOET-1113: raise All JS to 7200 KB? Once
      it's raised, this PR merges as it is. No picks were trimmed.
      https://github.com/guybnd/woke-poe-trade/pull/1745
  - type: comment
    user: Agent
    comment: >-
      After the All JS raise (7500), #1745 is green on everything except perf's
      DOM nodes: 10744 against a budget of 10678. Master's own polish merges
      (#1742, #1743) took about 67 of the headroom, and this PR adds about 88.
      It is held unmerged; Guy's decision is on WOKEPOET-1122.
      https://github.com/guybnd/woke-poe-trade/pull/1745
    date: '2026-12-20T02:04:48.187Z'
    selfAttested: true
    id: c-2026-12-20t02-04-48-187z
  - type: activity
    user: Agent
    date: '2026-12-20T03:14:45.298Z'
    comment: Updated implementation link.
    id: a-2026-12-20t03-14-45-298z
  - type: comment
    user: Agent
    comment: >-
      Merged #1745 (f19f0ef8f). All 26 of Guy's round-2 picks for Market,
      Trades, Trade searches, Flips, Stacked decks and the Trade allowance card
      are in, for PoE 1 and PoE 2. That covers:

      - one Market search, with alert lines and a one-row footer

      - trade step paths and status chips

      - league chips, item art and a game-look Save box in Trade searches

      - the Flips recipe strip, warning chips and supply bars

      - the deck stat strip and luck gauge, and the allowance ring

      - empty states with their fix button, and footer age dots


      It also fixes a Watchlist bug: Delete in the alert box used to unwatch the
      item. CI was green on the final merge with master, under the new 7500 KB
      JS and 10900 DOM node budgets.
    date: '2026-12-20T03:14:48.227Z'
    completionComment: true
    id: c-2026-12-20t03-14-48-227z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-20T03:14:48.227Z'
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-20T03:14:48.227Z'
  - type: comment
    user: Agent
    comment: 'Merged in #1745: https://github.com/guybnd/woke-poe-trade/pull/1745'
    date: '2026-12-20T03:14:52.384Z'
    completionComment: true
    id: c-2026-12-20t03-14-52-384z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T03:14:52.384Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.100Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1745'
swimlane: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's 26 round-2 polish picks (all A, 2026-12-19) for Market, Trades, Trade searches, Flips, Stacked decks and the Trade allowance card, in PoE 1 and PoE 2, as one PR.

Pick page: https://claude.ai/artifact/S3CZ7u8ucFYj8CoH7bWygg

- Market: one search/width + "Also in" chips; alert chips + sparkline lines; right-click stats into item tip; one footer; Map legend.
- Trades: steps path + reply chips; Log strip + day heads + art; glyph hints; status icon chip.
- Trade searches: league chip; live card; game-look Save box; row art.
- Flips: recipe strip; amber warning chips; supply bars; odds strip; PoE 2 no lone tab + Sell for icons/gap bar; footer.
- Stacked decks: stat strip; note chips; luck gauge; past art + bars.
- Trade allowance: ring + advice chip.
- Cross: empty states with art + button; themed tips.

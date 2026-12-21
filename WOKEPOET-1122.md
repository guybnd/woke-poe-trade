---
id: WOKEPOET-1122
title: 'Perf: DOM nodes budget (10678) after the polish passes'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - perf
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T02:04:43.804Z'
    comment: Created ticket.
    id: a-2026-12-20t02-04-43-804z
  - type: comment
    user: Agent
    comment: 'Raised to 10900 in #1760'
    date: '2026-12-20T03:03:14.532Z'
    completionComment: true
    id: c-2026-12-20t03-03-14-532z
  - type: status_change
    from: Require Input
    to: Done
    user: Agent
    date: '2026-12-20T03:03:14.532Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.101Z'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** The polish passes added DOM nodes to tool windows that are hidden at startup. PR #1745 (Market and trade polish) now measures 10744 DOM nodes against a budget of 10678. Every other check on it is green. Proposal: raise `memory.nodes` to about **10900**.

## Numbers (CI perf scene: every tool mounted but hidden)
- **Master at 2b04b7f:** 10589.
- **Merged since:**
  - League mechanics #1742: Soul cores +14, Wickerman +1, Essence scan −1.
  - Levelling #1743: Lab +8, Challenges +16.
  - Together that is about +67, so master is now about 10656. The master runs that would confirm it were cancelled by later pushes.
- **PR #1745 on top:** 10744, which is about +88. By window:
  - Market +11
  - Trades +14
  - Flips +7
  - Trade searches +7
  - Stacked decks +6

  The rest are text and comment nodes in the same windows. They come from Guy's picks: empty states with art and a fix button, footer key and mouse cues, price-age dots, and stat strips.
- **Already trimmed:** 4 nodes. Each empty-state hover moved onto WEmpty itself, and footer cues lost their wrapper span. Before master moved, the PR measured 10677 (1 under budget).

## Why not trim
Getting 66 nodes back would mean taking out picked features, such as the empty-state buttons or footer cues. Rendering hidden windows lazily would also save it, but that is a global change to Widget mounting and needs its own ticket.

## Question for Guy
Raise `memory.nodes` to about 10900 (`testing/perf/budgets.json`; the perf README says DOM nodes grow with features and the budget is refreshed when the growth is intended)? Or have hidden tool windows render lazily instead?

#1745 is held unmerged until you decide. It is green on unit tests, lint, types and all four e2e shards, and All JS is 7192.8 KB of 7500.

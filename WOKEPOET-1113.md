---
id: WOKEPOET-1113
title: 'Perf: All JS budget over 7100 after the polish passes'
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
    date: '2026-12-19T18:13:03.534Z'
    comment: Created ticket.
    id: a-2026-12-19t18-13-03-534z
  - type: comment
    user: Agent
    comment: >-
      PR #1744 (jewel tools polish, WOKEPOET-1107) adds about +16 KB of All JS:
      CI measured 7121 KB on the branch against 7104.8 KB on master (budget
      7100). Startup JS is not affected: 1735 KB, budget 1850. Most of the extra
      comes from five new shared components (JewelFoot, JewelLoad, JewelTagChip,
      SavedMenu, BuildStrip), all inside the lazy Jewel searcher chunk. Perf is
      the only failing check; the e2e shards (1 to 4) are green. The PR is held,
      not merged, until Guy decides on the budget.
    date: '2026-12-19T18:16:35.954Z'
    selfAttested: true
    id: c-2026-12-19t18-16-35-954z
  - type: comment
    user: Agent
    comment: >-
      PR #1742 (League mechanics tools polish, WOKEPOET-1105): All JS 7110.5 KB
      on CI vs master's 7104.8 KB, so the PR adds about 5.7 KB. Startup JS is
      1734.8 KB, within its 1850 budget. Every other check is green apart from
      master's font-floor failure from #1741. Not merged; waiting on Guy's
      budget decision. https://github.com/guybnd/woke-poe-trade/pull/1742
    date: '2026-12-19T18:22:25.070Z'
    selfAttested: true
    id: c-2026-12-19t18-22-25-070z
  - type: comment
    user: Agent
    comment: >-
      PR #1745 (Market and trade tools polish, WOKEPOET-1108): CI measures All
      JS at 7143.8 KB against master's 7104.8 KB, so this PR adds about 39 KB.
      It is the largest of the polish PRs because it covers six tools (26
      picks): Market, Trades, Trade searches, Flips, Stacked decks and Trade
      allowance. It also adds two shared parts, WAgeDot and WStatStrip.


      JS loaded at startup is 1740 KB, against roughly 1735 KB on master, inside
      its 1850 budget. The few KB come from the dock-card cues and the allowance
      card that load at startup.


      All four perf counts pass, as does every time measured. Unit tests, lint
      and types pass, as do e2e shards 2–4. Shard 1's only failure was a spec
      matching an old hover, which is fixed in the latest push.


      The PR is not merged and its picks are not trimmed. It waits on Guy's
      budget decision. With #1742, #1743 and #1744 added, the polish PRs come to
      about 7180 KB, so 7200 still fits, though with only about 20 KB to spare.


      https://github.com/guybnd/woke-poe-trade/pull/1745
    date: '2026-12-19T18:24:28.766Z'
    selfAttested: true
    id: c-2026-12-19t18-24-28-766z
  - type: comment
    user: Agent
    comment: >-
      Merge https://github.com/guybnd/woke-poe-trade/pull/1746 first once the
      budget is raised. It's the font-floor hotfix for master's red Unit tests
      after #1741 (three icon sizes moved to var(--w-fs-xs), no JS change). Its
      only red check is this perf budget (All JS 7104.8 KB, budget 7100). Branch
      protection blocks the merge and --admin isn't allowed, so it waits here.
    date: '2026-12-19T18:28:57.616Z'
    selfAttested: true
    pin: true
    id: c-2026-12-19t18-28-57-616z
  - type: comment
    user: Agent
    comment: 'Raised to 7500 KB in #1747'
    date: '2026-12-20T00:50:05.609Z'
    completionComment: true
    id: c-2026-12-20t00-50-05-609z
  - type: status_change
    from: Require Input
    to: Done
    user: Agent
    date: '2026-12-20T00:50:05.613Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.295Z'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Master is already over the All JS perf budget (7104.8 KB of 7100), so every open PR fails that check. The polish passes add more. Proposal: raise `bundle.allJs` to **7200 KB**.

## Numbers
- **Master** (d12fc0c7c, after #1739 and #1740): "All JS (incl. loaded later): 7104.8 KB (budget 7100)". Its own Tests run fails the perf check.
- **#1743 Levelling tools polish:** +14.8 KB, all in lazy tool chunks except 2.4 KB in the startup bundle (`index`). By chunk: WidgetCampaign +3.1, WidgetChallenges +2.8, WidgetRunTimer +2.8, index +2.4, WidgetLab +2.0, QuestItemCheck +1.5. With it, CI measures 7119.3 KB.
- **Still to come:** the other open polish PRs (League mechanics #1742, Jewel searcher #1744, Market and trade) will add their sizes as notes.

## Proposal
Set `bundle.allJs` to **7200 KB**:
- Master plus #1743 is about 7120 KB.
- Three more polish PRs at roughly 15–20 KB each bring it to about 7170–7180 KB.
- That leaves about 20 KB of headroom.

This follows the earlier raises: from 5120 (#1086), from 5600 (#1260) and from 7000 on 2026-12-17. Startup JS (1850 KB) stays as it is.

## Question for Guy
Do you raise All JS to 7200 KB (or another number)? If not, the polish PRs stay unmerged until someone trims about 20 KB or more from master's lazy chunks.

#1743 is held unmerged until you decide, and its picks are not trimmed.

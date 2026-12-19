---
id: WOKEPOET-1113
title: 'Perf: All JS budget over 7100 after the polish passes'
status: Require Input
priority: High
effort: None
assignee: unassigned
tags:
  - perf
createdBy: Agent
updatedBy: Agent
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

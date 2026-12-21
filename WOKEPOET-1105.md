---
id: WOKEPOET-1105
title: 'League mechanics tools polish (round 2 picks, all A)'
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:02:27.165Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-27-165z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:28.455Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t17-02-28-455z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:28.455Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-19T17:33:39.796Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t17-33-39-796z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T17:33:40.342Z'
  - type: activity
    user: Agent
    date: '2026-12-19T17:57:04.515Z'
    comment: Updated implementation link.
    id: a-2026-12-19t17-57-04-515z
  - type: comment
    user: Agent
    comment: >-
      PR #1742 builds all 22 picks and is ready, but not merged. Fake-game e2e
      (all 4 shards) and Website on phones are green. Two checks are red, and
      neither comes from this PR: perf All JS is 7110.5 KB against the 7100
      budget (master is already at 7104.8; this PR adds about 5.7 KB, noted on
      WOKEPOET-1113), and font-floor fails on master's #1741 (Atlas and PoB
      builds sizes under 11px). Question for Guy: raise the All JS budget
      (WOKEPOET-1113) so #1742 can merge as is? Default: it stays unmerged and
      green otherwise until you decide. Before/after:
      https://claude.ai/artifact/86sK1JjfJrDkV8ANHorC85
    date: '2026-12-19T18:22:36.166Z'
    id: c-2026-12-19t18-22-36-166z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T18:22:36.166Z'
    comment: >-
      PR #1742 builds all 22 picks and is ready, but not merged. Fake-game e2e
      (all 4 shards) and Website on phones are green. Two checks are red, and
      neither comes from this PR: perf All JS is 7110.5 KB against the 7100
      budget (master is already at 7104.8; this PR adds about 5.7 KB, noted on
      WOKEPOET-1113), and font-floor fails on master's #1741 (Atlas and PoB
      builds sizes under 11px). Question for Guy: raise the All JS budget
      (WOKEPOET-1113) so #1742 can merge as is? Default: it stays unmerged and
      green otherwise until you decide. Before/after:
      https://claude.ai/artifact/86sK1JjfJrDkV8ANHorC85
  - type: activity
    user: Agent
    date: '2026-12-20T01:40:53.164Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-40-53-164z
  - type: comment
    user: Agent
    comment: >-
      Guy raised the All JS budget to 7500 KB (#1747), so CI went fully green
      and #1742 merged.
    date: '2026-12-20T01:40:54.000Z'
    id: c-2026-12-20t01-40-54-000z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-20T01:40:54.000Z'
    comment: >-
      Guy raised the All JS budget to 7500 KB (#1747), so CI went fully green
      and #1742 merged.
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1742 (merge 69cdcd14): all 22 league mechanics picks (A).
      League mechanics (PoE 1 and PoE 2): rail art slots, no banners, best/next
      tags, scarab art, Rules of thumb fold, full Betrayal names, Expand in the
      card head. PoE 1: Scrying baseline row and orb Price in its cell; Essence
      scan Read once and verdict icons; Soul cores art and price; Wickerman only
      where a Viscera drops, with prices; Harvest swap icon; Valdo switch on
      hover; vault card (i). CI fully green, including perf. Before/after:
      https://claude.ai/artifact/86sK1JjfJrDkV8ANHorC85
    date: '2026-12-20T01:40:57.689Z'
    completionComment: true
    id: c-2026-12-20t01-40-57-689z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-20T01:40:57.689Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:40:59.279Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.224Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1742'
swimlane: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's 22 picks (all A) from the league mechanics polish page: League mechanics window + dock card, Scrying, Essence scan, Soul cores, Wickerman, Harvest swap, Valdo, Vault card.

Pick page: https://claude.ai/artifact/BEwc5qYHNADahwUKgm4K5T

- League mechanics (PoE 1 + 2): rail bag slots w/ art + themed tip; banners -> grey rows + 3.29 chip; Best box removed, best/next tags, bar as row fill; scarab art, Rules of thumb fold; Betrayal full-name tabs; dock card Expand in head.
- Scrying (PoE 1): Your map pinned baseline row; Price button in Orb cell; footnote into (i)s + high chip; map art/tier + chip sub-line.
- Essence scan (PoE 1): Read once word, light in Start w/ key; icon+word verdicts; state line; now -> Vaal -> best strip.
- Soul cores (PoE 1): art+price in switch; vs cost as price; red bad-support chips.
- Wickerman (PoE 1): icon only when boss drops Viscera, said once; tier chip + price per row.
- Harvest swap icon marker; Valdo switch on hover in kept space; Vault foot into (i).

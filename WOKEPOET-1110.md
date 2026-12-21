---
id: WOKEPOET-1110
title: >-
  Levelling tools polish: Campaign, Run timer, Lab, Challenges, Quest items,
  Hideout travel (round 2 picks)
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
    date: '2026-12-19T17:02:40.488Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-40-488z
  - type: activity
    user: Agent
    date: '2026-12-19T17:59:23.422Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1743 is open with all 25
      picks; CI is running. Picks page:
      https://claude.ai/artifact/6ZEoo4kSDGKceWU3jtF4bv. Still open: CH1's
      reward counts are a placeholder (12/24/36 of 40) until there's a source.
    id: a-2026-12-19t17-59-23-422z
  - type: activity
    user: Agent
    date: '2026-12-19T18:22:57.828Z'
    comment: >-
      CI for PR 1743 is green except the perf check: unit tests, lint and types
      pass, and all 4 fake-game e2e shards pass. The perf check measures All JS
      at 7119.3 KB against a 7100 KB budget, and the "Fake-game tests" gate
      fails only because of it. The PR is held unmerged until Guy decides on the
      budget in WOKEPOET-1113.
    id: a-2026-12-19t18-22-57-828z
  - type: activity
    user: Agent
    date: '2026-12-20T01:50:29.159Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-50-29-159z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1743 (squash 514e05b38): all 25 levelling tools polish
      picks for Campaign, Run timer, Lab, Challenges, Quest items and Hideout
      travel (all A, H1 B), in PoE 1 and PoE 2. The PR also has the cluster
      picker footer size fix. Still open: CH1's reward counts (WOKEPOET-1112)
      and the flaky resize spec (WOKEPOET-1121).
    date: '2026-12-20T01:50:36.111Z'
    completionComment: true
    id: c-2026-12-20t01-50-36-111z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T01:50:36.111Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:50:37.678Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.223Z'
subtasks:
  - WOKEPOET-1112
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1743'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's 25 picks from the levelling and progress tools polish page (all A, except H1 = B) as one PR, working in PoE 1 and PoE 2.

Pick page: https://claude.ai/artifact/6ZEoo4kSDGKceWU3jtF4bv. The picks are saved in memory as `levelling-polish-picks`.

- **Campaign** (both games)
  - C1: PoE 2 shows placeholder rows while the route loads, and Try again if it fails.
  - C2: a marker column, and the area level in a column on the right.
  - C3: an icon for each kind of route word, and a hammer icon on the recipe chip.
  - C4: a square XP chip.
  - C5: arrow buttons and a key footer.
  - C6: the run line looks like the Run timer strip.
- **Run timer** (both games)
  - R1: the time column is called "Split", and empty cells stay blank.
  - R2: a crown on gold splits, and one chip style for PB and Racing.
  - R3: placeholder bars while Timeline loads, and the run totals show when nothing is hovered.
  - R4: × shows only on hover; quit runs fold under "Quit early".
  - R5: a paused run gets an amber edge, a dim clock and a pause icon. Before a run starts, the strip shows the start zone.
- **Lab** (PoE 1)
  - L1: Try again and a poelab link.
  - L2: chips replace the hint sentences.
  - L3: area levels, with the lab that fits your level lit.
  - L4: a Layout | poelab page switch and a zoom chip.
- **Challenges** (PoE 1)
  - CH1: a progress bar with notches at the reward counts.
  - CH2: a thin bar under part-done challenges.
  - CH3: placeholder rows, and Try again in the sync error banner.
  - CH4: card rows like the guide's, with a "synced 3 h ago" chip.
  - CH5: a "Done N" chip, and Next becomes the first row.
- **Quest items** (both games)
  - QI1: a placeholder card while loading, and a real error with Try again.
  - QI2: a card head with a "No notes yet" chip.
- **Hideout travel** (both games)
  - H1 = B: the door dims once the 5-minute pass has expired.
  - H2: the door shows the trip state, and the Listed time stays.
  - H3: an amber door with "!" when the item is in demand, and a countdown on the door when rate limited.

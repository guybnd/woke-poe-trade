---
id: WOKEPOET-997
title: 'Prices tab: "Needs a second look" fold for doubtful price moves'
status: Todo
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:33.833Z'
    comment: Created as subtask of WOKEPOET-996.
---
> **TL;DR:** Pick trust=A. Doubtful moves (under 5 listings, held under 3 days, or a launch guess replaced by >10x) go in their own fold, unticked, out of Catch up, and never applied by themselves in any mode until the price holds 3 days. Each row shows its source ("guess 1.2 ex → poe.ninja · 2 listings").

Mock: section 1 A of https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt. Root cause: `ninjaRowOf` reads the top unique for a unique base; `ninjaDoubt` doesn't flag a guess replaced by a first price. Both games.

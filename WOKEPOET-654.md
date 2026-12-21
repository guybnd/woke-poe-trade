---
id: WOKEPOET-654
title: Risky consolidations left out
status: Backlog
priority: None
effort: None
assignee: unassigned
tags:
  - refactor
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-621
history:
  - type: activity
    user: Agent
    date: '2026-11-27T04:51:42.883Z'
    comment: Created ticket.
    id: a-2026-11-27t04-51-42-883z
  - type: activity
    user: Agent
    date: '2026-11-27T04:51:42.883Z'
    comment: Created as subtask of WOKEPOET-621.
    id: a-2026-11-27t04-51-42-883z
  - type: comment
    user: Agent
    comment: Board cleanup (Guy approved 2026-12-22).
    date: '2026-12-21T16:09:25.857Z'
    id: c-2026-12-21t16-09-25-857z
  - type: status_change
    from: Todo
    to: Backlog
    user: Agent
    date: '2026-12-21T16:09:25.857Z'
needsAction: null
---
Follow-up from the consolidation audit (PRs 945, 947). Left out on purpose because each is risky:

1. Four differing writeAtomic copies in main (data-files, neversink, pob-builds, loot-filter), plus the character-sync retry. Needs its own careful PR.
2. hotkeyTarget / parse logic copied about 8 times.
3. Trade links in unid-prices, scry and GearRowHead hardcode www.pathofexile.com instead of getTradeEndpoint(). Needs a check on a non-English client.

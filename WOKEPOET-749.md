---
id: WOKEPOET-749
title: 'Revisit: corrupted rares with a mark show only the mark''s edge'
status: Backlog
priority: Low
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T10:03:49.379Z'
    comment: Created ticket.
    id: a-2026-11-29t10-03-49-379z
  - type: comment
    user: Agent
    comment: 'Board cleanup (Guy approved 2026-12-22): Guy said "fine for now".'
    date: '2026-12-21T16:09:26.553Z'
    id: c-2026-12-21t16-09-26-553z
  - type: status_change
    from: Todo
    to: Backlog
    user: Agent
    date: '2026-12-21T16:09:26.553Z'
needsAction: null
---
From PR 1152 review (2026-11-29). Corrupted sits under the marks on the rare edge (Guy's pick), so a corrupted 6-link/fractured shows only the mark, yet corrupted items' marks don't count in the score (countedTerms), so a corrupted 6-link can look like a real 6-link pickup. Guy: fine for now, revisit later. Option: move 'corr' above the marks in LOOK_DEFAULT.border (one-line swap + migration).

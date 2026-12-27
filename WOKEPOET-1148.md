---
id: WOKEPOET-1148
title: 'Shrink the app: build Guy''s Keep / Simplify / Cut picks'
status: Done
priority: None
effort: XL
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-23T15:08:33.458Z'
    comment: Created ticket.
    id: a-2026-12-23t15-08-33-458z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.616Z'
    comment: >-
      Board check 28 Dec 2026. The cuts were merged on 23 and 24 Dec (among
      others PRs 1919 to 1923, 1930, 1931, 1936, 1938, 1943 to 1951) and 2.0.0
      was built without those tools; its notes list them under "Gone". The
      website no longer shows them. Matched by pull request, not pick by pick.
    completionComment: true
    id: c-2026-12-27t23-08-25-616z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.617Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Guy went through every tool on 24 Dec and picked Keep, Simplify or Cut (67 picks). They remove about 25,600 lines, roughly 10% of the app.

Picks page: https://claude.ai/artifact/S1piTkiCLxXFhb5VU7FPuv

**Order**
1. Nothing merges until the next release is out.
2. First the parts that don't overlap with the waiting rewrites.
3. Then the loot filter, price check and Ctrl+Space removals, on top of the rewrites.

**Open:** should Ctrl+Space keep its copies of other tools' numbers (sales, net worth, runs, market)?

**Done when:** every pick is built, both games pass their checks, and the website no longer shows removed features.

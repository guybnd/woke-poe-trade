---
id: WOKEPOET-972
title: Same-seller rows show without hovering the Listed time
status: Done
priority: None
effort: S
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-13T03:03:55.102Z'
    comment: Created ticket.
    id: a-2026-12-13t03-03-55-102z
  - type: activity
    user: Agent
    date: '2026-12-13T03:38:43.134Z'
    comment: Updated implementation link.
    id: a-2026-12-13t03-38-43-134z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1517 (pick B + name beside the time). Repeat sellers get a
      colour edge and ×N; any row lights their rows. Delivered:
      https://claude.ai/artifact/ST5YUdinLgQMuUosXGWqa3
    date: '2026-12-13T03:38:44.412Z'
    completionComment: true
    id: c-2026-12-13t03-38-44-412z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T03:38:44.413Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T03:38:46.958Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1517'
needsAction: null
reviewState: null
---
Price check listings: a seller's other rows only highlight when hovering the Listed time. Guy wants it without that. Pick page: https://claude.ai/artifact/CujNuDMYd5NZ1QM9SSdfCf (A row hover, B always-on colour + row hover (rec), C fold). Building B on branch seller-row-highlight.

---
id: WOKEPOET-1116
title: >-
  Framed buttons look cut off in PoE 2: button art has a see-through stripe in
  its end cap
status: Released
priority: High
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T01:17:02.197Z'
    comment: Created ticket.
    id: a-2026-12-20t01-17-02-197z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-20T01:17:15.517Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-20t01-17-15-517z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-20T01:17:15.517Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-20T01:47:21.854Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-20t01-47-21-854z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-20T01:47:21.861Z'
  - type: activity
    user: Agent
    date: '2026-12-20T01:54:49.605Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-54-49-605z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1753 (squash 3fd66ce33).

      - Cause: PoE 2's button art (button, hover, pressed) had see-through
      columns 25–29 inside the 30 px end slice, so every PoE 2 framed button's
      left cap was drawn with a gap.

      - Fix: the art is rejoined across the gap, 80×44 with no clear column. The
      CSS and design are unchanged.

      - Proof: button-art.test.ts failed 3/6 on master's art and passes 6/6 now.
      button-frame.spec.ts passes in PoE 1 and PoE 2 with before/after
      close-ups.
    date: '2026-12-20T01:55:16.599Z'
    completionComment: true
    id: c-2026-12-20t01-55-16-599z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-20T01:55:16.599Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:55:27.172Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.205Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1753'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2's menu-button art (button, hover, pressed) has a 5 px see-through stripe inside its left end, so every framed button's left cap looks cut off. Fix the art so the frame shows whole; the design doesn't change.

Guy, in the dev client: "most of these buttons look cutoff" (Loot filter's Save + reload).

Cause: `renderer/public/images/poe2-ui/button*.png` (89×44) have fully clear columns 25–29 and 85–88. The border-image takes 30 px at each end (`--w-btn-slice: 30`), so the left cap is drawn with a gap just inside it. PoE 1's art has no clear columns.

Every framed button uses this art: `.w-btn` (not ghost) under `data-woke-art` (poe-options.css), `.w-plates > button` (poe-content.css), and the Setup wizard's chips.

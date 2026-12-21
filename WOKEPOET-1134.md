---
id: WOKEPOET-1134
title: 'Icon row: messages stop shifting icons (shelf / Campaign plate redesign)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-21T02:28:21.166Z'
    comment: Created ticket.
    id: a-2026-12-21t02-28-21-166z
  - type: activity
    user: Agent
    date: '2026-12-21T04:01:03.618Z'
    comment: Updated implementation link.
    id: a-2026-12-21t04-01-03-618z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1783: messages sit in one strip by the icon row (above it
      when the row is low) and count down 30 s. The Campaign step is a steady
      line that can be hidden for this run or always. Two lines show, then "+N
      more". Works in PoE 1 and PoE 2. Delivered page:
      https://claude.ai/artifact/NxDTFfp7AzijF7cZxzT89n
    date: '2026-12-21T04:01:09.437Z'
    completionComment: true
    id: c-2026-12-21t04-01-09-437z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-12-21T04:01:09.437Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-21T04:01:14.425Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.753Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1783'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Dock messages (trade offers, Campaign Next:, peeks) widen their plate and shove every icon after them; Campaign pins make a ragged two-line plate. Pick page with 3 questions: where messages go, Campaign plate layout, several at once.

Pick page: https://claude.ai/artifact/E4fyYuVBKCgVQR1K6sD4S5 (slug 69ca0d97-2bab-497f-8b8f-2f8a81b4f6ba, collection `choice`: where / camp / many / general).
Code: dock/DockIcon.vue (peek + readouts inline in the plate), campaign/pins.ts (hint below line), dock/Dock.vue.

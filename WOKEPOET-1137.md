---
id: WOKEPOET-1137
title: 'Pick page skills: numbered notes must show on the pictures'
status: Todo
priority: Medium
effort: XS
assignee: unassigned
tags:
  - process
createdBy: Agent
updatedBy: Claude
type: chore
history:
  - type: activity
    user: Agent
    date: '2026-12-21T16:29:02.840Z'
    comment: Created ticket.
    id: a-2026-12-21t16-29-02-840z
  - type: activity
    user: Agent
    date: '2026-12-21T16:29:02.856Z'
    comment: >-
      Asked the user: Where should WOKEPOET-1137 go: Pick page skills: numbered
      notes must show on the pictures?
    id: a-2026-12-21t16-29-02-856z
  - type: activity
    user: Engine
    date: '2026-12-23T06:13:59.387Z'
    comment: >-
      No answer on where it goes in 10 minutes: queued behind the tickets of the
      same priority.
    id: a-2026-12-23t06-13-59-387z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:26.743Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Still open: the pick page
      skill asks for numbered pins on busy mocks, but the check before
      publishing and the "no white flash" rule aren't in yet.
    selfAttested: true
    id: c-2026-12-27t23-08-26-743z
prompt: null
promptAnswer: null
autoQueuedAt: '2026-12-23T06:13:59.387Z'
---
> **TL;DR:** The price check redesign page (WOKEPOET-1135) numbered problems 1–5 in a table but put no badges on the screenshots, so the user couldn't see where each one was. Add a rule and a check to the skills so this doesn't happen again.

Do:
- In `.claude/pick-look.md` and the `pick-page` / `poetools-pick-page` skills: any numbered note in a list or table must have the same numbered badge drawn on the picture, at the spot it describes, as an overlay. Show one small reusable badge-overlay snippet.
- In `guy-review`: before publishing, check that every number in the notes appears on a picture and every badge on a picture appears in the notes.
- Also add "dark page, no white flash while loading" to the same checklist. The user got flashbanged by a light page on WOKEPOET-1135.

Acceptance: the skills and the look file carry both rules; there is no app code change.

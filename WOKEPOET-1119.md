---
id: WOKEPOET-1119
title: >-
  Craft on uniques: open questions (Astrid's Creativity, PoE 1 special
  corruption)
status: Released
priority: Low
effort: S
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T01:40:27.167Z'
    comment: Created ticket.
    id: a-2026-12-20t01-40-27-167z
  - type: comment
    user: Agent
    comment: >-
      Guy, two questions from the uniques view (PR 1752):


      1. Can Astrid's Creativity (1 additional Crafted Modifier) matter on a
      unique? Today it sits in the folded "Only matter when crafting" group.

      2. Should Craft show PoE 1's special corruption (Vaal temple double
      corruption, Tainted currencies)? That needs data we don't have yet. Today
      PoE 1 shows the 4 standard Vaal outcomes.
    date: '2026-12-20T01:40:30.669Z'
    id: c-2026-12-20t01-40-30-669z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-20T01:40:30.669Z'
    comment: >-
      Guy, two questions from the uniques view (PR 1752):


      1. Can Astrid's Creativity (1 additional Crafted Modifier) matter on a
      unique? Today it sits in the folded "Only matter when crafting" group.

      2. Should Craft show PoE 1's special corruption (Vaal temple double
      corruption, Tainted currencies)? That needs data we don't have yet. Today
      PoE 1 shows the 4 standard Vaal outcomes.
  - type: activity
    user: Agent
    date: '2026-12-21T16:09:41.265Z'
    comment: >-
      Asked the user: Craft on uniques: keep the built defaults (Astrid's
      Creativity folded away, PoE 1 shows the 4 standard Vaal outcomes)?
    id: a-2026-12-21t16-09-41-265z
  - type: activity
    user: User
    date: '2026-12-21T16:10:50.446Z'
    comment: >-
      Answered "Craft on uniques: keep the built defaults (Astrid's Creativity
      folded away, PoE 1 shows the 4 standard Vaal outcomes)?": Keep defaults
    id: a-2026-12-21t16-10-50-446z
  - type: activity
    user: Agent
    date: '2026-12-21T16:10:55.286Z'
    comment: 'No longer waiting on the user: Guy: keep the built defaults.'
    id: a-2026-12-21t16-10-55-286z
  - type: comment
    user: Agent
    comment: >-
      Guy 2026-12-22: keep the built defaults from PR 1752. Astrid's Creativity
      stays in the folded "Only matter when crafting" group; PoE 1 uniques show
      the 4 standard Vaal outcomes. No code change.
    date: '2026-12-21T16:11:00.060Z'
    completionComment: true
    id: c-2026-12-21t16-11-00-060z
  - type: status_change
    from: Grooming
    to: Done
    user: Agent
    date: '2026-12-21T16:11:00.060Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.752Z'
swimlane: null
needsAction: null
promptReraised: 'require-input:Grooming'
prompt: null
promptAnswer:
  ask: >-
    Craft on uniques: keep the built defaults (Astrid's Creativity folded away,
    PoE 1 shows the 4 standard Vaal outcomes)?
  choice: Keep defaults
  at: '2026-12-21T16:10:50.446Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-1119 ("Craft on uniques: keep the
    built defaults (Astrid's Creativity folded away, PoE 1 shows the 4 standard
    Vaal outcomes)?"): Keep defaults. Act on it.
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Two things PR 1752 (one view for a unique) couldn't settle from the data. Need Guy's answer.

1. Does Astrid's Creativity ("Can have 1 additional Crafted Modifiers") do anything on a unique? Built default: it sits in the folded "Only matter when crafting" group, so nothing is lost.
2. PoE 1 special corruption (the Vaal temple's double corruption, Tainted currencies) isn't in our data. Built default: a PoE 1 unique shows the 4 standard Vaal outcomes, and a corrupted one shows a note that none of Craft's currencies change it.

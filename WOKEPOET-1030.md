---
id: WOKEPOET-1030
title: 'Alt+F rare card: "As unidentified" view to try a drop, rank and bias (mock E)'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T12:51:51.740Z'
    comment: Created ticket.
    id: a-2026-12-16t12-51-51-740z
  - type: comment
    user: Agent
    comment: >-
      Guy 2026-12-16: PoE 2 has no links. "Try a drop" lists only the terms the
      game's own Rare weights rows score: PoE 2 swaps Links for Extra socket
      (WeightItem.extraSocket) and drops PoE 1-only flags (influence, eldritch,
      synthesised etc.). Mock E shows PoE 1.
    date: '2026-12-16T12:57:37.971Z'
    selfAttested: true
    id: c-2026-12-16t12-57-37-971z
  - type: comment
    user: Agent
    comment: >-
      Guy 2026-12-16: quality is a slider (PoE 1 0–30, PoE 2 0–20), not a chip;
      PoE 2's extra socket is a chip. Mock E has a PoE 1 / PoE 2 switch showing
      both.
    date: '2026-12-16T12:58:23.512Z'
    selfAttested: true
    id: c-2026-12-16t12-58-23-512z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-16T13:06:41.590Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-16t13-06-41-590z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-16T13:06:41.590Z'
  - type: activity
    user: Agent
    date: '2026-12-16T13:08:38.102Z'
    comment: >-
      Built on branch rare-unid-view (wt\rare-unid-view): rare-try.ts +
      RareTryCard.vue, This item / As unidentified tabs on SampleCard, What's
      new line, release note. rare-try.test.ts 4/4 (PoE 1 + PoE 2), news.test
      15/15, ci-scope 14/14. New fake-game spec altf-rare-try.spec.ts; first
      cloud check running. Bias = the base rank (the needle drags through
      ranks); Rare weights has no separate per-base bias %.
    id: a-2026-12-16t13-08-38-102z
  - type: activity
    user: Agent
    date: '2026-12-16T13:35:17.702Z'
    comment: Updated implementation link.
    id: a-2026-12-16t13-35-17-702z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1633 (squash fb61b5b522): Alt+F identified rare gets This
      item / As unidentified tabs. As unidentified tries the base as a drop
      (drop tier, ilvl, quality + links in PoE 1, extra socket in PoE 2, each
      game's marks) with score vs line, a needle that drags through base ranks,
      and rank lanes. Tests: rare-try.test.ts 4/4 (PoE 1 + PoE 2),
      altf-rare-try.spec.ts fake game; CI run 49808189642 green. What's new line
      loot-filter-altf-try-unid (1.330.42).
    date: '2026-12-16T13:35:19.884Z'
    completionComment: true
    id: c-2026-12-16t13-35-19-884z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T13:35:19.884Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T13:35:21.455Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:05.643Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1633'
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** On the rare card, a switch "This item / As unidentified" that shows the base as an unidentified drop you set up yourself (drop tier, item level, links, influence and other scored flags), with base rank, a draggable bias needle and the score vs the line. Trying a drop saves nothing; rank and bias do.

Mock: https://claude.ai/artifact/BnUf1N8Tg8XyBq6ouwnPeR artboard E (Guy picked "ship A–D, E next", 2026-12-16).
Follow-up to WOKEPOET-1027. Use the real Rare weights terms and line (ScoreCard.vue, weights.ts), PoE 1 and PoE 2.

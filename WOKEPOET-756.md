---
id: WOKEPOET-756
title: 'Untangle Session story, Net worth and Session analytics'
status: Released
priority: Low
effort: M
assignee: unassigned
tags:
  - refactor
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:55:46.234Z'
    comment: Created ticket.
    id: a-2026-11-29t11-55-46-234z
  - type: activity
    user: Agent
    date: '2026-11-29T12:00:28.217Z'
    comment: Updated description.
    id: a-2026-11-29t12-00-28-217z
  - type: comment
    user: Agent
    comment: >-
      Related fix (branch fix/hideout-stat): Net worth panel's Hideout stat read
      0m while the time bar said 1h 08m. Not caused by PR 1165. Cause: the
      Hideout tile showed playRate's hubOnlyMs (hideout time in reads with no
      map since the read before), but stash reads only fire on entering the
      hideout, so a hideout stay always shares its read with the next map and
      hubOnlyMs is ~always 0. The tile now shows hubMs (same as the bar); Stash
      in hideout shows a dash unless hubOnlyMs >= 1 min. For the untangle:
      hubOnly*/hubChaos is near-dead under hideout-entry reads; a real "stash
      change in hideout" needs a read on leaving the hideout (or another split).
    date: '2026-11-29T14:42:19.351Z'
    selfAttested: true
    id: c-2026-11-29t14-42-19-351z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T16:46:04.829Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t16-46-04-829z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T16:46:04.829Z'
  - type: activity
    user: Agent
    date: '2026-12-01T17:12:02.773Z'
    comment: Updated implementation link.
    id: a-2026-12-01t17-12-02-773z
  - type: comment
    user: Agent
    comment: >-
      PR 1369 merged: one shared map tracker (shared/map-runs.ts, last-16
      instances) used by Session story, Net worth, Drop counter and Death recap;
      Session story <-> Net worth .ts cross imports moved to shared/. Same
      counts on real PoE 1 (853) and PoE 2 (926) logs except one A->B->A in the
      Drop counter. Remaining bullets split to WOKEPOET-873.
    date: '2026-12-01T17:12:09.773Z'
    completionComment: true
    id: c-2026-12-01t17-12-09-773z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T17:12:09.773Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T17:12:16.989Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.770Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1369'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Later cleanup Guy asked for (2026-11-29). WOKEPOET-755 only fixed the Runs count (Client.txt via run-time.ts, max with map history).

- One shared map tracker: Client.txt becomes "maps run" in four places with their own same-map rules: session-story/map-log.ts (live, only while the Session story widget runs; feeds map history, glance bar, toast, run summary bars), net-worth/play-time.ts (re-reads via game-log-range, recent-16 keys), drop-counter (live, last map only, countNewMap), death-recap/death-log.ts. Make one headless tracker in shared/ that runs whenever the game log is read and saves map-history; the others read it.
- Session story and Net worth import each other (story uses stash gains: gains.ts/spend.ts/glance ledgerKey; Net worth uses map history, nights, SESSION_STORY_TYPE). Move the shared bits to shared/.
- Session analytics embeds MapHistory.vue and DeckHistory.vue, and session-story/stacked-decks import analytics helpers back (inRange, AnalyticsRange, formatSessionDate). Use a tab registry or move helpers to shared/.
- The retired Farming module's session store (analytics/store.ts, main session-store.ts) is still read by Session analytics and session-story/nights.ts. Decide whether to keep it read-only or retire it.
- Hidden module-on checks (isWidgetTypeOn(SESSION_STORY_TYPE) in NetWorthPanel, storyOn/decksOn tabs in analytics): list them and remove those the shared tracker makes unnecessary.

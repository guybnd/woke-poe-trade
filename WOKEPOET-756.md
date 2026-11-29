---
id: WOKEPOET-756
title: 'Untangle Session story, Net worth and Session analytics'
status: Todo
priority: Low
effort: M
assignee: unassigned
tags:
  - refactor
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:55:46.234Z'
    comment: Created ticket.
---
Later cleanup Guy asked for (2026-11-29), after the shared map tracker lands.

- Session story and Net worth import each other (story uses stash gains: gains.ts/spend.ts/glance ledgerKey; Net worth uses map history, nights, SESSION_STORY_TYPE). Move the shared bits to shared/.
- Session analytics embeds MapHistory.vue and DeckHistory.vue, and session-story/stacked-decks import analytics helpers back (inRange, AnalyticsRange, formatSessionDate). Use a tab registry or move helpers to shared/.
- The retired Farming module's session store (analytics/store.ts, main session-store.ts) is still read by Session analytics and session-story/nights.ts. Decide whether to keep it read-only or retire it.
- Hidden module-on checks (isWidgetTypeOn(SESSION_STORY_TYPE) in NetWorthPanel, storyOn/decksOn tabs in analytics): list them and remove those the shared tracker makes unnecessary.

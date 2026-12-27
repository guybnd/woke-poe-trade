---
id: WOKEPOET-873
title: >-
  Untangle Session analytics and Session story, retire Farming store reads, drop
  hidden module-on checks
status: Done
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
    date: '2026-12-01T17:12:02.420Z'
    comment: Created ticket.
    id: a-2026-12-01t17-12-02-420z
  - type: comment
    user: Agent
    comment: Board cleanup (Guy approved 2026-12-22).
    date: '2026-12-21T16:09:25.177Z'
    id: c-2026-12-21t16-09-25-177z
  - type: status_change
    from: Todo
    to: Backlog
    user: Agent
    date: '2026-12-21T16:09:25.177Z'
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.446Z'
    comment: >-
      Board check 28 Dec 2026. Overtaken: Sessions is one tool since PR 1949,
      and native records sessions, maps and deaths without a window. The code
      this names is the old app's.
    completionComment: true
    id: c-2026-12-27t23-08-25-446z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.448Z'
needsAction: null
---
Split from WOKEPOET-756 after PR 1369 (one shared map tracker, shared/map-runs.ts; Session story <-> Net worth .ts cross imports moved to shared/).

Left:
- Session analytics embeds MapHistory.vue and DeckHistory.vue, and session-story/stacked-decks import analytics helpers back (inRange, AnalyticsRange, formatSessionDate). Tab registry or move helpers to shared/.
- The retired Farming module's session store (analytics/store.ts, main session-store.ts) is still read by Session analytics and session-story/nights.ts. Keep read-only or retire.
- NetWorthPanel.vue still reads Session story's nights (useNights, nightRateMs, SESSION_STORY_TYPE / isWidgetTypeOn). List the hidden module-on checks (also storyOn/decksOn in analytics) and remove those no longer needed.
- Map history is still written only while the Session story widget runs (Runs count falls back to Client.txt since PR 1165). A headless writer would make it independent.
- session-story/story.ts keeps its own side-area link in the saved draft (equivalent to MapRuns today).

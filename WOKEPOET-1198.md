---
id: WOKEPOET-1198
title: 'After today''s app''s next release: merge the held PRs and patches'
status: Backlog
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-25T13:29:51.645Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Fixes for today's app that wait until the next release is out.

- PRs held: 1994 (count bubble over the next icon), 1990 (All tools names), 1993, and the other PRs marked as held
- Patches in the project's shared folder, patches/: clean-game-text, map-at-start, small-tools-fixes, split-search-fix, ticked-line-in-sight, title-rows-and-open-campaign, trades-dropped-reply
- The fractured mod fix for Craft, once its patch is ready
- native-unused-mod goes onto the native branch only after clean-game-text is on master

clean-game-text changes live data that reaches players at once: test it against the last released version first.

Done when each is merged with green checks, or dropped with a reason.

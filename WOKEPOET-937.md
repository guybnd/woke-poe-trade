---
id: WOKEPOET-937
title: 'Price check: band bar marks instant buyouts apart from whisper listings'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:44:57.123Z'
    comment: Created ticket.
    id: a-2026-12-03t12-44-57-123z
  - type: activity
    user: Agent
    date: '2026-12-03T13:15:49.331Z'
    comment: Updated implementation link.
    id: a-2026-12-03t13-15-49-331z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1436 (squash 79f8a35cb0). The band bar now draws one tick
      per listing used, blue for instant buyouts and grey for whisper listings,
      only when the listings mix both kinds. A key beside the range fits one
      line, shortening to counts at 130% text or a narrow panel. The split also
      shows in the bar and funnel hovers, and the key can take keyboard focus.
      Works in PoE 1 and PoE 2, with the What's new line in both games. I
      trimmed two expired What's new lines to keep startup JS under the 1640
      budget. The adversarial review's 4 findings are fixed.
    date: '2026-12-03T13:15:51.714Z'
    completionComment: true
    id: c-2026-12-03t13-15-51-714z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T13:15:51.714Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T13:15:52.132Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.103Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1436'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (summary page funnel thread, Dec 3): "can this graph then separate in color between instant and non instant listings?"

Built: one tick per listing used on the band bar (instant tall --w-info blue, whisper short --w-dim grey), key "N instant · M whisper" beside the range, split in bar and funnel hovers. PoE 1 + PoE 2. PR https://github.com/guybnd/woke-poe-trade/pull/1436

---
id: WOKEPOET-1187
title: One rule for "priced today only" in Net worth and the shared prices
status: Backlog
priority: None
effort: None
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-25T00:51:24.356Z'
    comment: Created ticket.
    id: a-2026-12-25t00-51-24-356z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:27.316Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Still open: Net worth
      keeps its own count of days on purpose, with a comment saying so
      (crates/net-worth/src/price.rs).
    selfAttested: true
    id: c-2026-12-27t23-08-27-316z
---
> Filed by Claude through the connector. The user did not write this text.

Found while porting Net worth to native (WOKEPOET-1172). Follows WOKEPOET-1170 and WOKEPOET-1172; do it after both ports are in.

Net worth and the shared price list both hold back an item that has only had a price today, but count the days differently. Net worth counts since the Divine Orb first had a price. The shared list counts from the oldest item on the same poe.ninja page. So the same item can have a price in one and none in the other.

On made-up PoE 1 prices, 948 items agree and 21 don't. None differ in PoE 2. Examples, Net worth against the list: Exalted Orb no price / 15.3c, Exotic Coinage no price / 421.1c, The Doctor 66.3c / no price.

The native port keeps both as today's app has them.

Done when: one rule is chosen, both use it, and the same item shows the same price or no price in Net worth, Market and the other tools, in PoE 1 and PoE 2.

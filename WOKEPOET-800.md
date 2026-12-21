---
id: WOKEPOET-800
title: PoE 2 stash and character API spike (F5)
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:49:16.821Z'
    comment: Created ticket.
    id: a-2026-11-30t14-49-16-821z
  - type: comment
    user: Agent
    comment: >-
      Spike done. Net worth: no (no PoE 2 stash endpoint with the cookie login).
      Character/worn items: no via character-window (realm=poe2 ignored). Sales
      log: yes via /api/trade2/history/<league>. Notes in the body.
    date: '2026-11-30T14:49:20.126Z'
    completionComment: true
    id: c-2026-11-30t14-49-20-126z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T14:49:20.126Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up (Guy: "check if we can make poe2 work as well"): official OAuth
      API checked from pathofexile.com/developer/docs (2026-11-30). This
      replaces "Ways forward" 2 and 3 in the body.

      - Account Stashes is "PoE1 only": `GET /stash[/<realm>]/<league>` takes
      realm xbox or sony only. Public and guild stashes are PoE 1 only too. No
      PoE 2 stash in any official API.

      - Account Characters supports poe2: `GET /character/poe2` and
      `/character/poe2/<name>` (equipment, inventory, passives), scope
      account:characters.

      - A desktop app needs a public client: PKCE, 127.0.0.1 redirect, 10 h
      access and 7 day refresh tokens, shared rate limit, and an "unverifiable"
      warning shown to the user. User-Agent must be `OAuth <clientId>/<version>
      (contact: ...)`.

      - Registration: "We are currently unable to process new applications."
      Guy's account owns no app; only poe.ninja is authorised on it.

      - The docs say using endpoints outside the docs is against ToS 7i. The PoE
      1 reader already relies on such endpoints: character-window, /api/stash
      and trade history.

      Verdict: PoE 2 Net worth from the stash is NO by any official route.
      What's left: the sales log via /api/trade2/history, characters only if GGG
      reopens registration, or reading stash tabs on screen (OCR, a big build).
    date: '2026-11-30T14:55:33.749Z'
    selfAttested: true
    pin: true
    id: c-2026-11-30t14-55-33-749z
  - type: comment
    user: Agent
    comment: >-
      Board cleanup: spike answered (no PoE 2 stash or character read; sales via
      trade2 history), Guy picked Net worth Sales-only in PoE 2, shipped in PRs
      1244/1265/1287.
    date: '2026-12-01T16:37:12.771Z'
    completionComment: true
    id: c-2026-12-01t16-37-12-771z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T16:37:12.771Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.893Z'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Wave 1 of the PoE 2 plan, brief F5. Spike, nothing ships.

Question: do character-window get-stash-items, get-characters and get-items work with realm=poe2? If not, is there another endpoint? Decides whether Net worth and the sales log can exist in PoE 2.

Tested 2026-12-01 through the running dev overlay's own /proxy (main-process net.request with Guy's session cookies), not curl.

## Answer
- **Net worth (stash): NO** with the session-cookie login. No endpoint lists or reads PoE 2 stash tabs.
- **Character / worn items: NO** through character-window. The PoE 2 site has its own, but it needs a different token login (see below).
- **Sales log: YES.** `/api/trade2/history/<league>` works.

## Endpoint notes
| Call | Result |
|---|---|
| `character-window/get-characters?realm=poe2` | 200 but realm is ignored: returns the same 36 PoE 1 characters (all realm "pc"), none from PoE 2, though the account has PoE 2 sales |
| `character-window/get-stash-items?league=Runes of Aldur&realm=poe2` (also realm=pc, or no realm) | 400 `Invalid query` (PoE 2 leagues unknown there) |
| `character-window/get-stash-items?league=Standard&realm=poe2` | 200 but byte-identical to the PoE 1 Standard stash: realm ignored |
| `character-window/get-items` | not tried with a PoE 2 name: get-characters can't list them and the realm is ignored there, so expect the same |
| `/api/stash/<league>` (list, the OAuth shape) PoE 1 or PoE 2 | 403 Forbidden. Only `/api/stash/<league>/<id>` works (our map-tab read), and PoE 2 ids can't be listed |
| `/api/stash/poe2/<league>` | 404 |
| `/api/character`, `/api/character/poe2` | 403 |
| `/api/trade2/history/Runes of Aldur` | **200**, 53 sales, same shape as PoE 1 (`time, item_id, item, price{amount,currency}`), item has `realm:"poe2"` |
| `/api/trade/history/Covens` (control) | 200 |
| `/api/trade2/data/leagues` | 200: Forbidden Rites, Runes of Aldur, Standard, Hardcore + HC |

## The PoE 2 site's own character API
pathofexile2.com's profile page (Vue app, web.poecdn.com/dist/js/poe2-*.js) calls `internal-api/my-account/characters?realm=poe2&meta=latestCharacterId` and `internal-api/my-account/character/<id>?realm=poe2`. With cookies only it's 401. The page first does `POST /oauth/token` (client_id=internal, grant_type=internal:upgrade, request=<signed JWT "jar" with scope internal:poe2:character>) and then sends `Authorization: DPoP <token>` (proof-of-possession key in the browser). Copying that would be an undocumented, fragile login. No stash endpoint at all in that site's JS.

## Ways forward
1. Sales log in PoE 2: easy, swap `/api/trade/history` for `/api/trade2/history` by game (trade-history.ts:278).
2. Net worth in PoE 2: only via GGG's official OAuth API (registered app, `account:stashes` / `account:characters` scopes). Not checked whether it serves PoE 2 stashes; needs a GGG app registration first.
3. Worn items / character sync in PoE 2: same as 2, or the DPoP internal-api (not recommended).

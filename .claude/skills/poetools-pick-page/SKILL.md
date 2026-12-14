---
name: "poetools-pick-page"
description: "Build a Poetools mockup or picks page for Guy (options A/B/C with pick buttons and comments). Use for any visible change, design question or batch of decisions in woke-poe-trade."
---

# Poetools pick page

Guy sees every visible change as a mockup before it is built, and answers inside the page. He never retypes a pick in chat. He must be able to make a good choice from the page alone, without reading the thread or the code. Pick pages have broken before (clicks lost after the first row, blank page from a dropped `</style>`), so follow the build and check steps exactly.

## What goes on the page

- A short intro: what this batch is and where it came from (a bug hunt, a feature, a review), and what "Live now" means if anything already shipped.
- One section per screen or question. Each section has:
  - **What this is about**: 2 or 3 plain sentences. Say what the feature does today and what is wrong or undecided. Name the tool, tab and setting the way Guy sees them in the app.
  - **A real example**: his own log line, a real item, real numbers. Never a made-up case when a real one exists.
  - **Live now**: which option is in the app today, exactly, including "not built yet". Never claim something is built when it isn't.
  - **2 to 4 options**, labelled A, B, C (A1/A2 when there are several screens), one marked Recommended. Each option has a short title, a mock, one line on what it does, and one line on what it costs (the downside, in a muted warm colour). An option with no downside says so by having none.
- Mock the real product, never drawn scenes or generic web UI. See "Game text vs my notes" below.
- Keep a hard visual line between what would appear on screen and what the page says about it. Everything that would show in the app or game (mock panels, labels, buttons, item text) uses the in-game look: game fonts, colours, frames. All explanation (What this is about, examples, option notes, costs, captions) uses a separate plain page style: a different font such as a system sans, neutral colours, and sits outside the mock frame. Never put explanation text inside a mock or style it like game text, and never style real UI text like explanation.
- Show app defaults for a fresh profile, never Guy's own saved settings.
- Use iconography where it fits. No uppercase eyebrows, emoji or em dashes. Explanations are plain sentences, not fragments.
- Use the agreed project wording (filter glossary in project memory: Strictness, Min price, Price bias, Step, Lowest step).
- A comment box per section, plus a general one at the bottom.

## Game text vs my notes

- Every page has two looks that never mix. Anything that is really on screen (a drop label, a Woke window) is a mock in the real game look: Fontin and FontinSmallCaps from renderer/src/assets/font, inlined as data URIs because the page cannot load them otherwise, the colours from game-look.css, and bronze frames. Everything written about it (intro, what it's about, example, live now, does and costs, pick buttons, comment boxes) is plain Inter on a cool neutral grey page. It never uses Fontin, game gold or game frames.
- Each mock sits inside a "screen" box: a slate tag strip on top and a black ground inside. The tag says where the mock shows: "In game · loot filter" for things PoE draws, "Woke overlay · price check" (or another tool name) for our own windows.
- When a mock is busy, put numbered blue pins on it with matching numbered notes beside or under it, so Guy doesn't have to hunt for "the button". Simple mocks get no pins.
- Keep each section short and self-contained. It must make sense to someone who hasn't read the thread or earlier pages, so never refer to a past PR or pick without saying what it was.
- Start from the `pick-page` skill's `assets/template.html` and the look file `.claude/pick-look.md`. Inline the Fontin fonts as data URIs.

## How picks save

Load `artifact-capabilities` and give the page the `db` capability.

- One doc per question: `choice/<id>` with `{pick, note}`. Never one shared doc for all picks (only the first pick ever saved).
- Save on click. No Send button.
- Writes to the same doc go one at a time with a 10 s timeout.
- Each row shows Saving... / Saved / Not saved: <error>.
- Load with `collection('choice').onSnapshot`; build rows once, update in place.

## Before you publish

1. Save the source in a scratch folder outside the repo (on Guy's PC, `E:\Git\woke\scratch\<topic>\mockup.html`).
2. Run `node .claude/skills/pick-page/scripts/pick-check.mjs <file>` so every option gets clicked, and fix any failure. Screenshot it with `node .claude/skills/pick-page/scripts/shot.mjs` and look at the picture. Check every option renders and the styles loaded.
3. Read it as Guy would: for each section, could he pick well without asking a question? If not, add the missing explanation or example.
4. Publish, then click one pick yourself and confirm it with `ArtifactData list choice`. Clear your test pick.

## After you publish

- Post the link with one line and a TL;DR of what he must pick. Send a phone notification when you are blocked on the picks.
- Put a one-line note with the link on the Event Horizon ticket (through the coordinator if you are a cloud thread).
- Attach the page to your post as kind link.
- Picks don't wake you. Schedule `send_later` check-ins at 10, 20 and 40 minutes after publishing, and read the store with `ArtifactData list choice` each time. Once every section is picked, start building. No "picked" or "build" message from Guy is needed.
- Comments on a mock are change requests: apply them to the page, and keep building once every section is picked.
- Save the final picks to project memory in the turn you read them.
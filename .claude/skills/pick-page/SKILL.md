---
name: "pick-page"
description: "Build a pick page: a mockup or decision page with options A/B/C, pick buttons that save on click, and comment boxes. Use for any visible change, design question or batch of decisions, in any project."
---

# Pick page

The user sees every visible change and every real decision as a pick page before it is built, and answers inside the page. They never retype a pick in chat. They often read on a phone, hours later, without the thread in their head. Pick pages have broken before (clicks lost after the first row, a blank page from a dropped `</style>`), so follow the build and check steps exactly.

This skill folder holds:
- `assets/template.html`: the page to start from (page look, screen boxes, pins, saving script). Copy it; don't rewrite the CSS or script from memory.
- `scripts/pick-check.mjs`: clicks every option with a stand-in store and fails if a pick or comment saves nothing or a script error fires.
- `scripts/shot.mjs`: screenshots a page or URL.
- `scripts/playwright.mjs`: finds Playwright for both.

## 0. Setup (once per machine)

In woke-poe-trade the tools ship with this skill: `.claude/skills/pick-page/scripts/` and `assets/template.html`. Set `PICK_PLAYWRIGHT` to the full path of the repo's `testing` folder (on Guy's PC `E:/Git/woke-poe-trade/testing`) to use the repo's own Playwright, after `npm ci` there. A relative path isn't found.

1. Find the tools folder: the user's global CLAUDE.md may name it (a line like `Pick page tools: <path>`). If it does, use that folder's scripts and template.
2. If not, get the files. They ship next to this SKILL.md when the skill was installed as a folder. If it was installed as text only, ask the user for `pick-page-skill.zip` from whoever shared the skill. Copy `scripts/` and `assets/template.html` to a tools folder outside any repo, run `npm i playwright` there (and `npx playwright install chromium` if no browser is installed), and run `node pick-check.mjs template.html` to prove it works. Tell the user, and offer to add the `Pick page tools: <path>` line to their CLAUDE.md.
3. No shell or no Playwright (a phone-only or web-only session): skip the scripted checks, click through every option yourself after publishing, and say the checker didn't run.

Playwright is found through `$PICK_PLAYWRIGHT` (a folder whose node_modules has it), then the scripts folder, then the current folder. `$PICK_CHROMIUM` sets a browser path.

## 1. Find the product's look

Open the project's look file: `.claude/pick-look.md` in the repo. With no repo (a home dashboard, a document), it lives in the project's memory as "pick look".

If there is none, write it first (about 30 lines), commit it with your work (`git add -f` if `.claude/` is ignored) or save it to memory, and tell the user:

- **Fonts and colour tokens**, each with the file it comes from (theme or tokens CSS, Tailwind config, font folder). Fonts not on Google Fonts must be inlined as data URIs, or the page silently falls back.
- **Component styles** worth copying (buttons, cards, panels, frames).
- **Screen tags**: names for where mocks show ("In app · Costs", "Phone · Home tab", "In game · loot filter").
- **How to screenshot** the running product (dev server URL, emulator, script), if it is easy.
- **Words**: the project's glossary.
- **Where to link a pick page** (ticket, board, thread).

The look file wins over generic design advice. Update it in the same change when the product's design changes.

## 2. Two looks that never mix

- **Mocks** are anything really on screen in the product. Rebuild them in the real look: the look file's fonts, tokens and component styles, in the template's `.screen-body` with the product-look block filled in. No drawn scenes, no generic web UI, no invented look. Show defaults for a fresh profile, never the user's own saved settings.
- **Notes** are everything you write: intro, context, real example, live now, does and costs, pick buttons, comment boxes. Plain Inter on the template's neutral grey page. They never use the product's fonts, colours or frames.
- Each mock sits in a **screen box**: a slate tag strip on top naming where it shows (a screen tag from the look file), the product's own ground inside.
- **Busy mock**: numbered blue pins on it, with matching numbered notes beside or under it. Simple mocks get no pins.
- **Live now**: add a real screenshot of today's screen when it is easy to take (the look file says how). Skip it when the product isn't running or the screen doesn't exist yet.

## 3. What goes on the page

- A short intro: what this decides, in plain words. Never refer to a past PR, thread or pick without saying what it was.
- One section per question, each with:
  - **Context**: the problem in one or two sentences.
  - **Real example**: a real item, screen or number from the user's data or the product, not a toy.
  - **Live now**: what the product does today.
  - **2 to 4 options** labelled A, B, C (or 1, 2, 3; A1/A2 for several screens), one marked Recommended. Each has its mock when the change is visible, one **Does** line and one **Costs** line.
  - A comment box.
- A general comment box at the bottom that says what happens once everything is picked.
- Concise: short sentences, no hint lines or captions inside mocks, no uppercase eyebrow labels, no emoji, no em dashes. The project's words, icons wherever they fit.
- Question every idea, the user's included: if an option is redundant or a simpler one exists, say so on the page.

## 4. How picks save

Load `artifact-capabilities` and publish with the `db` capability. The template's script already does all of this; keep it as is.

- One doc per question: `choice/<id>` with `{pick, note}`. Never one shared doc for all picks (only the first pick ever saves).
- Save on click. No Send button.
- Writes to the same doc go one at a time, with a 10 s timeout.
- Each section shows Saving... / Saved / Not saved: <error>.
- Load with `collection('choice').onSnapshot`; build rows once, update in place; show "Not loaded" after 10 s with no data.
- Options carry `data-q="<id>" data-opt="<X>"`, comment boxes `data-note="<id>"`, sections `data-sec="<id>"` with a `[data-status]` line. The checker relies on these.

## 4b. Done button (tells Claude without a chat message)

Picks in the store wake nobody. So every page ends with a "Done, send my picks to Claude" button:

- Declare `comments: {}` beside `db` (publish first, then declare).
- On load: `const c = await claude.use('comments')`; if null, or `await c.canSendToClaude()` is not `"available"`, show under the button: "Claude can't be reached from here: tell Claude in chat that you're done."
- On click: build one line like `Picked: q1=A, q2=C; notes: ...`, then `c.sendToClaude({anchor: await c.anchorFor(doneBtn), text})`. Show "Sent to Claude" or "Not sent (<code>). Tell Claude in chat: <line>".
- That comment wakes the cloud session that published the page (only cloud sessions can be woken). Read it with `read_comments` (its source is "page"; it carries the user's picks), reply in the thread, then build. A local session gets no wake: it must check the store, or a coordinator that published or watches the page relays it.
- In a project with a coordinator: the coordinator `watch`es each pick page and passes the Done comment to the thread that owns it.

## 5. Before you publish

1. Save the source in a scratch folder, not loose in the user's code folders.
2. `node <tools>/pick-check.mjs <file>`. Fix every failure.
3. `node <tools>/shot.mjs <file> <out.png> 1280 900 --full`, and again at `400 900`. Look at both pictures: every option renders, styles and fonts loaded, nothing overflows on a phone.
4. If the user has a review skill for their own taste (a pre-delivery self-check), run it on the page.
5. Publish, then write one test pick with `ArtifactData` (`choice/probe`), `list choice` to see it, and delete it.

## 6. After you publish

- Post the link (as a link) with one line and a TL;DR of what to pick. Notify the user when you are blocked on the picks.
- Link the page where the look file says (ticket, board).
- Picks don't wake you. Check `ArtifactData list choice` about 10, 20 and 40 minutes after publishing if you can schedule check-ins; otherwise ask whoever started you to ping you, or read the store whenever the user next writes. Then stop checking and say what it waits on.
- Keep working on the Recommended options while you wait, unless a step can't be undone.
- Once every section is picked, build. No "picked" or "build" message is needed. Building means: one ticket per picked option (or an epic for a batch) on the project's board before any code, each with the mock's own values in its plan; a tracker of every pick; and, before each PR merges, the mock and the built product side by side (frames from both) for every pick it touches. A missing or different pick blocks the merge. Port the mock's values; never reinterpret its feel. If the repo has its own build-from-picks skill, follow it.
- Comments are change requests: apply them, and still build once every section is picked.
- Save the final picks to project memory in the turn you read them.

## Sharing this skill

The skill holds no machine paths, accounts or project rules. Each person sets it up once (section 0); each project gets its own look file (section 1).
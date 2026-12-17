# Woke UI

Shared look for every woke module. Build widgets from these pieces instead of
hand-rolled Tailwind greys, so a theme change restyles everything at once.

## Themes

`theme.css` defines `--w-*` tokens on `:root`; `<html data-woke-theme>` picks a
set: `hybrid` (default), `native`, `modern`, `classic`. Users switch in
Settings → Appearance (stored in localStorage `woke.theme`).

Hybrid and Native wear the **game look** (pick S3 + T1): `theme.ts` sets
`<html data-woke-look="game">` for them and `"plain"` for Modern and Classic.
The game look is bronze frames with lit corner marks, a dark header with a gold
line that fades at both ends, titles centred between two diamonds, bevelled
buttons, the active choice pressed in, recessed fields, square chips, 2px
corners and Fontin text. `game-look.css` holds the page-wide part, `controls.css`
the controls, WPanel its frame. Any rule that wears the look is gated on
`[data-woke-look="game"]`, so Modern and Classic never change with it.

Unless the theme is `classic`, a skin layer also recolours APT's own windows
(`.widget-default-style` and the Tailwind `gray-*` utilities inside
`#overlay-window`). Only colours change, never APT logic or layout.

## Principles

Every screen is judged against the Poetools UI charter (P1-P19):
https://claude.ai/artifact/CB65QcY78n6ztJvbEbFK4j. The short version: nothing
on screen during combat unless asked, never cover globes/flasks/skills/minimap,
verdict first, every key shown, undo instead of confirm, show data age, game
art wherever the game has it, readable fonts (nothing under 11px).

## Tokens

| Group | Tokens |
| --- | --- |
| Text size | `--w-fs-xs` 11, `--w-fs-sm` 11.5, `--w-fs-md` 13, `--w-fs-lg` 15, `--w-fs-xl` 18, all times `--w-text-scale` (the Text size setting, `text-scale.ts`). No other sizes, except a one-off display number (a hero price, the price check's item name) as `calc(28px * var(--w-text-scale, 1))`. One-line controls with a fixed height multiply it too. |
| Fonts | `--w-body` the reading face (Inter; Fontin in the game look), `--w-num` Inter with tabular digits for numbers, prices, fields and key caps (use `.w-num`), `--w-small` the face for text under 13px (always Inter), `--w-label` the face of buttons, tabs, chips and group labels (Fontin small caps in the game look, never under 13px), `--w-head` Fontin small caps for titles, `--w-caps-face`/`--w-caps-case`/`--w-fs-caps` for small heading labels (uppercase 11px Inter in the plain look, 13px small caps in the game look; use all three instead of `text-transform: uppercase`), `--w-mono` JetBrains Mono for regex/code. |
| Spacing | `--w-s1`…`--w-s6` = 4, 8, 12, 16, 20, 24 px. `--w-pad` 12 is the panel's side padding. |
| Radius | `--w-r-sm` 4, `--w-r-md` 6, both 2 in the game look; `--w-r-pill` for badges only. (`--w-radius`/`--w-radius-sm` are aliases.) No literal radii. |
| Game look parts | `--w-frame`, `--w-frame-hi`, `--w-frame-lit`, `--w-frame-shadow` (bronze edges), `--w-gold`, `--w-gold-hi` (label text), `--w-bevel`, `--w-bevel-shadow`, `--w-bevel-primary`, `--w-pressed`, `--w-pressed-shadow`, `--w-well`, `--w-well-line`, `--w-well-shadow`, `--w-chip-line`, `--w-chip-ground`, `--w-chip-on`, `--w-head-ground`, `--w-gold-fade`, `--w-row-fade`, `--w-bad-line`/`-fg`/`-ground`. The plain look resets them to neutral values, so a rule using them never shows bronze in Modern or Classic. |
| Item colours | `--w-r-*` rarities, `--w-mod-crafted`, `-fractured`, `-desecrated`, `-enchant`, `-scourge`, `-pseudo`, `-corrupted`. Same in every theme. |
| Density | `--w-row-h` 28, 24 when `<html data-woke-density="compact">`. |
| Motion | `--w-dur-in` 120ms, `--w-dur-out` 80ms, `--w-ease`, `--w-rise`; all zero under reduced motion. `.w-enter` plays the open animation, `.w-flash` flashes a changed value once. |
| Icons | `--w-icon-sm/md/lg` = 16, 20, 24 px. |

## Components

| Component | Use |
| --- | --- |
| `WPanel` | Widget shell. Slots: `title`, `actions`, `banner`, `tabs`, `toolbar`, `meta`, default body (scrolls), `footer`. Props: `title`, `width`, `maxHeight`, `scroll`, `icon` (game art id/path), `updated` (ms, shows data age), `hotkey`, `busy` (refresh bar), `stale` (dims body). Inside a movable `Widget` it resizes from every edge and corner with the opposite side staying put, and the widget is drawn back on screen if it overflows (`panel-fit.ts`). Arrow keys move between rows, `/` focuses the search field. Inside a `Widget`, the first titled panel carries the window buttons (settings, delete, minimize, hide) and drags the widget; double-clicking its title minimizes, and right-clicking gives the same options plus Choose anchor corner and Reset size. |
| `WTabs` | Underlined tabs, `v-model` + `options: { value, label, count? }[]`. |
| `WSegmented` | Small segmented control (periods, modes). |
| `WField` | Text/number/search input with optional `icon` and `suffix`; Esc clears. |
| `WSelect` | Select with `options: { value, label }[]`. |
| `WButton` | `variant`: default, primary, ghost, danger; `size`: md, sm; `icon`; `href` renders a link. The look is `.w-btn` in `controls.css`; a button that can't be a WButton takes `class="w-btn"` (plus `w-btn--primary`) and keeps only its own sizing. APT's `.btn` wears the same look. |
| `WLineNum`, `WLineActs` | The shared profit line item (`line-item.ts`), for every list that adds up loot, costs or value. `WLineNum` is a number you click to change (dashed underline; `mine` shows it gold with a pin, `out` strikes it). `WLineActs` is the hover ⊘ leave out and ⋯ menu; build its `entries` with `lineMenu()` and open the same menu on right-click. The row takes `class="w-line"` (plus `w-line-out` when left out, which keeps it in place, dimmed), `lineKeys` on keydown (Enter edits, Delete leaves out), and `lineToast` after a leave out or remove for Undo. Say "Leave out" / "Count it again", never Ignore. |
| `WListItem` | Clickable list row with `sub` line and trailing `actions`; `active` highlights. |
| `WInfo` | A "?" with the explanation in a card on hover or focus (`text`). Format: the first line is a short lead; a line starting `- ` is a bullet, one per control or rule; `**Has**` bolds a name; `[[Right-click]]` or `[[Shift + Click]]` boxes keys; a blank line starts a paragraph. Keep the lead to one sentence and each bullet to one idea. Settings hints (`WSettingRow` `hint`) and module descriptions take the same format. It's a gate: `help-format.test.ts` fails a lead over 140 characters, a bullet over 130, more than 7 bullets or 560 characters, a formula, or a hover `title` over 150 (limits and rules in `help-format.ts`). Rewrite the text, don't raise a limit. Use it instead of grey paragraphs: warnings, empty states and prompts you need right then stay on screen. Not inside dock cards or game tooltips, where the mouse can't reach it, and no links in `text`, since the card takes no clicks. |
| `WSettingRow` hint | `hint` shows behind a "?" on the label. `show-hint` keeps it on screen, for what goes wrong if it's missed. |
| `WPrice` | Chaos value with the chaos/divine icon; switches to divines at 1 div unless `unit` is forced. **No price** is `:chaos="null"`: a dim "—" with the reason on hover (`none`, default `NO_PRICE` "No poe.ninja price yet"). Never write "?", "no price" or "–" by hand. **Thin market** is `thin` (true, or a longer hover): the shared "!" after the price. |
| `WThin` | The thin-market "!" on its own, after a price that isn't a `WPrice` (a text price). Hover: `THIN_MARKET` "Thin market: few poe.ninja days this week". Whether a price is thin comes from `shared/price-trust.ts` and `market/types.ts`. A verdict badge (the price check's "Thin" confidence) is a different thing and keeps its badge. |
| `WSortButton` | A saved list's sort (Regex library, Trade searches, Atlas strategies, PoB builds): the sort icon in the panel's `actions`, a menu of the list's orders, lit when not in your own order (`manual`, default `'manual'`). `v-model` the list's saved sort setting. Import by path. |
| `WSortHead` | A sortable table column heading, the same in every table: label (or the default slot, e.g. a coin), arrow on the sorted column (on the left for a right-aligned column), `@sort` on click. Props `label`, `active`, `desc`, `align`. The `th` sets `aria-sort` itself. Import by path. |
| `WRowActs` | A saved list row's buttons (SavedTree `#actions`): the one main action always on in the default slot (Copy in Regex library, Open in Trade searches and Atlas strategies, Use in PoB builds), everything else (`#hover`: Edit or Rename, Pin, Remove) over the row to its left on hover or focus, on the shaded `w-line-acts` backing, taking no room and never over the main action. A list with pins pins on **P** too (listed in its "?"). Import by path. |
| `WBackLink` | A drill-down's way back: "‹ <where it goes>" (`to`: "Runs", "Sessions") as a text link, top left of the view it replaces. `mouse` makes the mouse's back button on the window do the same while it shows. Never a bare chevron icon or a "Back" button. Import by path. |
| `WSearchField`, `WNoMatch` | A list's filter: `WSearchField` is the magnifier and "Filter <things>" (`things`; `placeholder` only when it says more, as "Filter by name, tag…"), never a funnel. When the filter leaves nothing, `WNoMatch` says 'Nothing matches "x"' with a **Clear search** button (`@clear`); its slot adds why some things never have a row. A list that is empty for another reason keeps its own `WEmpty`. Finders that jump somewhere ("Find a passive") stay plain `WField`s. Import by path. |
| `WFoldHead`, `WFoldCaret` | A fold toggle, one look: a chevron pointing right when folded, turning down when open (`WFoldCaret`). `WFoldHead` is the heading button (chevron + slot or `label`); with `fold="<key>"` it keeps its state in `ui/fold.ts` (as you left it, everywhere, across restarts), else `v-model`. A row that is itself the fold button (a day in Map history, a gear row) puts `<WFoldCaret :open>` first. Never ▾ ▸ › or `fa-caret` for a fold; dropdown carets (a menu button) are not folds. Import by path. |
| `WRateChip` | A map mod's rating, the one look on every screen: Bad (red) / Care (yellow) / Want (green), "–" not rated. Words and hovers come from `RATE_WORD` / `RATE_TITLE` / `RATE_HEAD` (group headings: Bad, Care, Want, Not rated) in `map-mods/rules.ts`. Click steps to the next rating (`@rate` gets it), right-click picks one; `clickable=false` for read-only. The row itself never cycles the rating: row click is Has / Not / Any only where the list searches (the price check strips). Import by path. |
| `WDelta` | Ratio change as a coloured percentage (`0.12` → `+12%`). |
| `WSpark` | Sparkline with area fill and endpoint, coloured by direction. |
| `WChip` | Tag or toggle chip (`clickable`, `active`); the look is `.w-chip` (`.on` when active), square small caps in the game look. |
| `WKbd` | Renders an APT shortcut string (`"Alt + M"`). |
| `WEmpty` | Empty or failed state: icon or game `art`, text, optional `actions` slot with the fix. |
| `WIcon` | Game art: `currency`, `item` (+`ns`), `mechanic` (see `MECHANIC_ICONS`) or `src`; `size` sm/md/lg; FA `fallback`. |
| `WToggle` | On/off switch, `v-model` boolean. |
| `WSkeleton` | Grey placeholder rows for a first load (`rows`, `value`). |
| `WBanner` | One-line error/warn/info above a panel's content with a fix button in `actions`. |

## Moving windows

Every window drags and keeps its spot (its `anchor`, saved with the widget): by its titled panel's header, or, with no header, by a strip marked `data-widget-drag` (the Ctrl+Space palette drags by its search bar; the input and buttons in it still click). Resize stays on the panel's edges. Exceptions, on purpose: the campaign strip (pinned to the top of the screen, beside the game's own bar) and small popovers that open beside what you clicked (menus, hover cards, the price check's side windows), which follow their anchor instead.

## Overlay layer

`OverlayLayer.vue` is mounted once (via `WokeOverlay`). Use it through:

- `openMenu(event, items)` for every right-click menu. Words and icons are the same everywhere: **Remove** (never Delete, `fas fa-trash`, key chip `Del`), Rename `fas fa-pen` (`F2`), Move to folder `fas fa-folder-open`, Duplicate `far fa-clone`. Items: `{ label, action, icon?, gameIcon?, keys?, value?, note?, checked?, danger?, disabled? }`, `{ separator: true, heading?, headingIcon? }`, or `{ switch: true, options }` for one choice with several states (every state shows, the current one lit; call `refreshMenu()` after changing it). Every row shows its icon in a framed square (lit when `checked`); a row with no `icon` gets one from its label (`menu-icons.ts`), so give one when the guess is wrong. A number the row sets goes in `value` ("My roll" + `965`), never in brackets in the label; a few dim words after the label go in `note`. Headings are gold small caps with an icon from their words. Put destructive items last after a separator. Arrow keys, Enter and Esc work.
- `toast(text, { undo?, anchor? })` after an action instead of asking "are you sure?". Shows at the bottom of `anchor` (pass the panel element) for 5 s; Ctrl+Z also undoes.
- `useCopy()` gives `{ copied, copy }` so a copy button can say "Copied" in place.

Helpers: `ago(ts)` / `freshness(ts)` (one shared clock), `gameIcon(name, ns)`.

## Title hovers

Text cut short with "…" (`.w-trunc`, Tailwind's `truncate`) shows its whole text in the same card on hover, with nothing to add. A plain `title="…"` (or `:title`) on any element shows in the app's own card (the `WInfo` card's look), under the pointer, after a short wait and at once when moving straight from one title to the next. Nothing to import: `title-tip.ts` listens once for the whole overlay. Line breaks in the title stay. An SVG shape's `<title>` child (a chart's marks and lines) shows in the same card. In the game look the card wears the panels' bronze frame and lit corners (`--w-tip-line`, `--w-tip-shadow`), as the `WInfo` card does. Use it for short labels; longer explanations go in `WInfo`. `title=""` silences a title further up, as in the browser, and `data-native-title` on an element or parent keeps the browser's own tooltip. The card never covers a `WInfo` card or the item tooltip. It loads with `page-hooks.ts`, outside startup JS.

## Item tooltip

Put `v-item-tip="{ name, type?, variant?, prices?, noPrice? }"` on a row or name to show the game-style tooltip at the cursor, with the item's text and a poe.ninja price strip. `type` is the poe.ninja row type; without it the kind comes from the name. Any market row works as is: `v-item-tip="m"`. The text lives in `public/data/tips` and loads on the first hover; rebuild it each league with `npm run gem-tips` and `npm run base-tips` (from the game's own files) and `npm run tip-data -- <league>` (unique text from poe.ninja).

Every row that names an item must have it (Guy's rule; see the repo's CLAUDE.md). Use `WItemRow` for list rows: it brings the tooltip, the item menu and the art. The directive marks its element with `data-item-tip`, and every fake-game test fails on an item name shown outside such an element (`testing/e2e/tip-audit.ts`). If you call `showTip` with an item yourself, put `data-item-tip` on the hovered element. A name that rightly has no tooltip takes `data-no-item-tip="<why>"`.

## Utility classes

`w-verdict` (a verdict strip: gold wash and small caps headline `<b>` in the game look), `w-corners` (lit corner marks on a framed window that isn't a WPanel), `w-actions` (a row of buttons: one line, middles lined up, one gap; `<span class="grow" />` pushes the rest right; a rarely used action becomes an icon button with a title, never a wrapped second line), `w-row` (grid row; set `grid-template-columns` yourself), `w-row--head`,
`w-group-label`, `w-num` (tabular mono digits), `w-dim`, `w-faint`, `w-up`,
`w-down`, `w-mono`, `w-stale`, `w-enter`, `w-flash`, `w-focusable` (keyboard-reachable row), `w-accent`, `w-trunc`, `w-icon-btn`, `w-surface`, and item colours
`w-rarity-{normal,magic,rare,unique,gem,currency,divination}`; gem names by
attribute `w-gem-{r,g,b,w}`.

## Rules

- Colours only from `--w-*` tokens; no `text-gray-*`/`bg-gray-*` in woke code.
- Prices go through `WPrice`, changes through `WDelta`.
- Hotkeys are shown with `WKbd`.
- Controls take their look from `controls.css` by class (`w-btn`, `w-chip`, `w-seg`, `w-tabs`, `w-field`, `w-select`, `w-input`, `w-toggle`, `w-kbd`), never their own colours and edges.

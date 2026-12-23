import type { PriceItem } from '../../market/types'
import type { LadderRow, TipContent } from '../../ui/tooltip/tooltip'
import type { TipModel } from '../../ui/tooltip/tip-content'

// Answers the search palette shows as cards: currency maths, countdowns, boss
// and recipe facts and the like. Each lookup is a plain function from the
// query to cards, so they can be tested without the palette.

// A line on a card. An `item` row shows that item's tooltip and price.
export interface LookupRow {
  label: string
  value?: string
  // A price in chaos, drawn as chaos or divines.
  chaos?: number | null
  // The dearest of its versions, when `chaos` is the cheapest: "50 to 2,247".
  high?: number | null
  // `content`: a tooltip of the lookup's own, for a name the item data
  // doesn't have (a map's cards).
  item?: { name: string, type?: string, content?: TipContent }
  dim?: boolean
  // `chaos` is one item's price: under 1c it reads "1 div / N". Leave it off
  // for totals (qty × each, sets, costs, profits).
  bulk?: boolean
  // A small button at the row's end.
  action?: LookupAction
  // A short dim note before the price ("1 in 22").
  note?: string
  // Named like an item but not one (a passive called like a unique): no item
  // tooltip, and this reason on it for the tooltip gate.
  notItem?: string
}

// A row of a table. A cell can carry a small second line, or a dim list of
// items, each named short with its item tooltip ("Clear" for Clear Oil): the
// tooltip gives that item's own price.
export interface LookupTableRow {
  // `level`: the gem level the row is (a gem's level table), lit while the
  // tooltip above shows that level.
  level?: number
  // `hi`: a number that steps up from the row above (a gem's level table).
  cells: Array<string | { text: string, sub?: string, items?: LookupCellItem[], hi?: boolean }>
  chaos?: number | null
  // Every tier of the row's mod, best first: a click on the row opens them
  // under it (a base's affixes, Guy 12 Dec).
  ladder?: LadderRow[]
}

// A column heading: its text, the whole wording on hover (`title`) and a
// small line under it (`sub`: the levels a gem's number steps up at).
// `pre`: a small line over the text (the part of a skill a gem line is about).
export type LookupTableHead = string | { text: string, pre?: string, title?: string, sub?: string }

export interface LookupCellItem {
  name: string
  label: string
}

// A sort switch under a list: each choice searches the query that sorts
// that way ("anoint life by name").
export interface LookupSort {
  options: Array<{ label: string, search: string, active?: boolean }>
}

// A number box on a card ("Max level", "Uses left"): it writes the search
// again with the number in it, or without it when emptied.
export interface LookupField {
  label: string
  value: number | null
  max: number
  search: (value: number | null) => string
}

export interface LookupSection {
  label?: string
  fields?: LookupField[]
  rows?: LookupRow[]
  text?: string[]
  // Columns of plain cells; the price, when given, goes in at `priceAt`.
  // `numeric`: every column after the first is numbers, set right and kept
  // on one line (a gem's level table).
  // `fold`: rows from that index on stay behind a button named `foldLabel`
  // (a gem's levels past 20).
  table?: { head: LookupTableHead[], priceAt?: number, rows: LookupTableRow[], numeric?: boolean, fold?: number, foldLabel?: string }
  // An item's own tooltip, drawn in place (a PoE 2 gem's side in Ctrl+Space).
  tip?: TipModel
  // The same tooltip at another level: the mouse wheel over it moves the level.
  tipAt?: (level: number) => TipModel
  sort?: LookupSort
}

// What a card's button does. Enter does the first one.
export type LookupAction =
  { label: string, url: string } |
  { label: string, copy: string } |
  // `keep`: the cursor stays where it is (a card's number box).
  { label: string, search: string, keep?: boolean } |
  // A trade search for a captured beast by its English name.
  { label: string, trade: string } |
  // Opens a tool by its widget type, when it's switched on.
  { label: string, tool: string } |
  // Opens one of your saved items in its tool (shared/saved-open).
  { label: string, open: { tool: string, id: string } } |
  // Opens a price check on this item text, as if it was copied in game.
  { label: string, priceCheck: string } |
  // Opens a price check on an item by its name, as the item menu's Price
  // check does (a white base, a stack, a unique by name).
  { label: string, checkItem: { name: string, namespace: string } } |
  // Searches your stash in game for this text.
  { label: string, stash: string }

export interface LookupCard {
  // Unique within the palette's results.
  id: string
  // The result list heading it goes under, such as "Answer" or "Bosses".
  group: string
  name: string
  sub: string
  // A Font Awesome class, or an image url.
  icon: string
  // The card's title when it differs from the result's name.
  title?: string
  sections: LookupSection[]
  actions: LookupAction[]
  // Hovering the result shows this item's tooltip.
  tip?: { name: string, type?: string, content?: TipContent }
  // Not an item though named like one (PoE 2's Magnum Opus notable and PoE 1's
  // unique): no item tooltip on the result, and this reason on it for the gate.
  notItem?: string
  // A card that is an item (PoE 2's item cards): the detail pane shows the
  // item buttons PoE 1's item rows have, and their keys work on it. `actions`
  // then holds what Enter does (its price check).
  item?: CardItem
}

export interface CardItem {
  name: string
  namespace: string
  // Trade site search, or null without a league.
  trade: string | null
  wiki: string
  db: string
  // The database site's name on its button ("poe2db").
  dbName: string
}

export interface LookupContext {
  // Price in chaos of a priced name, or null. Chaos Orb is always 1. Without
  // a variant: the plain row, else the cheapest variant.
  price: (name: string, variant?: string) => number | null
  // Every saved poe.ninja row, for lookups that price a kind of item.
  items: readonly PriceItem[]
  // Tools that are switched on, by widget type.
  tools: ReadonlySet<string>
  divine: number | null
  now: number
  // The league you picked, when the trade site gave its start.
  league: { name: string, startedAt: number | null } | null
  // Unidentified trade price of a rolled unique (a jewel), when looked up.
  unid?: (name: string) => number | null
}

export type Lookup = (query: string, ctx: LookupContext) => LookupCard[]

export function isImageIcon (icon: string): boolean {
  return /^(https?:|\/)/.test(icon)
}

// What PoE 2's Alt+F card (Loot2Card.vue) adds to PoE 1's pieces: where the
// item lands at each strictness (PoE 2 has a file per level, so it's read,
// not worked out from tags), its rare gear rank, and what an unidentified
// unique can be. Pure, for the tests.
import type { MatchResult } from '../match'
import type { LevelGridRow, LevelState } from '../item-panel'
import { LEVEL_NAMES } from './levels'
import { canTakeItems } from './sections'
import type { Section2, Step2 } from './sections'
import type { ItemFacts2 } from './match'
import type { FilterCondition, Visibility } from '../parse'
import type { StylePatch } from '../edits'
import { RULE_TYPE, ruleFor } from '../rules'
import type { OwnRule } from '../rules'
import { BUILD_RULE_TYPE } from '../build-rules'
import { REST, rankIn } from './gear2'

// The card's Undo and Redo (card-undo.ts) on PoE 2's card. With a filter saved
// before, a quick key saves and reloads at once, so the file is never left
// unsaved: the Undo stays up after that save, and taking a change back (or
// putting it back) saves and reloads too, as the toast's Undo does.
export interface CardUndoLike { canUndo: { readonly value: boolean }, canRedo: { readonly value: boolean }, undo: () => void, redo: () => void }
export function savingCardUndo (u: CardUndoLike, saved: () => boolean, save: () => void) {
  const step = (can: { readonly value: boolean }, go: () => void) => () => {
    if (!can.value) return
    go()
    if (saved()) save()
  }
  return { canUndo: u.canUndo, undo: step(u.canUndo, u.undo), redo: step(u.canRedo, u.redo) }
}

// The rule that takes the item, in the editor's words.
export function placeOf2 (m: MatchResult | null, sections: Section2[], rules: OwnRule[] = []): string {
  const b = m?.final?.block
  if (!b) return 'no rule (the game\'s plain label)'
  if (b.type === RULE_TYPE) return `your rule “${ruleFor(rules, b.tier)?.name ?? b.tier}”`
  if (b.type === BUILD_RULE_TYPE) return "your PoB build's rule"
  const sec = b.type ? sections.find(s => s.type === b.type) : undefined
  const step = sec?.steps.find(s => s.tier === b.tier)
  if (sec) return `${sec.name} › ${step?.name ?? b.tier}`
  return `a rule with no NeverSink tag (line ${b.line})`
}

// The item's row of the "By strictness" grid: one match per level, the file
// at that level with your changes. `undefined`: still reading; `null`: that
// level's file couldn't be read.
export function itemLevelRow (matches: Array<MatchResult | null | undefined>, sections: Section2[], rules: OwnRule[] = []): LevelGridRow | null {
  if (matches.length !== LEVEL_NAMES.length || matches.some(m => m === undefined)) return null
  const states: LevelState[] = matches.map(m => m == null ? 'off' : m.visibility === 'Hide' ? 'hidden' : 'shows')
  const titles = matches.map((m, l) => m == null
    ? `${LEVEL_NAMES[l]}: couldn't read NeverSink's file for this level`
    : `${LEVEL_NAMES[l]}: ${m.visibility === 'Hide' ? 'hidden' : 'shows'}, ${placeOf2(m, sections, rules)}`)
  return { key: 'item', label: 'This item', current: true, states, titles }
}

// The first strictness that hides it (when it shows at the one in use), for
// the line under the grid.
export function hiddenFrom (row: LevelGridRow | null, level: number): string | null {
  if (!row || row.states[level] !== 'shows') return null
  const at = row.states.findIndex((s, l) => l > level && s === 'hidden')
  return at >= 0 ? LEVEL_NAMES[at] : null
}

// A rare's rank on the Gear page: yours, else NeverSink's (T5: the rest).
export function gearRank2 (base: string, ns: Map<string, number>, mine: Record<string, number>): { rank: number, mine: boolean, ns: number } {
  const nsRank = rankIn(ns, base)
  const own = mine[base]
  return own != null ? { rank: Math.min(REST, own), mine: true, ns: nsRank } : { rank: nsRank, mine: false, ns: nsRank }
}

export interface CanBe2 {
  name: string
  chaos: number | null
}

// An unidentified unique: every unique on its base, priciest first, unpriced last.
export function canBe2 (uniques: string[], price: (name: string) => number | null): CanBe2[] {
  return uniques.map(name => ({ name, chaos: price(name) }))
    .sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1) || a.name.localeCompare(b.name))
}

// What a unique can be worth when it lies unidentified on `base`: poe.ninja's
// row for it on that base, else its row by name (Prices.ts findRowByName: a
// unique flask's plain row, never a Runemastered copy while it has another).
export interface UniqueRows2 {
  findPriceByQuery: (q: { ns: string, name: string, variant: string | undefined }) => { chaos: number } | null
  findRowByName: (ns: string, name: string) => { chaos: number } | null
}
export function uniquePrice2 (base: string, ninja: UniqueRows2): (name: string) => number | null {
  return name => (ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: base }) ?? ninja.findRowByName('UNIQUE', name))?.chaos ?? null
}

// ---- quick keys and "its own rule" ----

const RARITIES = ['Normal', 'Magic', 'Rare', 'Unique']

// What an own rule for just this item asks: its class, its base and (for
// gear) its rarity, so hiding a unique belt never hides the rare ones.
export function itemConditions2 (facts: Pick<ItemFacts2, 'itemClass' | 'rarity'>, base: string): FilterCondition[] {
  const out: FilterCondition[] = []
  if (facts.itemClass) out.push({ key: 'Class', op: '==', count: null, values: [facts.itemClass] })
  out.push({ key: 'BaseType', op: '==', count: null, values: [base] })
  if (facts.rarity && RARITIES.includes(facts.rarity)) out.push({ key: 'Rarity', op: '==', count: null, values: [facts.rarity] })
  return out
}

const sameConds = (a: FilterCondition[], b: FilterCondition[]) => JSON.stringify(a.map(c => [c.key, c.op, c.values])) === JSON.stringify(b.map(c => [c.key, c.op, c.values]))

// Your rules with one for this item: the one already there for it (made by
// an earlier key) is changed in place, never a second copy. New ones go
// first, as the Your rules page adds them. Returns the rule's id too.
export function withItemRule2 (rules: OwnRule[], nextId: number, facts: Pick<ItemFacts2, 'itemClass' | 'rarity'>, base: string, visibility: Visibility, patch: StylePatch): { rules: OwnRule[], id: number } {
  const conditions = itemConditions2(facts, base)
  const had = rules.find(r => sameConds(r.conditions, conditions))
  const name = `${base}${facts.rarity && RARITIES.includes(facts.rarity) && facts.rarity !== 'Normal' ? ` (${facts.rarity.toLowerCase()})` : ''}`
  if (had) return { rules: rules.map(r => r === had ? { ...r, on: true, visibility, patch: JSON.parse(JSON.stringify(patch)) } : r), id: had.id }
  return { rules: [{ id: nextId, name, on: true, conditions, visibility, patch: JSON.parse(JSON.stringify(patch)) }, ...rules], id: nextId }
}

// Takes back one withItemRule2, and only it: that rule as it was before (or
// gone, when the key made it), every other rule as it is now. A rule you
// deleted since stays deleted.
export function undoItemRule2 (now: OwnRule[], id: number, was: OwnRule | null): OwnRule[] {
  if (!now.some(r => r.id === id)) return now
  return was ? now.map(r => r.id === id ? was : r) : now.filter(r => r.id !== id)
}

// The steps a move can take the base to, one up (better) and one down, in
// NeverSink's order (best first). Only live steps that list bases.
export function stepNeighbours2 (sec: Section2, tier: string): { higher: Step2 | null, lower: Step2 | null } {
  const at = sec.steps.findIndex(s => s.tier === tier)
  if (at < 0) return { higher: null, lower: null }
  const ok = (s: Step2) => !s.disabled && canTakeItems(s)
  return {
    higher: sec.steps.slice(0, at).reverse().find(ok) ?? null,
    lower: sec.steps.slice(at + 1).find(ok) ?? null
  }
}

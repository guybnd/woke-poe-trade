// The Always on page (Guy's pick A1, 2026-11-29): everything Strictness and
// prices don't decide, in one list. Sections set Always, rows that always
// show (a step, a Collecting star or a supply stack set by hand, a floor
// like 6-links at Big), and on its second tab what's hidden by hand.
import { ALL_CATEGORIES, CSTEP_NAMES, kindOf, sectionMode } from './currency-weights'
import type { CStep, CurrencyItem, CurrencySettings, LootKind } from './currency-weights'

export interface AlwaysRow {
  key: string
  // An item's name, or a section's.
  name: string
  // The item's row (for its tooltip and Open), or null for a section.
  item: string | null
  cat: string
  kind: LootKind
  // What makes it always show or hide, in the editor's words.
  why: string
  step: CStep | null
  // Yours to reset; false for a section that's Always by default.
  mine: boolean
  reset: 'mode' | 'step' | 'min' | 'supply' | null
}
export interface AlwaysGroup { id: string, name: string, rows: AlwaysRow[] }

const catName = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.name ?? id

export function alwaysLists (c: Pick<CurrencySettings, 'catMode' | 'items'>, items: readonly CurrencyItem[]): { shown: AlwaysGroup[], hidden: AlwaysGroup[] } {
  const byName = new Map(items.map(it => [it.name, it]))
  const count = new Map<string, number>()
  for (const it of items) count.set(it.cat, (count.get(it.cat) ?? 0) + 1)
  const sections = (mode: 'always' | 'off'): AlwaysRow[] => ALL_CATEGORIES
    // Special gear lives on the Gear tab, where its own list is.
    .filter(x => sectionMode(c, x.id) === mode && kindOf(x.id) !== 'special')
    .map(x => {
      const mine = c.catMode?.[x.id] != null
      const n = count.get(x.id)
      return { key: `sec:${x.id}`, name: catName(x.id), item: null, cat: x.id, kind: kindOf(x.id), why: `${mine ? 'set by you' : 'by default'}${n ? ` · ${n} item${n === 1 ? '' : 's'}` : ''}`, step: null, mine, reset: mine ? 'mode' : null }
    })
  const own: AlwaysRow[] = []
  const hid: AlwaysRow[] = []
  for (const [name, e] of Object.entries(c.items ?? {})) {
    const it = byName.get(name)
    const cat = it?.cat ?? ''
    const base = { name, item: name, cat, kind: cat ? kindOf(cat) : 'currency' as LootKind, mine: true }
    if (e.step === 0) hid.push({ ...base, key: `hid:${name}`, why: 'own step: Hidden', step: null, reset: 'step' })
    else if (e.step != null) own.push({ ...base, key: `step:${name}`, why: `own step: ${CSTEP_NAMES[e.step]}`, step: e.step, reset: 'step' })
    if (e.min) own.push({ ...base, key: `min:${name}`, why: 'Collecting: every stack', step: e.min, reset: 'min' })
    if (e.supply != null) own.push({ ...base, key: `sup:${name}`, why: e.supply === 1 ? 'supply: every stack' : `supply: from ${e.supply}`, step: 1, reset: 'supply' })
  }
  // Floors a row has of its own (6-linked uniques at Big), until you price it.
  const floors: AlwaysRow[] = items
    .filter(it => it.floor && c.items?.[it.name]?.price == null)
    .map(it => ({ key: `floor:${it.name}`, name: it.name, item: it.name, cat: it.cat, kind: kindOf(it.cat), why: `at least ${CSTEP_NAMES[it.floor!]}`, step: it.floor!, mine: false, reset: null }))
  const sortRows = (l: AlwaysRow[]) => l.sort((a, b) => a.name.localeCompare(b.name))
  const groups = (list: Array<[string, string, AlwaysRow[]]>) => list.filter(([, , rows]) => rows.length).map(([id, name, rows]) => ({ id, name, rows: sortRows(rows) }))
  return {
    shown: groups([['sections', 'Sections set Always', sections('always')], ['floors', 'Floors that always show', floors], ['own', 'Rows you set', own]]),
    hidden: groups([['sections', 'Sections set Hide', sections('off')], ['own', 'Rows you hid', hid]])
  }
}

// Takes one thing back to what Strictness and prices decide.
export function resetAlways (c: Pick<CurrencySettings, 'catMode' | 'items'>, r: AlwaysRow) {
  if (r.reset === 'mode') {
    c.catMode = Object.fromEntries(Object.entries(c.catMode).filter(([k]) => k !== r.cat))
    return
  }
  if (!r.item || !r.reset) return
  const field = r.reset
  const e = Object.fromEntries(Object.entries(c.items[r.item] ?? {}).filter(([k]) => k !== field))
  const item = r.item
  const rest = Object.fromEntries(Object.entries(c.items).filter(([n]) => n !== item))
  c.items = Object.keys(e).length ? { ...rest, [item]: e } : rest
}

export const alwaysCount = (l: readonly AlwaysGroup[]): number => l.reduce((a, g) => a + g.rows.length, 0)

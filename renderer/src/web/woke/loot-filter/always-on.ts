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
  reset: 'mode' | 'step' | 'min' | 'supply' | 'offBy' | 'rulers' | null
  // Its page can be opened from here (not special gear, nor an item the
  // priced list doesn't have).
  open: boolean
}
export interface AlwaysGroup { id: string, name: string, rows: AlwaysRow[] }

const catName = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.name ?? id

const PAGE_NAME: Record<string, string> = { currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', league: 'League items', uniques: 'Uniques', gems: 'Gems', maps: 'Maps', jewels: 'Jewels', flasks: 'Flasks', special: 'Special gear' }
const STEP_WORD = ['', 'Small', 'Normal', 'Decent', 'Big']
export function alwaysLists (c: Pick<CurrencySettings, 'catMode' | 'items'> & Partial<Pick<CurrencySettings, 'offBy' | 'rulers'>>, items: readonly CurrencyItem[]): { shown: AlwaysGroup[], hidden: AlwaysGroup[] } {
  const byName = new Map(items.map(it => [it.name, it]))
  const count = new Map<string, number>()
  for (const it of items) count.set(it.cat, (count.get(it.cat) ?? 0) + 1)
  const sections = (mode: 'always' | 'off'): AlwaysRow[] => ALL_CATEGORIES
    // Special gear lives on the Gear tab, where its own list is.
    .filter(x => sectionMode(c, x.id) === mode && kindOf(x.id) !== 'special')
    .map(x => {
      const mine = c.catMode?.[x.id] != null
      const n = count.get(x.id)
      return { key: `sec:${x.id}`, name: catName(x.id), item: null, cat: x.id, kind: kindOf(x.id), why: `${mine ? 'set by you' : 'by default'}${n ? ` · ${n} item${n === 1 ? '' : 's'}` : ''}`, step: null, mine, reset: mine ? 'mode' : null, open: true }
    })
  const own: AlwaysRow[] = []
  const hid: AlwaysRow[] = []
  for (const [name, e] of Object.entries(c.items ?? {})) {
    const it = byName.get(name)
    const cat = it?.cat ?? ''
    const kind: LootKind = cat ? kindOf(cat) : 'currency'
    const base = { name, item: name, cat, kind, mine: true, open: !!cat && kind !== 'special' }
    // A step of its own wins over everything else on the row.
    if (e.step === 0) { hid.push({ ...base, key: `hid:${name}`, why: 'own step: Hidden', step: null, reset: 'step' }); continue }
    if (e.step != null) { own.push({ ...base, key: `step:${name}`, why: `own step: ${CSTEP_NAMES[e.step]}`, step: e.step, reset: 'step' }); continue }
    const off = cat !== '' && sectionMode(c, cat) === 'off'
    if (e.min) own.push({ ...base, key: `min:${name}`, why: 'Collecting: every stack', step: e.min, reset: 'min' })
    // A supply under an Off section only shows at 1 (every stack).
    if (e.supply != null && (!off || e.supply === 1)) own.push({ ...base, key: `sup:${name}`, why: e.supply === 1 ? 'supply: every stack' : `supply: from ${e.supply}`, step: 1, reset: 'supply' })
  }
  // Floors a row has of its own (6-linked uniques at Big), one row per
  // section: they hold until you set its price, step or Collecting, or turn
  // the section Off.
  const floorBy = new Map<string, { step: CStep, n: number }>()
  for (const it of items) {
    const e = c.items?.[it.name]
    if (!it.floor || e?.price != null || e?.step != null || e?.min || sectionMode(c, it.cat) === 'off') continue
    const f = floorBy.get(it.cat)
    if (f) f.n++
    else floorBy.set(it.cat, { step: it.floor, n: 1 })
  }
  const floors: AlwaysRow[] = [...floorBy].map(([cat, f]) => ({ key: `floor:${cat}`, name: catName(cat), item: null, cat, kind: kindOf(cat), why: `at least ${CSTEP_NAMES[f.step]} · ${f.n} row${f.n === 1 ? '' : 's'}`, step: f.step, mine: false, reset: null, open: kindOf(cat) !== 'special' }))
  // Pages and sections that set their own steps or ruler, over All loot's.
  const ownSteps: AlwaysRow[] = []
  const known = (k: string) => k in PAGE_NAME || ALL_CATEGORIES.some(x => x.id === k)
  const page = (k: string) => k in PAGE_NAME && !ALL_CATEGORIES.some(x => x.id === k)
  for (const [k, list] of Object.entries(c.offBy ?? {})) {
    if (k === 'all' || !known(k)) continue
    const kind = page(k) ? k as LootKind : kindOf(k)
    ownSteps.push({ key: `off:${k}`, name: page(k) ? `${PAGE_NAME[k]} page` : catName(k), item: null, cat: page(k) ? '' : k, kind, why: list.length ? `own steps: ${list.map(s => STEP_WORD[s]).join(', ')} off` : 'own steps: all on', step: null, mine: true, reset: 'offBy', open: kind !== 'special' })
  }
  for (const k of Object.keys(c.rulers ?? {})) {
    if (!known(k)) continue
    const kind = page(k) ? k as LootKind : kindOf(k)
    ownSteps.push({ key: `ruler:${k}`, name: page(k) ? `${PAGE_NAME[k]} page` : catName(k), item: null, cat: page(k) ? '' : k, kind, why: 'own ruler', step: null, mine: true, reset: 'rulers', open: kind !== 'special' })
  }
  const sortRows = (l: AlwaysRow[]) => l.sort((a, b) => a.name.localeCompare(b.name))
  const groups = (list: Array<[string, string, AlwaysRow[]]>) => list.filter(([, , rows]) => rows.length).map(([id, name, rows]) => ({ id, name, rows: sortRows(rows) }))
  return {
    shown: groups([['sections', 'Sections set Always', sections('always')], ['floors', 'Floors that always show', floors], ['own', 'Rows you set', own], ['ownsteps', 'Their own steps or ruler', ownSteps]]),
    hidden: groups([['sections', 'Sections set Hide', sections('off')], ['own', 'Rows you hid', hid]])
  }
}

// Takes one thing back to what Strictness and prices decide.
export function resetAlways (c: Pick<CurrencySettings, 'catMode' | 'items'> & Partial<Pick<CurrencySettings, 'offBy' | 'rulers'>>, r: AlwaysRow) {
  if (r.reset === 'offBy' || r.reset === 'rulers') {
    const k = r.key.slice(r.key.indexOf(':') + 1)
    if (r.reset === 'offBy') c.offBy = Object.fromEntries(Object.entries(c.offBy ?? {}).filter(([x]) => x !== k))
    else c.rulers = Object.fromEntries(Object.entries(c.rulers ?? {}).filter(([x]) => x !== k))
    return
  }
  if (r.reset === 'mode') {
    c.catMode = Object.fromEntries(Object.entries(c.catMode ?? {}).filter(([k]) => k !== r.cat))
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
// What you set yourself, for the rail's count.
export const mineCount = (l: { shown: readonly AlwaysGroup[], hidden: readonly AlwaysGroup[] }): number => [...l.shown, ...l.hidden].reduce((a, g) => a + g.rows.filter(r => r.mine).length, 0)

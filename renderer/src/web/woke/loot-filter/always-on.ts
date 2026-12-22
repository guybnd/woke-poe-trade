// The Always on page (Guy's pick A1, 2026-11-29): everything Strictness and
// prices don't decide, in one list. Sections set Always, rows that always
// show (a step, a Collecting star or a supply stack set by hand, a floor
// like 6-links at Big), and on its second tab what's hidden by hand.
// Shown by page with a reason icon per row (Guy's tidy-up C, 2026-11-30).
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { ALL_CATEGORIES, CSTEP_NAMES, kindOf, sectionMode } from './currency-weights'
import type { CStep, CurrencyItem, CurrencySettings, LootKind } from './currency-weights'

// Why a row is on the page: a section Always (or Hide) by default, something
// you set, a floor a row has of its own, or a page or section with its own
// steps or ruler.
export type AlwaysReason = 'default' | 'mine' | 'floor' | 'steps'
export interface AlwaysRow {
  key: string
  // An item's name, or a section's.
  name: string
  // The item's row (for its tooltip and Open), or null for a section.
  item: string | null
  cat: string
  kind: LootKind
  // What makes it always show or hide, in the editor's words (its hover).
  why: string
  step: CStep | null
  // Yours to reset; false for a section that's Always by default.
  mine: boolean
  reset: 'mode' | 'step' | 'min' | 'supply' | 'offBy' | 'rulers' | null
  // Its page can be opened from here (not special gear, nor an item the
  // priced list doesn't have).
  open: boolean
  reason: AlwaysReason
  // The art its icon shows (a section's own art, or the item's base).
  art: string | null
  // How many items a section holds, shown as a number on the row.
  count: number | null
}
export interface AlwaysGroup { id: string, name: string, rows: AlwaysRow[] }

const catOf = (id: string) => ALL_CATEGORIES.find(x => x.id === id)
const catName = (id: string) => catOf(id)?.name ?? id
const artOf = (it: CurrencyItem | undefined, name: string) => it?.bt ?? it?.bts?.[0] ?? name

export const PAGE_NAME: Record<string, string> = { currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', league: 'League items', uniques: 'Uniques', gems: 'Gems', maps: 'Maps', jewels: 'Jewels', flasks: 'Flasks', special: 'Special gear' }
// The rail's art for a page, for its group header and a page's own steps.
export const PAGE_ART: Record<string, string> = { currency: 'Chaos Orb', gold: 'Gold', fragments: 'Fragment of the Phoenix', cards: 'The Doctor', league: 'Expedition Logbook', uniques: 'Headhunter', gems: 'Enlighten Support', maps: 'Map', jewels: 'Large Cluster Jewel', flasks: 'Divine Life Flask' }
const STEP_WORD = ['', 'Small', 'Normal', 'Decent', 'Big']
const items$ = (n: number, w: string) => `${n} ${w}${n === 1 ? '' : 's'}`
export function alwaysLists (c: Pick<CurrencySettings, 'catMode' | 'items'> & Partial<Pick<CurrencySettings, 'offBy' | 'rulers'>>, items: readonly CurrencyItem[]): { shown: AlwaysGroup[], hidden: AlwaysGroup[] } {
  const byName = new Map(items.map(it => [it.name, it]))
  const count = new Map<string, number>()
  for (const it of items) count.set(it.cat, (count.get(it.cat) ?? 0) + 1)
  const sections = (mode: 'always' | 'off'): AlwaysRow[] => ALL_CATEGORIES
    // Special gear lives on the Gear tab, where its own list is.
    .filter(x => sectionMode(c, x.id) === mode && kindOf(x.id) !== 'special')
    .map(x => {
      const mine = c.catMode?.[x.id] != null
      const n = count.get(x.id) ?? null
      const what = mode === 'always' ? 'Always' : 'Hide'
      return { key: `sec:${x.id}`, name: catName(x.id), item: null, cat: x.id, kind: kindOf(x.id), why: `${mine ? `You set this section ${what}` : `${what} by default`}${n ? ` · ${items$(n, 'item')}` : ''}`, step: null, mine, reset: mine ? 'mode' : null, open: true, reason: mine ? 'mine' : 'default', art: x.art, count: n }
    })
  const own: AlwaysRow[] = []
  const hid: AlwaysRow[] = []
  for (const [name, e] of Object.entries(c.items ?? {})) {
    const it = byName.get(name)
    const cat = it?.cat ?? ''
    const kind: LootKind = cat ? kindOf(cat) : 'currency'
    const base = { name, item: name, cat, kind, mine: true, open: !!cat && kind !== 'special', reason: 'mine' as const, art: artOf(it, name), count: null }
    // A step of its own wins over everything else on the row.
    if (e.step === 0) { hid.push({ ...base, key: `hid:${name}`, why: 'You hid it: its step is Hidden', step: null, reset: 'step' }); continue }
    if (e.step != null) { own.push({ ...base, key: `step:${name}`, why: `You set its step: ${CSTEP_NAMES[e.step]}`, step: e.step, reset: 'step' }); continue }
    const off = cat !== '' && sectionMode(c, cat) === 'off'
    if (e.min) own.push({ ...base, key: `min:${name}`, why: 'Collecting: every stack', step: e.min, reset: 'min' })
    // A supply under an Off section only shows at 1 (every stack).
    if (e.supply != null && (!off || e.supply === 1)) own.push({ ...base, key: `sup:${name}`, why: e.supply === 1 ? 'Always show (pinned): every stack' : `Supply: from ${e.supply}`, step: 1, reset: 'supply' })
  }
  // Floors a row has of its own (6-linked uniques at Big, fractured jewels
  // at Decent), one row per section: they hold until you set its price, step
  // or Collecting, or turn the section Off. Named by the row it floors when
  // there's one (Guy: "Cluster jewels" read like every cluster jewel).
  const floorBy = new Map<string, { step: CStep, rows: CurrencyItem[] }>()
  for (const it of items) {
    const e = c.items?.[it.name]
    if (!it.floor || e?.price != null || e?.step != null || e?.min || sectionMode(c, it.cat) === 'off') continue
    const f = floorBy.get(it.cat)
    if (f) f.rows.push(it)
    else floorBy.set(it.cat, { step: it.floor, rows: [it] })
  }
  const floors: AlwaysRow[] = [...floorBy].map(([cat, f]) => {
    const one = f.rows.length === 1 ? f.rows[0] : null
    return { key: `floor:${cat}`, name: one ? one.name : catName(cat), item: one ? one.name : null, cat, kind: kindOf(cat), why: `Shows at least ${CSTEP_NAMES[f.step]}${f.rows.every(r => r.floorTo === 4) ? ' up to Very strict' : ''}, even with that step turned off${one ? '' : ` · ${items$(f.rows.length, 'row')}`}`, step: f.step, mine: false, reset: null, open: kindOf(cat) !== 'special', reason: 'floor', art: one ? artOf(one, one.name) : catOf(cat)?.art ?? null, count: one ? null : f.rows.length }
  })
  // Pages and sections that set their own steps or ruler, over All loot's.
  const ownSteps: AlwaysRow[] = []
  const known = (k: string) => k in PAGE_NAME || ALL_CATEGORIES.some(x => x.id === k)
  const page = (k: string) => k in PAGE_NAME && !ALL_CATEGORIES.some(x => x.id === k)
  const stepRow = (k: string, key: string, why: string, reset: 'offBy' | 'rulers'): AlwaysRow => {
    const kind = page(k) ? k as LootKind : kindOf(k)
    return { key, name: page(k) ? `${PAGE_NAME[k]} page` : catName(k), item: null, cat: page(k) ? '' : k, kind, why, step: null, mine: true, reset, open: kind !== 'special', reason: 'steps', art: page(k) ? PAGE_ART[k] ?? null : catOf(k)?.art ?? null, count: null }
  }
  for (const [k, list] of Object.entries(c.offBy ?? {})) {
    if (k === 'all' || !known(k)) continue
    ownSteps.push(stepRow(k, `off:${k}`, list.length ? `Custom steps: ${list.map(s => STEP_WORD[s]).join(', ')} off` : 'Custom steps: all on', 'offBy'))
  }
  for (const k of Object.keys(c.rulers ?? {})) {
    if (!known(k)) continue
    ownSteps.push(stepRow(k, `ruler:${k}`, 'Custom step prices', 'rulers'))
  }
  const sortRows = (l: AlwaysRow[]) => l.sort((a, b) => a.name.localeCompare(b.name))
  const groups = (list: Array<[string, string, AlwaysRow[]]>) => list.filter(([, , rows]) => rows.length).map(([id, name, rows]) => ({ id, name, rows: sortRows(rows) }))
  return {
    shown: groups([['sections', 'Sections set Always', sections('always')], ['floors', 'Floors that always show', floors], ['own', 'Rows you set', own], ['ownsteps', 'Their own steps or ruler', ownSteps]]),
    hidden: groups([['sections', 'Sections set Hide', sections('off')], ['own', 'Rows you hid', hid]])
  }
}

// The lists for a store's settings, worked out once for the places that count
// them as the Loot tab opens (the rail, the page, the Strictness slider).
type Lists = ReturnType<typeof alwaysLists>
interface AlwaysConfig { presets: { currency: CurrencySettings } }
const kept = new WeakMap<object, { config: AlwaysConfig, lists: ComputedRef<Lists> }>()
export function alwaysOf (store: { currencyItems: { value: readonly CurrencyItem[] } }, config: AlwaysConfig): ComputedRef<Lists> {
  const last = kept.get(store)
  if (last?.config === config) return last.lists
  const lists = computed(() => alwaysLists(config.presets.currency, store.currencyItems.value))
  kept.set(store, { config, lists })
  return lists
}

// The rail's page order, for the page's groups.
const PAGE_ORDER: LootKind[] = ['currency', 'gold', 'fragments', 'cards', 'league', 'uniques', 'gems', 'maps', 'jewels', 'flasks', 'special']
export interface PageGroup { kind: LootKind, name: string, art: string | null, rows: AlwaysRow[] }
// Guy's tidy-up C: rows by the page they live on, in the rail's order, with
// own-steps rows left out (they fold into one row, O1). `only` keeps what you
// set; `q` matches a row's name.
export function byPage (lists: readonly AlwaysGroup[], opt: { only?: boolean, q?: string } = {}): { pages: PageGroup[], steps: AlwaysRow[] } {
  const q = opt.q?.trim().toLowerCase() ?? ''
  const keep = (r: AlwaysRow) => (!opt.only || r.mine) && (!q || r.name.toLowerCase().includes(q))
  // The fold ignores the filter box: its Reset all always means all of them.
  const steps = lists.filter(g => g.id === 'ownsteps').flatMap(g => g.rows).filter(r => !opt.only || r.mine)
  const rows = lists.filter(g => g.id !== 'ownsteps').flatMap(g => g.rows).filter(keep)
  const pages = PAGE_ORDER
    .map(kind => ({ kind, name: PAGE_NAME[kind], art: PAGE_ART[kind] ?? null, rows: rows.filter(r => r.kind === kind) }))
    .filter(p => p.rows.length)
  return { pages, steps }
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
// What you set yourself on one tab (K2: the tab's gold "yours" part).
export const mineIn = (l: readonly AlwaysGroup[]): number => l.reduce((a, g) => a + g.rows.filter(r => r.mine).length, 0)

// Inline changes (Guy's 2C, 2026-11-30): a section's mode, or an item's own
// step, set from the Always on page. Back to the default drops the entry.
export function setSectionMode (c: Pick<CurrencySettings, 'catMode'>, cat: string, mode: string) {
  const next = Object.fromEntries(Object.entries(c.catMode ?? {}).filter(([k]) => k !== cat))
  if (mode !== sectionMode({ catMode: {} }, cat)) next[cat] = mode as CurrencySettings['catMode'][string]
  c.catMode = next
}
export function setItemStep (c: Pick<CurrencySettings, 'items'>, name: string, step: CStep | null) {
  const rest = Object.fromEntries(Object.entries(c.items ?? {}).filter(([n]) => n !== name))
  const e = Object.fromEntries(Object.entries(c.items?.[name] ?? {}).filter(([k]) => k !== 'step'))
  if (step != null) e.step = step
  c.items = Object.keys(e).length ? { ...rest, [name]: e as CurrencySettings['items'][string] } : rest
}
export const isSection = (r: AlwaysRow) => r.key.startsWith('sec:')
export const isStepRow = (r: AlwaysRow) => r.key.startsWith('step:') || r.key.startsWith('hid:')

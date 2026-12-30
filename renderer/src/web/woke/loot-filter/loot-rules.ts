// Turns priced rows into filter rules: each pile's step and look, the Hide or
// Faint under the line, and the levelling floors. Where the rules go in the
// file is currency-weights.ts.
import { CSTEP_NAMES, CURRENCY_TYPE } from './currency-settings'
import type { CStep, CurrencySettings, ItemEdit } from './currency-settings'
import { applyStyle, readStyle } from './edits'
import type { StylePatch } from './edits'
import { act, cond, copyActions, copyConds } from './filter-parts'
import { LV_GEMS_UNTIL, gateConds, lvConds, lvCurrencyOf } from './levelling'
import { pushTo } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { TABLET_CAT, catColour, currencyActions, currencyLook, faintLook, rarityTextOn } from './loot-looks'
import { sectionMode } from './loot-sections'
import { forcedHidden, lookCat, offSteps, pileSteps, stacksFor } from './loot-steps'
import type { FilterBlock, FilterCondition } from './parse'
import { tuning } from './tuning'
import { UNIQUE_CLS } from './unique-classes'

export interface CurrencyCompiled {
  blocks: FilterBlock[]
  items: CurrencyItem[]
  chars: number
}

// Every edit rebuilds the whole filter, and the Loot tab's big compiles come
// out the same after an edit anywhere else (a Gear page click): they took
// over half of each rebuild. Not the uniques' compile: its key (every base's
// uniques) costs about what compiling it does. The last few are kept by a hash of what went in
// (settings, items, options), and each call hands out its own copy, since
// later steps change blocks in place.
const COMPILE_KEEP = 8
const compiledKept = new Map<string, CurrencyCompiled>()
function hash53 (s: string): number {
  let h1 = 0xdeadbeef
  let h2 = 0x41c6ce57
  for (let i = 0; i < s.length; i++) {
    const ch = s.charCodeAt(i)
    h1 = Math.imul(h1 ^ ch, 2654435761)
    h2 = Math.imul(h2 ^ ch, 1597334677)
  }
  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909)
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909)
  return 4294967296 * (2097151 & h2) + (h1 >>> 0)
}
const copyBlock = (b: FilterBlock): FilterBlock => ({
  ...b,
  conditions: copyConds(b.conditions),
  actions: copyActions(b.actions),
  raw: [...b.raw],
  ...(b.unlooked ? { unlooked: copyActions(b.unlooked) } : {})
})
export function compileCurrencyKept (cfg: CurrencySettings, items: CurrencyItem[], opts: Parameters<typeof compileCurrency>[2] = {}): CurrencyCompiled {
  // The tuning's numbers change the compile too (tuning.ts).
  const json = JSON.stringify([tuning(), cfg, items, opts], (_k, v: unknown) => v instanceof Set ? [...v] : v instanceof Map ? [...v] : v)
  const key = `${json.length}:${hash53(json)}`
  const kept = compiledKept.get(key)
  if (kept) {
    compiledKept.delete(key)
    compiledKept.set(key, kept)
    return { blocks: kept.blocks.map(copyBlock), items, chars: kept.chars }
  }
  const out = compileCurrency(cfg, items, opts)
  // Kept as a copy: the blocks handed out share their conditions with the items.
  compiledKept.set(key, { blocks: out.blocks.map(copyBlock), items: [], chars: out.chars })
  if (compiledKept.size > COMPILE_KEEP) compiledKept.delete(compiledKept.keys().next().value!)
  return out
}
// Tests: compile everything fresh again, and how many compiles are kept.
export function forgetCompiled (): void { compiledKept.clear() }
export const compiledKeptCount = () => compiledKept.size

// The section a shown block is for (rarityText).
const catOf = new WeakMap<FilterBlock, string>()
const ownText = new WeakSet<FilterBlock>()
export function block (step: CStep, conds: FilterCondition[], note: string, look?: ItemEdit['look'], cat?: string, ownColour = false): FilterBlock {
  const b = {
    kind: 'block',
    index: -1,
    line: 1,
    visibility: step === 0 ? 'Hide' : 'Show',
    disabled: false,
    comment: `$type->${CURRENCY_TYPE} $tier->s${step} woke: currency weights, ${CSTEP_NAMES[step].toLowerCase()}${note ? `: ${note}` : ''}`,
    type: CURRENCY_TYPE,
    tier: `s${step}`,
    conditions: conds,
    actions: currencyActions(step),
    continue: false,
    section: '[[0051]] Currency weights (woke)',
    subsection: '',
    raw: [],
    dirty: true,
    added: true
  } as FilterBlock
  if (look && step > 0 && Object.keys(look).length) applyStyle(b, look)
  // A gold pile with no gold sound plays no drop sound either.
  if (cat === 'gold' && step > 0 && !b.actions.some(x => x.key.includes('AlertSound') || x.key === 'DisableDropSound')) b.actions = [...b.actions, act('DisableDropSound', 'True')]
  if (cat) catOf.set(b, cat)
  if (ownColour) ownText.add(b)
  return b
}

// Text says the rarity (rarityTextOn): the rules that leave it to the game.
function rarityText (blocks: FilterBlock[], cfg: Pick<CurrencySettings, 'cats'> & Partial<Pick<CurrencySettings, 'palette'>>): void {
  for (const b of blocks) {
    const cat = catOf.get(b)
    // Tink keeps its red text.
    if (!cat || b.visibility !== 'Show' || ownText.has(b) || !rarityTextOn(Number(b.tier?.slice(1)) as CStep, cat, cfg)) continue
    b.actions = b.actions.filter(x => x.key !== 'SetTextColor')
  }
}

// A step turned off hides its piles, but they keep that step's colours and
// size, quiet (no sound, beam or map icon), so holding Alt shows them
// labelled as they would be. No extra rules.
function offBlock (step: CStep, conds: FilterCondition[], note: string, look: StylePatch): FilterBlock {
  const b = block(0, conds, note)
  applyStyle(b, { fontSize: readStyle(currencyActions(step)).fontSize, ...look, sound: null, effect: null, icon: null })
  return b
}

function faintBlock (conds: FilterCondition[], cat: string, rgb: readonly number[]): FilterBlock {
  const b = block(1, conds, '')
  b.tier = 'faint'
  b.comment = `$type->${CURRENCY_TYPE} $tier->faint woke: currency weights, faint: ${cat}`
  b.actions = [act('SetFontSize', 20), act('DisableDropSound', 'True')]
  applyStyle(b, faintLook(rgb))
  return b
}

// A gem band's thresholds, from its conditions (null for other items).
function bandOfConds (it: CurrencyItem): { level: number, quality: number, corrupted: boolean, trans: boolean } | null {
  if (it.type !== 'gems' || !it.conds) return null
  const num = (key: string) => Number(it.conds!.find(x => x.key === key)?.values[0] ?? 0)
  return { level: num('GemLevel'), quality: num('Quality'), corrupted: it.conds.some(x => x.key === 'Corrupted'), trans: !it.conds.some(x => x.key === 'TransfiguredGem') }
}

// An item's own conditions as a key.
const condKey = (it: CurrencyItem): string => it.conds ? JSON.stringify(it.conds) : ''
const basesOf = (list: CurrencyItem[]): string[] => list.flatMap(i => i.bts ?? [i.bt ?? i.name])
// An item of a whole class (charts, Sanctum research) names no BaseType.
function btCond (list: CurrencyItem[]): FilterCondition[] {
  const v = [...new Set(basesOf(list))].sort()
  return v.length ? [cond('BaseType', '==', v)] : []
}
// No class (gold, whose BaseType is its own): no Class condition.
const clsCond = (list: CurrencyItem[]): FilterCondition[] => list[0]?.cls === UNIQUE_CLS
  ? [cond('Rarity', '', ['Unique'])]
  : list.some(i => !i.cls) ? [] : [cond('Class', '==', [...new Set(list.flatMap(i => i.cls.split('|')))].sort())]
// What the rules cost in the file, about.
export const charsOf = (blocks: FilterBlock[]): number =>
  blocks.reduce((n, b) => n + 160 + b.conditions.reduce((m, x) => m + x.key.length + 12 + x.values.reduce((k, v) => k + v.length + 3, 0), 0), 0)

// A levelling floor (levelling.ts): below maps these items show at least at
// `step` (`stack`+ one louder). `names` null: every item of the compile.
export interface LvFloor { step: CStep, conds: FilterCondition[], names: Set<string> | null, stack?: Map<string, number> }

export function compileCurrency (cfg: CurrencySettings, items: CurrencyItem[], opts: { faint?: boolean, floors?: FilterBlock[], lvl?: LvFloor[] } = {}): CurrencyCompiled {
  const blocks: FilterBlock[] = []
  const stacks = new Map(items.map(it => [it.name, stacksFor(it, cfg)]))
  const area = gateConds(cfg)
  // The conditions of a rule for these rows (which share their own ones).
  const condsOf = (list: CurrencyItem[], own = list[0].conds ?? []) => [...area, ...clsCond(list), ...btCond(list), ...own]
  const steps = (it: CurrencyItem) => pileSteps(stacks.get(it.name)!, offSteps(it, cfg))
  // A gem band hidden by an Off step also matches the narrower bands of its
  // gem (Arc 1 catches Arc 21/20): a narrower band that shows gets its rule
  // again just above the Hide, so it keeps its own step.
  const rescued = new Set<string>()
  // Each gem band's thresholds once, by base: a rescue only looks at bands
  // of the same gem (it ran over every item for every hidden one).
  const bands = new Map<CurrencyItem, NonNullable<ReturnType<typeof bandOfConds>>>()
  const bandsByBt = new Map<string | undefined, CurrencyItem[]>()
  for (const it of items) {
    const b = bandOfConds(it)
    if (!b) continue
    bands.set(it, b)
    pushTo(bandsByBt, it.bt, it)
  }
  // Band `b` only takes gems band `a` takes too.
  const inBand = (b: CurrencyItem, a: CurrencyItem) => {
    const [x, y] = [bands.get(b)!, bands.get(a)!]
    return x.level >= y.level && x.quality >= y.quality && (x.corrupted || !y.corrupted) && x.trans === y.trans
  }
  const rescue = (list: CurrencyItem[], step: CStep = 5) => {
    for (const it of list) {
      if (!bands.has(it)) continue
      for (const n of bandsByBt.get(it.bt) ?? []) {
        if (n === it || rescued.has(`${it.name}|${n.name}`) || forcedHidden(n, cfg)) continue
        if (!inBand(n, it)) continue
        const top = steps(n)[0]
        // A louder one's rule is above the Hide already.
        if (!top || top[2] || top[0] > step) continue
        rescued.add(`${it.name}|${n.name}`)
        const look = cfg.items[n.name]?.look
        blocks.push(block(top[0], condsOf([n]), `${n.name}, above ${it.name}`, { ...currencyLook(top[0], lookCat(n, cfg), cfg, n.name), ...look }, lookCat(n, cfg)))
      }
    }
  }
  // A band you set quieter than a wider band of its gem would meet that one's
  // louder rule first (Enlighten 3 set to Small, under Enlighten 1 at Beam):
  // it goes above everything, under its own narrower bands that are louder.
  const handSetBands = (): FilterBlock[] => {
    const out: FilterBlock[] = []
    const done = new Set<CurrencyItem>()
    const own = (it: CurrencyItem) => cfg.items[it.name]?.step != null
    const stepOf = (it: CurrencyItem): CStep => { const top = forcedHidden(it, cfg) ? undefined : steps(it)[0]; return !top || top[2] ? 0 : top[0] }
    // What a gem on this band shows at: its own step, or a wider band's louder one.
    const shownAt = (it: CurrencyItem): CStep => own(it) || forcedHidden(it, cfg) ? stepOf(it) : Math.max(...bandsByBt.get(it.bt)!.filter(w => inBand(it, w) && !own(w)).map(stepOf)) as CStep
    const put = (it: CurrencyItem, step: CStep) => {
      if (done.has(it)) return
      done.add(it)
      const look = cfg.items[it.name]?.look
      out.push(block(step, condsOf([it]), `${it.name}, ${own(it) ? 'set by hand' : 'above a band set by hand'}`, step ? { ...currencyLook(step, it.cat, cfg, it.name), ...look } : undefined, it.cat, !!look?.text))
    }
    const set = [...bands.keys()].filter(it => own(it) && bandsByBt.get(it.bt)!.some(w => w !== it && inBand(it, w) && (stepOf(w) > stepOf(it) || (cfg.items[w.name]?.look && stepOf(w) > 0))))
    // The narrowest first.
    const size = (it: CurrencyItem) => { const b = bands.get(it)!; return b.level + b.quality + Number(b.corrupted) }
    for (const it of set.sort((a, b) => size(b) - size(a))) {
      const louder = bandsByBt.get(it.bt)!.filter(n => n !== it && inBand(n, it)).map(n => [n, shownAt(n)] as const).filter(([, s]) => s > stepOf(it))
      for (const [n, s] of louder.sort((a, b) => b[1] - a[1])) put(n, s)
      put(it, stepOf(it))
    }
    return out
  }
  // Items with their own look get rules of their own, first.
  for (const it of items) {
    const own = cfg.items[it.name]?.look
    if (!own) continue
    for (const [s, k, hidden] of steps(it)) {
      const conds = condsOf([it])
      const pile = k > 1 ? `, ${k}+` : ''
      const cat = lookCat(it, cfg)
      const look = { ...currencyLook(s, cat, cfg, it.name), ...own }
      if (k > 1) conds.push(cond('StackSize', '>=', [k]))
      if (hidden) {
        rescue([it])
        blocks.push(offBlock(s, conds, `${it.name}, ${CSTEP_NAMES[s]} off${pile}`, look))
      } else blocks.push(block(s, conds, `${it.name}, own look${pile}`, look, cat, !!own.text))
    }
  }
  // The rest grouped: loudest first (the first rule that matches wins, so a
  // big pile meets its louder rule before a quieter one), then by stack.
  const groups = new Map<string, { step: CStep, k: number, cat: string, look: string, hidden: boolean, list: CurrencyItem[] }>()
  for (const it of items) {
    if (cfg.items[it.name]?.look) continue
    for (const [s, k, hidden] of steps(it)) {
      // Tablets: a rule per base, each in its mechanic's colour.
      const as = lookCat(it, cfg)
      const key = `${s}|${k}|${it.cat}|${as}|${hidden ? 'off' : ''}|${condKey(it)}|${it.cat === TABLET_CAT ? it.name : ''}`
      const g = groups.get(key) ?? { step: s, k, cat: it.cat, look: as, hidden, list: [] }
      g.list.push(it)
      groups.set(key, g)
    }
  }
  for (const g of [...groups.values()].sort((x, y) => y.step - x.step || y.k - x.k)) {
    const conds = condsOf(g.list)
    const look = currencyLook(g.step, g.look, cfg, g.list[0].name)
    if (g.k > 1) conds.push(cond('StackSize', '>=', [g.k]))
    const note = [g.cat, g.hidden ? `${CSTEP_NAMES[g.step]} off` : g.look !== g.cat ? 'can be a cheap one' : '', g.k > 1 ? `${g.k}+` : ''].filter(Boolean).join(', ')
    if (g.hidden) {
      rescue(g.list, g.step)
      blocks.push(offBlock(g.step, conds, note, look))
    } else blocks.push(block(g.step, conds, note, look, g.look))
  }
  // What was hidden by hand (its own Off, or its section's) hides before the
  // floors and Faint: a section set Off doesn't come back at 20% quality.
  // A gem band keeps its own conditions (level, quality, TransfiguredGem
  // False), so hiding one band or plain gems never hides the others.
  const forced = items.filter(it => forcedHidden(it, cfg))
  if (forced.length && (opts.faint || opts.floors?.length)) {
    const byConds = new Map<string, CurrencyItem[]>()
    for (const it of forced) pushTo(byConds, condKey(it), it)
    for (const list of byConds.values()) blocks.push(block(0, condsOf(list), 'off, set by hand'))
  }
  // An item you set to By price estimate in an Always section (Exceptional,
  // Awakened, Transfigured gems): under the line it hides (or goes faint)
  // before the section's Always rule can catch it. Its shown steps are above.
  const priced = items.filter(it => cfg.items[it.name]?.priced && sectionMode(cfg, it.cat) === 'always' && !forcedHidden(it, cfg))
  if (priced.length && opts.floors?.length) {
    const byConds = new Map<string, CurrencyItem[]>()
    for (const it of priced) pushTo(byConds, `${it.cat}|${condKey(it)}`, it)
    for (const list of byConds.values()) {
      blocks.push(opts.faint ? faintBlock(condsOf(list), list[0].cat, catColour(list[0].cat, cfg).rgb) : block(0, condsOf(list), 'by price, under the line'))
    }
  }
  // Floors (gems at 20% quality, transfigured gems): above the line.
  blocks.push(...(opts.floors ?? []))
  // Under the line: Faint in the category colour while it's on, except what
  // was hidden by hand; otherwise hidden. A list whose items all carry the
  // same extra conditions (Foulborn True) keeps them, so it never catches
  // the plain items on those bases.
  const shared = (list: CurrencyItem[]) => list.every(it => it.conds && condKey(it) === condKey(list[0])) ? list[0].conds! : []
  if (opts.faint) {
    const byCat = new Map<string, CurrencyItem[]>()
    for (const it of items) if (!forcedHidden(it, cfg)) pushTo(byCat, it.cat, it)
    for (const [cat, list] of byCat) blocks.push(faintBlock(condsOf(list, shared(list)), cat, catColour(cat, cfg).rgb))
  } else if (items.length) blocks.push(block(0, condsOf(items, shared(items)), 'under the line'))
  for (const f of opts.lvl ?? []) lvFloor(blocks, f, items.filter(it => (!f.names || f.names.has(it.name)) && !forcedHidden(it, cfg)), cfg)
  blocks.unshift(...handSetBands())
  rarityText(blocks, cfg)
  return { blocks, items, chars: charsOf(blocks) }
}

// Currency a leveller needs (levelling.ts), by step.
export function currencyFloors (cfg: CurrencySettings, items: CurrencyItem[]): LvFloor[] {
  const lv = lvConds(cfg)
  if (!lv) return []
  const by = new Map<CStep, LvFloor>()
  for (const it of items) {
    const x = lvCurrencyOf(cfg, it.name)
    if (!x) continue
    const f = by.get(x.step) ?? { step: x.step, conds: lv, names: new Set<string>(), stack: new Map<string, number>() }
    f.names!.add(it.name)
    if (x.stack) f.stack!.set(it.name, x.stack)
    by.set(x.step, f)
  }
  return [...by.values()].sort((a, b) => b.step - a.step)
}

// Gems while levelling: Normal before Act 4, any quality Small until maps.
export function gemLvFloors (cfg: CurrencySettings): LvFloor[] {
  const early = lvConds(cfg, LV_GEMS_UNTIL)
  const all = lvConds(cfg)
  return [
    ...(early ? [{ step: 2 as CStep, conds: early, names: null }] : []),
    ...(all ? [{ step: 1 as CStep, conds: [...all, cond('Quality', '>=', [1])], names: null }] : [])
  ]
}

// A floor's rules go just above the first rule that would show its items
// quieter (or hide them), so louder piles keep their own step.
function lvFloor (blocks: FilterBlock[], f: LvFloor, list: CurrencyItem[], cfg: CurrencySettings) {
  if (!list.length) return
  const names = new Set(basesOf(list))
  // Asked of the same blocks for every put: once each.
  const touched = new WeakMap<FilterBlock, boolean>()
  const touches = (b: FilterBlock) => {
    if (!f.names) return true
    let t = touched.get(b)
    if (t === undefined) {
      const bt = b.conditions.find(x => x.key === 'BaseType')
      touched.set(b, t = !bt || bt.values.some(v => names.has(v)))
    }
    return t
  }
  const stepOf = (b: FilterBlock) => b.visibility === 'Hide' || b.tier === 'faint' ? 0 : Number(b.tier?.slice(1)) || 0
  const put = (step: CStep, conds: FilterCondition[], note: string, cat: string) => {
    let at = blocks.findIndex(b => stepOf(b) < step && touches(b))
    if (at < 0) at = blocks.length
    blocks.splice(at, 0, block(step, conds, `levelling: ${note}`, currencyLook(step, cat, cfg), cat))
  }
  const byCat = new Map<string, CurrencyItem[]>()
  for (const it of list) pushTo(byCat, it.cat, it)
  for (const [cat, group] of byCat) {
    const base = [...f.conds, ...clsCond(group), ...(f.names ? btCond(group) : [])]
    // Louder piles first, each stack size on its own.
    const sizes = new Map<number, CurrencyItem[]>()
    for (const it of group) {
      const k = f.stack?.get(it.name)
      if (k && f.step < 5) pushTo(sizes, k, it)
    }
    for (const [k, l] of [...sizes].sort((x, y) => y[0] - x[0])) put((f.step + 1) as CStep, [...f.conds, ...clsCond(l), ...btCond(l), cond('StackSize', '>=', [k])], `${cat}, ${k}+`, cat)
    put(f.step, base, cat, cat)
  }
}

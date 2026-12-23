// The Craft tool's full mod lists, as Craft of Exile shows them: every mod
// this kind of gear has, grouped as on the item, can roll, special (an
// essence's or a bone's only) and blocked, with why it's blocked and each
// tier's chance for the picked currency. Pure, both games.
import { essenceActionFor, type CraftAction } from './actions'
import { essenceOutcome, linesOf, outcomeOf, type Outcome } from './engine'
import type { CraftItem, ItemMod } from './item'
import { familyParts, sidesOf, template, type CraftMod, type EssenceMod, type Gen, type ModPool } from './pool'
import { blockedBy, isBlock, metamodsOf, typesText } from './metamods'
import { lordOf, wellChoices, isNormalChoice, freeOf } from './sim'

export type RowState = 'on' | 'can' | 'special' | 'blocked'

export interface TierRow { mod: CraftMod, tier: number, level: number, text: string, chance: number | null, tooHigh: boolean, onItem: boolean, belowGrade: boolean }

export interface ModRow {
  key: string
  gen: Gen
  state: RowState
  // The line as it reads: the item's roll when on it, else the best tier's range it can have.
  text: string
  badge: string
  why: string
  // The picked currency's chance of adding it (any tier); null: it can't, or no weights.
  chance: number | null
  tiers: TierRow[]
  // A desecrated mod's lord.
  lord?: string | null
  // The mod a click adds (a desecrated one's; tiered rows add from their tiers).
  mod?: CraftMod
  // Its mod group ("+"-joined families; '' for essence-only rows): rows sharing
  // one exclude each other.
  family?: string
  // Its tiers' spawn weight that fits the item level: the list's order, steady
  // whatever currency is held.
  weight?: number
  // The tiers it can have at this item level: "T1–T9", or "T3".
  range?: string
  // The item's mod this row is, when on the item (its "on item" note removes it).
  onMod?: ItemMod
  // It can roll, but none of its tiers has a known weight (all of PoE 2's
  // jewels, flasks, charms and some weapons; a few mods elsewhere): the list
  // shows a dash, never an even share (Guy, 18 Dec).
  unknown?: boolean
  // Why a blocked row can't roll, for its mark (Guy, 19 Dec, pick A): its side
  // is full (the row fades and keeps its odds), its mod group is on the item
  // (a link), the item level is too low ("ilvl N"), the held orb's grade is too
  // high, or something else (a lock).
  lock?: 'full' | 'group' | 'level' | 'grade' | 'other'
  // The item level its lowest tier needs, when that's why it's blocked.
  needLevel?: number
  // On a full side, its share of the pool once a slot of that side opens
  // (null: no weights known); only while no currency with chances is held.
  open?: number | null
}

// What "could it roll at all" means: a plain add, any level.
const PLAIN: CraftAction = { id: 'plain', name: 'plain', game: 'poe2', group: 'basic', takes: ['normal', 'magic', 'rare'], op: 'add', count: 1, text: '' }

const shown = (m: ItemMod) => m.lines.map(l => l.replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1').replace(/ \((?:desecrated|fractured|crafted)\)$/, '')).join('\n')

/** Whether a currency's outcome has chances of its own to show. */
export function hasChances (o: Outcome | null): o is Outcome {
  return !!o?.ok && o.mode !== 'none' && [...o.adds.prefix, ...o.adds.suffix].some(l => l.tiers.some(t => t.chance != null))
}

/** Every mod of one side, grouped and explained. `outcome`: the picked currency's (chances). */
export function modRows (item: CraftItem, pool: ModPool, side: Gen, outcome: Outcome | null, action: CraftAction | null): ModRow[] {
  const plain = outcomeOf({ ...item, rarity: item.rarity === 'magic' ? 'magic' : 'rare', corrupted: false }, pool, { ...PLAIN, game: item.game })
  // The picked currency's chances; with none (no currency, or one that adds
  // nothing weighted), each mod's share of the pool, as Craft of Exile shows.
  const chance = new Map<CraftMod, number>()
  const from = hasChances(outcome) ? outcome : plain.ok ? plain : null
  if (from) for (const l of [...from.adds.prefix, ...from.adds.suffix]) for (const t of l.tiers) if (t.chance != null) chance.set(t.mod, t.chance)
  const possible = new Set<CraftMod>(plain.ok ? [...plain.adds.prefix, ...plain.adds.suffix].flatMap(l => l.tiers.map(t => t.mod)) : [])
  const free = freeOf(item)
  const { blocks } = metamodsOf(item.game, item.mods)
  const min = action?.minLevel ?? 0
  // A full side keeps its odds, faded (Guy, 19 Dec): each mod's share of the
  // pool as if this side's mods were off the item, while the share of the pool shows.
  const opened = new Map<CraftMod, number>()
  if (free[side] <= 0 && !hasChances(outcome)) {
    const off = outcomeOf({ ...item, mods: item.mods.filter(m => m.gen !== side || isBlock(m)), rarity: item.rarity === 'magic' ? 'magic' : 'rare', corrupted: false }, pool, { ...PLAIN, game: item.game })
    if (off.ok) for (const t of off.adds[side].flatMap(l => l.tiers)) if (t.chance != null) opened.set(t.mod, t.chance)
  }
  const rows: ModRow[] = []
  for (const l of linesOf(pool.mods.filter(m => m.gen === side), null)[side]) {
    const on = item.mods.find(m => m.mod && l.tiers.some(t => t.mod === m.mod))
    const fit = l.tiers.filter(t => t.mod.level <= item.itemLevel)
    const best = fit[0]?.mod ?? l.tiers[l.tiers.length - 1].mod
    const p = l.tiers.reduce<number | null>((n, t) => chance.has(t.mod) ? (n ?? 0) + chance.get(t.mod)! : n, null)
    const tiers: TierRow[] = l.tiers.map(t => ({
      mod: t.mod,
      tier: t.mod.tier,
      level: t.mod.level,
      text: t.mod.text,
      chance: chance.get(t.mod) ?? null,
      tooHigh: t.mod.level > item.itemLevel,
      onItem: on?.mod === t.mod,
      belowGrade: t.mod.level < min
    }))
    const span = (ts: number[]) => ts.length ? (ts.length > 1 ? `T${Math.min(...ts)}–T${Math.max(...ts)}` : `T${ts[0]}`) : ''
    const row: ModRow = { key: `${side}|${l.family}|${template(l.text)}`, gen: side, state: 'can', text: on ? shown(on) : rangeText(fit.length ? fit.map(t => t.mod) : [best]), badge: '', why: '', chance: p, tiers, family: l.family, weight: fit.reduce((n, t) => n + (t.mod.weight || 0), 0), range: span(fit.map(t => t.mod.tier)) || `T${best.tier}` }
    if (on) {
      row.state = 'on'
      row.onMod = on
      row.badge = on.mod!.tier ? `On item T${on.mod!.tier}` : 'On item'
    } else if (min && fit.length && fit.every(t => t.mod.level < min) && l.tiers.some(t => possible.has(t.mod))) {
      // Rolls here, just not with this grade of orb.
      row.state = 'blocked'
      row.lock = 'grade'
      row.badge = `Below level ${min}`
      row.why = `Every tier that fits item level ${item.itemLevel} is under this orb's level ${min}: a lower grade can roll it`
    } else if ((p != null && p > 0) || l.tiers.some(t => possible.has(t.mod))) {
      // Which tiers this press can give: "T4-T7", or "T3".
      const can = fit.filter(t => t.mod.level >= min).map(t => t.mod.tier)
      row.badge = can.length ? (can.length > 1 ? `T${Math.min(...can)}–T${Math.max(...can)}` : `T${can[0]}`) : 'Can roll'
      if (p == null && !row.weight) row.unknown = true
    } else {
      row.state = 'blocked'
      const by = item.mods.find(m => m.mod && familyParts(m.mod.family).some(f => familyParts(l.family).includes(f)))
      if (!fit.length) { row.lock = 'level'; row.needLevel = l.tiers[l.tiers.length - 1].mod.level; row.badge = `Level ${row.needLevel}`; row.why = `Needs item level ${row.needLevel} (this one is ${item.itemLevel})` } else if (by) { row.lock = 'group'; row.badge = 'Blocked'; row.why = `Shares a group with: ${shown(by).replace(/\n/g, ' / ')}` } else if (l.tiers.every(t => blockedBy(t.mod, blocks))) { row.lock = 'other'; row.badge = 'Blocked'; row.why = `The item can't roll ${typesText([blockedBy(best, blocks)!])}` } else if (free[side] <= 0) {
        row.lock = 'full'
        row.badge = side === 'prefix' ? 'Prefixes full' : 'Suffixes full'
        row.why = `Room opens if a ${side} is removed`
        if (!hasChances(outcome)) {
          row.open = l.tiers.reduce<number | null>((n, t) => opened.has(t.mod) ? (n ?? 0) + opened.get(t.mod)! : n, null)
          if (row.open == null && !row.weight) row.unknown = true
        }
      } else { row.lock = 'other'; row.badge = 'Not now'; row.why = 'Not on this item now' }
    }
    rows.push(row)
  }
  // Essence-only mods: what no orb rolls here.
  const normal = new Set(pool.mods.filter(m => m.gen === side).map(m => template(m.text)))
  const essences = new Map<string, { text: string, names: string[], alloy: boolean }>()
  // Every rank of each type on this kind of item.
  const ranks = new Map<string, Set<string>>()
  for (const e of pool.essences) {
    const t = essenceType(e.essence)
    const had = ranks.get(t)
    if (had) had.add(e.essence); else ranks.set(t, new Set([e.essence]))
  }
  for (const e of pool.essences) {
    // The Abyss's mark goes on either side: listed under both.
    if (!sidesOf(e).includes(side) || normal.has(template(e.text))) continue
    const k = template(e.text)
    const had = essences.get(k)
    if (had) { if (!had.names.includes(e.essence)) had.names.push(e.essence); had.alloy &&= !!e.alloy } else essences.set(k, { text: e.text, names: [e.essence], alloy: !!e.alloy })
  }
  for (const [k, e] of essences) {
    const on = item.mods.find(m => m.mod && template(m.mod.text) === k)
    // "Screaming Essence of Greed" and its other ranks are one essence here when
    // every rank gives the mod; else the ranks that do ("Perfect Essence of Ruin").
    const names: string[] = []
    for (const name of e.names) {
      const t = essenceType(name)
      const all = [...(ranks.get(t) ?? [])]
      const each = all.every(n => e.names.includes(n))
      const say = each ? t : name
      if (!names.includes(say)) names.push(say)
    }
    rows.push({ key: `${side}|essence|${k}`, gen: side, state: on ? 'on' : 'special', text: e.text, badge: on ? 'On item' : e.alloy ? 'Alloy' : 'Essence', why: `Only from ${names.join(', ')}`, chance: null, tiers: [], onMod: on })
  }
  return rows
}

/** The essences that give an essence-only row's mod, best first. */
export function essencesForRow (key: string, pool: ModPool): EssenceMod[] {
  return pool.essences.filter(e => sidesOf(e).some(g => `${g}|essence|${template(e.text)}` === key)).sort((a, b) => b.level - a.level)
}

/** Whether an essence-only row's mod can go on the item now: some essence that
 *  gives it passes (a Perfect one on a full side removes a mod itself). */
export function essenceRowOpen (item: CraftItem, pool: ModPool, key: string): boolean {
  return essencesForRow(key, pool).some(e => essenceOutcome(item, pool, e, essenceActionFor(e, item.game)).ok)
}

/** An essence's type, its rank left off: "Screaming Essence of Greed" is "Essence of Greed". */
export const essenceType = (name: string) => name.replace(/^(?:Whispering|Muttering|Weeping|Wailing|Screaming|Shrieking|Deafening|Lesser|Greater|Perfect) /, '')

export interface EssenceGroup {
  type: string
  // Every rank on this kind of item, best first.
  ranks: EssenceMod[]
  // The one the parent row shows: the best this item takes, else the best.
  top: EssenceMod
}

/** The essence list folded by type (Guy, 16 Dec): one row per type showing
 *  its best rank, the other ranks under it. `takes`: whether the item takes it now. */
export function essenceGroups (list: EssenceMod[], takes: (e: EssenceMod) => boolean): EssenceGroup[] {
  const by = new Map<string, EssenceMod[]>()
  for (const e of list) {
    const t = essenceType(e.essence)
    const had = by.get(t)
    if (had) had.push(e); else by.set(t, [e])
  }
  return [...by].map(([type, all]) => {
    const ranks = all.sort((a, b) => b.level - a.level || a.essence.localeCompare(b.essence))
    return { type, ranks, top: ranks.find(takes) ?? ranks[0] }
  })
}

/** "+(30-49) to maximum Life" from tiers: the lowest low to the highest high. */
export function rangeText (mods: CraftMod[]): string {
  const lines = mods.map(m => m.text.split('\n'))
  return lines[0].map((first, i) => {
    let k = 0
    return first.replace(/\((-?[\d.]+)-(-?[\d.]+)\)|-?\d+(?:\.\d+)?/g, (whole) => {
      const at = k++
      const vals = lines.map(ls => [...(ls[i] ?? '').matchAll(/\((-?[\d.]+)-(-?[\d.]+)\)|(-?\d+(?:\.\d+)?)/g)][at]).filter(Boolean)
      if (!vals.length) return whole
      const lo = Math.min(...vals.map(v => Number(v![3] ?? v![1])))
      const hi = Math.max(...vals.map(v => Number(v![3] ?? v![2])))
      return lo === hi ? String(lo) : `(${lo}-${hi})`
    })
  }).join('\n')
}

/** PoE 2's desecrated pool, by side: on the item, blocked, and the chance to be among the Well's three. */
export function boneRows (item: CraftItem, pool: ModPool, side: Gen): ModRow[] {
  const veiled = item.mods.find(m => m.unrevealed && m.gen === side)
  const choices = veiled ? wellChoices({ ...item, runes: [], runeLines: [], sockets: 0, enchant: null }, pool, veiled) : []
  const can = choices.flat()
  // Each choice's chance to be among the Well's three: all as likely.
  const share = choices.length ? Math.min(1, 3 / choices.length) : null
  // The item's own mods the Well can also show (Guy, 20 Dec): after the desecrated ones.
  const normal: ModRow[] = choices.filter(c => isNormalChoice(pool, c)).map(tiers => ({
    key: `${side}|well|${tiers[0].family}|${template(tiers[0].text)}`,
    gen: side,
    lord: null,
    state: 'can',
    text: rangeText(tiers),
    badge: 'Normal',
    why: tiers.length > 1 ? `Any of T${tiers[0].tier}–T${tiers[tiers.length - 1].tier}${tiers.some(m => m.weight > 0) ? ', by weight' : ''}` : '',
    chance: share,
    // No mod: a click would add one tier of a range, so these rows only show (the list above adds it).
    tiers: []
  }))
  return [...pool.desecrated.filter(d => d.gen === side).map(d => {
    const on = item.mods.find(m => m.mod === d)
    const by = !on && item.mods.find(m => m.mod && familyParts(m.mod.family).some(f => familyParts(d.family).includes(f)))
    const inWell = can.includes(d)
    const lord = lordOf(d)
    const row: ModRow = {
      key: `${side}|des|${d.name}|${d.text}`,
      gen: side,
      lord,
      state: on ? 'on' : inWell || !veiled ? 'can' : 'blocked',
      text: on ? shown(on) : d.text,
      badge: lord ?? 'Abyss',
      why: on ? 'On the item' : by ? `Shares a group with: ${shown(by).replace(/\n/g, ' / ')}` : veiled && !inWell ? 'Not allowed by this bone or omen' : '',
      chance: inWell ? share : null,
      tiers: [],
      mod: d,
      onMod: on
    }
    return row
  }).sort((a, b) => (b.chance ?? 0) - (a.chance ?? 0) || String(a.lord).localeCompare(String(b.lord))), ...normal]
}

export interface PoolSection {
  // The pool's name as its rune says it ("Soul").
  pool: string
  rows: ModRow[]
}

/** The mods runes unlock (PoE 2's Soul, Decay ...), by pool, one row per mod
 *  with its tiers. The game gives each the same weight, so every tier that
 *  fits the item level is as likely as the next. */
export function poolRows (item: CraftItem, pool: ModPool, side: Gen): PoolSection[] {
  const out: PoolSection[] = []
  const free = freeOf(item)
  for (const name of [...new Set(pool.unlocked.map(m => m.pool!))]) {
    const mods = pool.unlocked.filter(m => m.pool === name && m.gen === side)
    if (!mods.length) continue
    const lines = linesOf(mods, null)[side]
    const fitting = mods.filter(m => m.level <= item.itemLevel).length
    const rows = lines.map(l => {
      const on = item.mods.find(m => m.mod && l.tiers.some(t => t.mod === m.mod))
      const by = !on && item.mods.find(m => m.mod && familyParts(m.mod.family).some(f => familyParts(l.family).includes(f)))
      const fit = l.tiers.filter(t => t.mod.level <= item.itemLevel)
      const share = fitting ? fit.length / fitting : null
      const row: ModRow = {
        key: `${side}|pool|${name}|${template(l.text)}`,
        gen: side,
        state: on ? 'on' : !fit.length || by || free[side] <= 0 ? 'blocked' : 'can',
        text: on ? shown(on) : rangeText(fit.length ? fit.map(t => t.mod) : [l.tiers[l.tiers.length - 1].mod]),
        badge: on ? 'On item' : fit.length > 1 ? `T${Math.min(...fit.map(t => t.mod.tier))}–T${Math.max(...fit.map(t => t.mod.tier))}` : fit.length ? `T${fit[0].mod.tier}` : `Level ${l.tiers[l.tiers.length - 1].mod.level}`,
        why: on ? '' : !fit.length ? `Needs item level ${l.tiers[l.tiers.length - 1].mod.level} (this one is ${item.itemLevel})` : by ? `Shares a group with: ${shown(by).replace(/\n/g, ' / ')}` : '',
        chance: on || !fit.length ? null : share,
        tiers: l.tiers.map(t => ({ mod: t.mod, tier: t.mod.tier, level: t.mod.level, text: t.mod.text, chance: t.mod.level <= item.itemLevel && fitting ? 1 / fitting : null, tooHigh: t.mod.level > item.itemLevel, onItem: on?.mod === t.mod, belowGrade: false })),
        onMod: on
      }
      return row
    })
    out.push({ pool: name, rows: rows.sort((a, b) => (b.chance ?? 0) - (a.chance ?? 0)) })
  }
  return out
}

// Ranks low to high, as each game names them; the plain name sits between
// Lesser and Greater in PoE 2, and holds PoE 1's corrupted essences at the end.
const RANKS_POE2 = ['Lesser', '', 'Greater', 'Perfect']
const RANKS_POE1 = ['Whispering', 'Muttering', 'Weeping', 'Wailing', 'Screaming', 'Shrieking', 'Deafening', '']
export const essenceRank = (name: string) => name.slice(0, name.length - essenceType(name).length).trim()

export interface EssenceGridRow { type: string, side: Gen, cells: Array<EssenceMod | null> }

/** The essence grid under the card (Guy, 17 Dec): one row per type (per side, when its ranks differ), one
 *  column per rank, low to high; a rank the type lacks is a gap. Only the
 *  ranks some essence here has get a column. Alloys have no ranks: they come
 *  back apart, one each, for a row of their own. */
export function essenceGrid (list: EssenceMod[], all: EssenceMod[] = list): EssenceGrid {
  const alloys = list.filter(e => e.alloy).sort((a, b) => a.essence.localeCompare(b.essence))
    .filter((e, i, all) => all.findIndex(x => x.essence === e.essence) === i)
  const named = list.filter(e => !e.alloy).map(e => ({ e, rank: essenceRank(e.essence), type: essenceType(e.essence) }))
  const everyNamed = all.filter(e => !e.alloy)
  const poe2 = everyNamed.some(e => { const r = essenceRank(e.essence); return !!r && RANKS_POE2.includes(r) })
  const order = poe2 ? RANKS_POE2 : RANKS_POE1
  // Types that come in one rank only (PoE 1's corrupted ones, PoE 2's Abyss,
  // Hysteria...) share one row of their own (Guy, 19 Dec, pick A).
  const rankCount = new Map<string, Set<string>>()
  for (const e of everyNamed) {
    const t = essenceType(e.essence)
    if (!rankCount.has(t)) rankCount.set(t, new Set())
    rankCount.get(t)!.add(essenceRank(e.essence))
  }
  const isSingle = (type: string) => (rankCount.get(type)?.size ?? 0) === 1
  const single = named.filter(x => isSingle(x.type)).map(x => x.e)
    .filter((e, i, l) => l.findIndex(x => x.essence === e.essence) === i)
  const ranked = named.filter(x => !isSingle(x.type))
  const ranks = order.filter(r => ranked.some(x => x.rank === r))
  const by = new Map<string, EssenceGridRow>()
  for (const x of ranked) {
    const at = ranks.indexOf(x.rank)
    if (at < 0) continue
    // A type's ranks can land on different sides (PoE 2's Perfect Essence of
    // Command is a suffix on a sceptre, its lower ranks prefixes: Guy, 21 Dec),
    // so each side gets a row of its own.
    const key = `${x.type}|${x.e.gen}`
    let row = by.get(key)
    if (!row) { row = { type: x.type, side: x.e.gen, cells: ranks.map(() => null) }; by.set(key, row) }
    if (!row.cells[at]) row.cells[at] = x.e
  }
  // Prefixes first, then suffixes, each under its own heading.
  const rows = [...by.values()].sort((a, b) => Number(a.side === 'suffix') - Number(b.side === 'suffix'))
  return {
    ranks,
    heads: ranks.map(r => ({ numeral: ROMAN[order.indexOf(r)] ?? '', name: r || (poe2 ? 'Essence' : 'Plain') })),
    rows,
    single,
    singleName: poe2 ? 'One of a kind' : 'Corrupted',
    alloys
  }
}
const ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII']
export interface EssenceGrid {
  ranks: string[]
  /** Each rank column's head: its numeral, and its name for the hover. */
  heads: Array<{ numeral: string, name: string }>
  rows: EssenceGridRow[]
  /** Essences whose type has one rank only, for one row of their own. */
  single: EssenceMod[]
  singleName: string
  alloys: EssenceMod[]
}

// Which columns a list's rows need (Guy, 20 Dec, pick A): the fold caret only
// when some row has tiers to open; the tier column only when its labels say
// something (not "T1" on every row, as on jewels), as wide as the widest
// label; the odds only when some row has a number. Every list checks its own rows.
export interface ListLayout { caret: boolean, tier: boolean, tierW: string, odds: boolean }
// A special row is an essence's own mod: it shows that essence's icon.
export const tierLabel = (r: ModRow) => r.state === 'special' ? '' : r.state === 'on' ? (r.badge.replace(/^On item /, '') || 'On item') : (r.range || r.badge)
export function listLayout (rows: readonly ModRow[]): ListLayout {
  const labels = rows.map(tierLabel)
  const special = rows.some(r => r.state === 'special')
  const caret = rows.some(r => r.tiers.length > 1)
  const tier = special || caret || new Set(labels).size > 1
  const odds = rows.some(r => (r.chance ?? 0) > 0 || (r.open ?? 0) > 0)
  return { caret, tier, tierW: tierWidth(rows, labels, special), odds }
}
// The tier column hugs its widest label (Guy, 20 Dec: no gap before the mod).
// Labels are set small (11px in a 13px row: 0.85 of the row's ch); the item's
// own tier sits in a chip (6px padding and a border each side); an essence row
// shows a 20px icon.
function tierWidth (rows: readonly ModRow[], labels: string[], special: boolean): string {
  const ch = (n: number) => Math.round(n * 0.85 * 100) / 100
  const text = Math.max(0, ...labels.filter((_, i) => rows[i].state !== 'on').map(l => l.length))
  const chip = Math.max(0, ...labels.filter((_, i) => rows[i].state === 'on').map(l => l.length))
  const parts = [text ? `calc(${ch(text)}ch + 2px)` : '', chip ? `calc(${ch(chip)}ch + 14px)` : '', special ? '20px' : ''].filter(Boolean)
  return parts.length > 1 ? `max(${parts.join(', ')})` : parts[0] ?? '0px'
}
export const layoutCols = (l: ListLayout) => [l.caret ? '1em' : '', l.tier ? l.tierW : '', 'minmax(0, 1fr)', l.odds ? 'minmax(2.6rem, auto)' : 'auto'].filter(Boolean).join(' ')

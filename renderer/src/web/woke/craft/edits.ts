// The changes you make to the item by hand (setup strip, right-click a mod,
// drag a roll, click a line), each as the step it adds. Pure, both games.
import { rarityFor } from './engine'
import { implicitBlocks } from './metamods'
import { roomIn, stillFractured, type ItemMod, type Rarity } from './item'
import type { Rune } from './poe2/runes'
import type { CraftMod, ModPool } from './pool'
import { setRoll } from './rolls'
import { carryMods, withRarity } from './setup'
import { copiedExtraSlots, freeSockets, rerolled, rolledMod, socket, type Random, type SimItem, type Step } from './sim'
import { cleanLine } from './weapon'

const YOURS = 'Your change, not a currency'
const PICKED = 'Your pick, not a currency'
// A white item to craft on starts at 20% quality, unless it has its own.
export const CRAFT_QUALITY = 20

const textOf = (m: ItemMod) => m.lines.map(cleanLine).join(' / ')
const textsOf = (list: ItemMod[]) => list.map(textOf).join(', ')

/** Onto another base; `white`: that base, white, `pool`: its mods, `implicits`: its own, when its copy shows a Vaal Orb's. */
export function baseStep (i: SimItem, white: SimItem, pool: ModPool, implicits?: string[]): Step {
  const { keep, gone } = carryMods(i.mods, pool, white.cannotRoll)
  const sameClass = white.itemClass === i.itemClass
  const base = white.base
  // Another kind of gear: its runes stay behind, with the room they gave.
  const off = sameClass ? {} : { runes: [], runeLines: [], runeSockets: undefined, sockets: 0, anoints: undefined, extraSlots: copiedExtraSlots(keep, []) }
  const moved: SimItem = { ...i, base, name: i.name === i.base ? base : i.name, itemClass: white.itemClass, kind: white.kind, cannotRoll: white.cannotRoll, baseRoom: white.baseRoom, mods: keep, fractured: stillFractured(i, keep), ...off, ...(i.corrupted ? {} : { implicits }), ...(i.before ? { before: baseStep(i.before, white, pool, implicits).item } : {}) }
  // Its base can have less room than the last one's.
  const { item, gone: past } = fitRoom(moved)
  const all = [...gone, ...past]
  const one = all.length === 1
  const why = [gone.length ? `it can't roll ${textsOf(gone)}` : '', past.length ? `it has no room for ${textsOf(past)}` : ''].filter(Boolean).join(' and ')
  return {
    item,
    label: 'Base',
    note: all.length ? `${base}: ${why}, so ${one ? 'that came' : 'those came'} off (Undo brings ${one ? 'it' : 'them'} back)` : `${base}: every mod fits, all kept`,
    odds: YOURS
  }
}

// A change by hand on a corrupted item is there once it's uncorrupted too.
const also = (i: SimItem, x: Partial<SimItem>): SimItem => ({ ...i, ...x, ...(i.before ? { before: { ...i.before, ...x } } : {}) })

export const isLevelStep = (s: Step) => s.label.startsWith('ilvl ')
/** `from`: the item level the run of changes began at. */
export function levelStep (i: SimItem, from: number, level: number, pool: ModPool): Step {
  const moved = pool.mods.filter(m => m.level > Math.min(level, from) && m.level <= Math.max(level, from)).length
  return { item: also(i, { itemLevel: level }), label: `ilvl ${level}`, note: `Item level ${from} → ${level}: ${moved} tier${moved === 1 ? '' : 's'} ${level > from ? 'open up' : 'out of reach'}`, odds: YOURS }
}

export const isQualityStep = (s: Step) => s.label.startsWith('Q ')
export const qualityStep = (i: SimItem, from: number, q: number): Step =>
  ({ item: also(i, { quality: q }), label: `Q ${q}%`, note: `Quality ${from}% → ${q}%`, odds: YOURS })

export function rarityStep (i: SimItem, r: Rarity): Step {
  const { item, gone } = withRarity(i, r)
  // Adding a mod says so itself.
  return { item, label: r[0].toUpperCase() + r.slice(1), note: `Made ${r}${gone.length ? `: no room for ${textsOf(gone)}` : ''}`, odds: YOURS }
}

/** Back to white, as an Orb of Scouring: fractured mods stay. */
export function whiteStep (i: SimItem, hasQuality: boolean): Step {
  const mods = i.mods.filter(m => m.fractured)
  const quality = hasQuality && !i.quality ? CRAFT_QUALITY : i.quality
  return { item: { ...i, rarity: 'normal', name: i.base, mods, quality }, label: 'White', note: `Back to white${mods.length ? `, ${mods.length} fractured mod${mods.length === 1 ? '' : 's'} kept` : ''}${quality !== i.quality ? `, quality ${quality}%` : ''}`, odds: YOURS }
}

const withMods = (i: SimItem, mods: ItemMod[]): SimItem => ({ ...i, mods, fractured: stillFractured(i, mods) })

export type ModEdit = 'remove' | 'fracture' | 'reroll' | 'max' | 'tier'
/** The card's right-click menu on one mod. */
export function modStep (i: SimItem, m: ItemMod, how: ModEdit, rnd: Random, tier?: CraftMod): Step {
  const done = (next: ItemMod | null, note: string): Step =>
    ({ item: withMods(i, next ? i.mods.map(x => x === m ? next : x) : i.mods.filter(x => x !== m)), label: next ? 'Edit' : 'Remove', note, odds: YOURS })
  const lines = (r: Random): ItemMod => ({ ...m, lines: rerolled(m, r) })
  switch (how) {
    case 'remove': return done(null, `Removed ${textOf(m)}`)
    case 'fracture': return done({ ...m, fractured: !m.fractured }, `${m.fractured ? 'Unfractured' : 'Fractured'} ${textOf(m)}`)
    case 'reroll': { const next = lines(rnd); return done(next, `Rerolled ${textOf(next)}`) }
    case 'max': { const next = lines(() => 0.999999); return done(next, `Best roll: ${textOf(next)}`) }
    case 'tier': {
      if (!tier) return done(m, '')
      const next = rolledMod(tier, rnd, { fractured: m.fractured, crafted: m.crafted, desecrated: m.desecrated })
      return done(next, `Set to T${tier.tier}: ${textOf(next)}`)
    }
  }
}

/** Taken off from its row in the lists. */
export const removeStep = (i: SimItem, m: ItemMod): Step =>
  ({ item: { ...i, mods: i.mods.filter(x => x !== m) }, label: 'Remove', note: `Removed ${textOf(m)}`, odds: PICKED })

const NAME: Record<Rarity, string> = { normal: 'Normal', magic: 'Magic', rare: 'Rare', unique: 'Unique' }

/** A bone's and the Reforging Bench's mods: only a Rare can have them. */
export const rareOnly = (extra: Partial<ItemMod>) => !!extra.desecrated || !!extra.fractured

/** Put on by a click in the lists. With no room left it makes the item Magic, then Rare. */
export function addStep (i: SimItem, mod: CraftMod, rnd: Random, extra: Partial<ItemMod> = {}): Step {
  const m = rolledMod(mod, rnd, extra)
  const rarity = rarityFor(i, m.gen, rareOnly(extra)) ?? i.rarity
  const up = rarity !== i.rarity
  return { item: { ...i, rarity, name: up ? i.base : i.name, mods: [...i.mods, m], fractured: i.fractured || m.fractured }, label: 'Add', note: `Added ${textOf(m)}${up ? `: now ${NAME[rarity]}` : ''}`, odds: PICKED }
}

/** The item as it was before any corruption: exactly, when it was corrupted here; from a copy corrupted
 *  already, its enchantments and a Vaal Orb's implicits come off (`implicits`: its own, back in their place). */
export function uncorrupted (i: SimItem, implicits?: string[]): SimItem {
  if (i.before) return i.before
  const cannotRoll = implicits ? implicitBlocks(i.game, implicits) : i.cannotRoll
  const baseRoom = implicits ? roomIn(implicits) : i.baseRoom
  return { ...i, corrupted: false, destroyed: undefined, enchant: null, enchant2: null, implicits, cannotRoll: cannotRoll?.length ? cannotRoll : undefined, baseRoom }
}
export function uncorruptStep (i: SimItem, implicits?: string[]): Step {
  const gone = [i.enchant, i.enchant2].filter(Boolean).join(', ')
  return { item: uncorrupted(i, implicits), label: 'Uncorrupt', note: `Uncorrupted${i.before ? ', as it was before' : gone ? `: ${gone} came off` : ''}`, odds: YOURS }
}

/** To Normal, Magic or Rare from anything: `clean` is the item uncorrupted, or a unique's white base. */
export function resetStep (was: SimItem, clean: SimItem, r: Rarity): Step {
  const s = rarityStep(clean, r)
  return { ...s, note: `${s.note}${was.rarity === 'unique' ? `, from ${was.name}` : ''}${was.corrupted ? ', uncorrupted' : ''}` }
}

// Sockets by hand (PoE 2). Most gear has one or two, and a Vaal Orb can add one more.
export const MAX_SOCKETS = 3
// A rune that gave room is out: the mods past it go too, last first.
function fitRoom (i: SimItem): { item: SimItem, gone: ItemMod[], note: string } {
  if (i.rarity === 'unique') return { item: i, gone: [], note: '' }
  const { item, gone } = withRarity(i, i.rarity)
  return gone.length ? { item: { ...item, name: i.name, fractured: stillFractured(i, item.mods) }, gone, note: `; no room for ${textsOf(gone)}` } : { item: i, gone, note: '' }
}
const lessRoom = (i: SimItem, x: Partial<Record<'prefix' | 'suffix', number>> | undefined) => {
  if (!x) return i.extraSlots
  const prefix = (i.extraSlots?.prefix ?? 0) - (x.prefix ?? 0)
  const suffix = (i.extraSlots?.suffix ?? 0) - (x.suffix ?? 0)
  return prefix || suffix ? { prefix, suffix } : undefined
}
export const socketStep = (i: SimItem, by: 1 | -1): Step =>
  ({ item: { ...i, sockets: i.sockets + by }, label: 'Sockets', note: `${by > 0 ? 'Added' : 'Took off'} a socket: ${i.sockets + by} now`, odds: YOURS })
/** A rune in, with a socket for it when none is free. */
export function runeStep (i: SimItem, r: Rune): Step {
  const more = !freeSockets(i)
  return { item: socket(more ? { ...i, sockets: i.sockets + 1 } : i, r), label: 'Rune', note: `Socketed ${r.name}${more ? ' in a new socket' : ''}: ${r.lines.join(' / ')}`, odds: 'A rune always gives this', used: r.name }
}
/** One rune out, by its place. */
export function unsocketStep (i: SimItem, at: number, r: Rune | undefined): Step {
  const { item, note } = fitRoom({ ...i, runes: i.runes.filter((_, n) => n !== at), extraSlots: lessRoom(i, r?.effect.extra) })
  return { item, label: 'Rune out', note: `Took out ${i.runes[at]}${note}`, odds: YOURS }
}
/** The runes a copy came with, all at once: it doesn't say which they are. */
export function emptySocketsStep (i: SimItem): Step {
  const { item, note } = fitRoom({ ...i, runeLines: [], runeSockets: undefined, extraSlots: lessRoom(i, copiedExtraSlots([], i.runeLines)) })
  return { item, label: 'Runes out', note: `Took out its runes: ${i.runeLines.join(' / ')}${note}`, odds: YOURS }
}

/** Whether a step set this same roll (by the mod's place: a unique's mods have
 *  no data entry to tell them apart). */
export const isRollStep = (s: Step, at: number, line: number) => s.label === 'Roll' && s.rollAt === at && s.rollLine === line
/** One number of a mod's line set by hand, its range kept; null when nothing
 *  changes. `from`: the item before this run of changes. */
export function rollStep (i: SimItem, m: ItemMod, line: number, k: number, value: number, from: SimItem | null): Step | null {
  const next = setRoll(m.lines[line], k, value)
  if (next === m.lines[line]) return null
  const at = i.mods.indexOf(m)
  const was = from?.mods[at] ?? m
  const mod: ItemMod = { ...m, lines: m.lines.map((l, x) => x === line ? next : l) }
  return { item: { ...i, mods: i.mods.map(x => x === m ? mod : x) }, label: 'Roll', note: `Set ${cleanLine(was.lines[line])} → ${cleanLine(next)}`, odds: YOURS, rollAt: at, rollLine: line }
}

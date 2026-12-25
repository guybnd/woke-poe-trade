// What a currency (with its omens) does to an item: whether it can be used,
// which mods it may remove, and every mod it may add with its chance from the
// spawn weights. Pure: the item, the data and the action in, the outcome out.
// Same rules in both games; the differences live in actions.ts.
import type { CraftAction, CraftOmen } from './actions'
import { familyParts, itemLineWording, sidesOf, template, type CraftMod, type EssenceMod, type Gen, type ModPool } from './pool'
import type { CraftItem, ItemMod, Rarity } from './item'
import { blockedBy, blocksOn, essenceStopper, keptMods, metamodsOf, sidesText, typesText, type BlockedType } from './metamods'

export interface Limits { prefix: number, suffix: number }

// Rare jewels take two of each (PoE 2's jewel kinds are named after their base).
const JEWEL = /^(?:Time-Lost_)?(?:Ruby|Emerald|Sapphire|Diamond)$|Jewel/

// PoE 2's flasks and charms are Normal, Magic or Unique only: never Rare.
// (PoE 1's flasks have no mod list in Craft.)
const MAGIC_ONLY = /^(?:Life_Flasks|Mana_Flasks|Charms)$/
export const magicOnly = (kind: string | null) => !!kind && MAGIC_ONLY.test(kind)
const NO_RARE = "Flasks and charms can't be Rare: they are Normal, Magic or Unique only."

export function limitsOf (rarity: Rarity, kind: string | null): Limits {
  if (rarity === 'magic' || (rarity === 'rare' && magicOnly(kind))) return { prefix: 1, suffix: 1 }
  if (rarity === 'rare') return kind && JEWEL.test(kind) ? { prefix: 2, suffix: 2 } : { prefix: 3, suffix: 3 }
  return { prefix: 0, suffix: 0 }
}

/** How many mods a reroll rolls: a PoE 1 rare jewel takes 3 or 4, not gear's 4 to 6, and no item more than its room. */
export function rollsOf (action: CraftAction, kind: string | null, room: Limits): [number, number] {
  const r = action.rolls ?? [1, 1]
  const [lo, hi] = action.game === 'poe1' && kind && JEWEL.test(kind) && r[1] > 4 ? [3, 4] : r
  const most = room.prefix + room.suffix
  return [Math.min(lo, most), Math.min(hi, most)]
}

/** The item's room for this rarity, with what a rune gives and its base gives or takes. */
export function limitsFor (item: CraftItem, rarity: Rarity = item.rarity): Limits {
  const l = limitsOf(rarity, item.kind)
  const of = (side: Gen) => l[side] ? Math.max(0, l[side] + (item.extraSlots?.[side] ?? 0) + (item.baseRoom?.[side] ?? 0)) : 0
  return { prefix: of('prefix'), suffix: of('suffix') }
}

/** How many mods of each side the item has, and how many more it can take. */
export function slotsOf (item: CraftItem, rarity: Rarity = item.rarity) {
  const limits = limitsFor(item, rarity)
  const used = { prefix: 0, suffix: 0 }
  // A unique's own mods are no prefix or suffix: they take no slot.
  for (const m of item.mods) if (!m.unique) used[m.gen]++
  return { limits, used, free: { prefix: Math.max(0, limits.prefix - used.prefix), suffix: Math.max(0, limits.suffix - used.suffix) } }
}

/** The least rarity with room for one more mod on that side: its own, else the one
 *  adding it by hand makes it (Normal to Magic to Rare); null: no room even on a Rare.
 *  `rare`: a mod only a Rare can have (a bone's, a Bloodmark's). */
export function rarityFor (item: CraftItem, side: Gen, rare = false): Rarity | null {
  const up: Rarity[] = magicOnly(item.kind) ? ['normal', 'magic'] : ['normal', 'magic', 'rare']
  const at = up.indexOf(item.rarity)
  if (at < 0) return null
  return up.slice(at).find((r) => {
    const { free, used, limits } = slotsOf(item, r)
    // The other side's mods must fit it too (fractured ones stay on a Normal item).
    const other = side === 'prefix' ? 'suffix' : 'prefix'
    return free[side] > 0 && (r === item.rarity || used[other] <= limits[other]) && (!rare || r === 'rare')
  }) ?? null
}

/** One side's slots, for the pips. */
export interface SlotUse { used: number, limit: number, full: boolean, text: string }
export function slotUse (item: CraftItem): Record<Gen, SlotUse> {
  const { used, limits } = slotsOf(item)
  const of = (g: Gen) => ({ used: used[g], limit: limits[g], full: used[g] >= limits[g], text: `${used[g]}/${limits[g]}` })
  return { prefix: of('prefix'), suffix: of('suffix') }
}

/** A ladder of one mod (same side, family and wording) and the chance of each tier. */
export interface AddLine {
  gen: Gen
  family: string
  // The best tier's text the item can roll.
  text: string
  best: number
  worst: number
  // Its chance, the sum of its tiers'; null when no tier's weight is known.
  chance: number | null
  tiers: Array<{ mod: CraftMod, chance: number | null }>
}

export interface Outcome {
  action: CraftAction
  omens: CraftOmen[]
  ok: boolean
  // Why it can't be used.
  why?: string
  // Removes mods the item has.
  destructive: boolean
  rarity: Rarity
  // exact: the chance of each mod being on the item after;
  // share: a reroll's chance for one of the mods it rolls (its share of its side's weight);
  // none: no chances (unknown weights, desecrated mods).
  mode: 'exact' | 'share' | 'none'
  adds: Record<Gen, AddLine[]>
  // Mods it may take off, with their chance of going.
  removes: Array<{ mod: ItemMod, chance: number }>
  // An essence's guaranteed mod.
  forced?: EssenceMod
  // Candidates whose weight isn't known (left out of the chances).
  unknown: number
  notes: string[]
  // What a PoE 1 bench mod on the item makes of this currency, in a few words ("keeps suffixes").
  says: string[]
}

/** The mods it can really add now: those with a chance. */
export const addsOf = (o: Outcome) => [...o.adds.prefix, ...o.adds.suffix].filter(l => l.tiers.some(t => t.chance))

interface State {
  free: Record<Gen, number>
  families: Set<string>
}

function stateOf (mods: readonly ItemMod[], limits: Limits): State {
  const free = { prefix: limits.prefix, suffix: limits.suffix }
  const families = new Set<string>()
  for (const m of mods) {
    if (!m.unique) free[m.gen]--
    if (m.mod) familyParts(m.mod.family).forEach(f => families.add(f))
  }
  return { free: { prefix: Math.max(0, free.prefix), suffix: Math.max(0, free.suffix) }, families }
}

interface Filter { itemLevel: number, minLevel: number, side?: Gen, blocks?: BlockedType[] }

// Essence of the Abyss's mod. "Desecrating an item with the Mark of the Abyssal Lord
// modifier always removes that modifier, replacing it with an Unrevealed Desecrated
// modifier of a higher tier" (keywords.json, MarkofAbyssalLord).
const isMark = (m: ItemMod) => !m.fractured && m.lines.some(l => /Mark of the Abyssal Lord/.test(l))

/** What a bone replaces: the Mark of the Abyssal Lord always (mark; the new mod
 *  goes on its side, or the omen's); else, when it has no room, the sides its mods
 *  could go on (all full) and the mods there it may replace. Null when there is room. */
export function boneReplaces (item: CraftItem, pool: ModPool, limits: Limits, side?: Gen): { sides: Gen[], out: ItemMod[], mark?: true } | null {
  const mark = item.mods.find(isMark)
  if (mark) return { sides: [side ?? mark.gen], out: [mark], mark: true }
  const s = stateOf(item.mods, limits)
  const sides = (['prefix', 'suffix'] as const).filter(g => (!side || g === side) && limits[g] > 0 && pool.desecrated.some(d => d.gen === g))
  if (!sides.length || sides.some(g => s.free[g] > 0)) return null
  return { sides, out: item.mods.filter(m => sides.includes(m.gen) && !m.fractured && !m.unique) }
}

/** The mods the item could take now. */
function candidates (mods: readonly CraftMod[], s: State, f: Filter): CraftMod[] {
  return mods.filter(m =>
    m.level <= f.itemLevel && m.level >= f.minLevel &&
    (!f.side || m.gen === f.side) && s.free[m.gen] > 0 &&
    !(f.blocks && blockedBy(m, f.blocks)) &&
    !familyParts(m.family).some(x => s.families.has(x)))
}

/** The chance of each mod being the one added. */
function drawOnce (mods: readonly CraftMod[], s: State, f: Filter): Map<CraftMod, number> {
  const out = new Map<CraftMod, number>()
  const list = candidates(mods, s, f).filter(m => m.weight > 0)
  const total = list.reduce((n, m) => n + m.weight, 0)
  if (total > 0) for (const m of list) out.set(m, m.weight / total)
  return out
}

const taking = (s: State, m: CraftMod): State => ({
  free: { ...s.free, [m.gen]: s.free[m.gen] - 1 },
  families: new Set([...s.families, ...familyParts(m.family)])
})

/** The chance of each mod being among `count` added one after another (exact). */
function drawMany (mods: readonly CraftMod[], s: State, f: Filter, count: number): Map<CraftMod, number> {
  const first = drawOnce(mods, s, f)
  if (count <= 1) return first
  const out = new Map(first)
  for (const [x, px] of first) {
    for (const [m, p] of drawMany(mods, taking(s, x), f, count - 1)) out.set(m, (out.get(m) ?? 0) + px * p)
  }
  return out
}

/** Each mod's share of its side's weight: a reroll's view. */
function shares (mods: readonly CraftMod[], s: State, f: Filter): Map<CraftMod, number> {
  const out = new Map<CraftMod, number>()
  const list = candidates(mods, s, f).filter(m => m.weight > 0)
  for (const gen of ['prefix', 'suffix'] as const) {
    const side = list.filter(m => m.gen === gen)
    const total = side.reduce((n, m) => n + m.weight, 0)
    if (total > 0) for (const m of side) out.set(m, m.weight / total)
  }
  return out
}

/** Lines per ladder, most likely first; unknown-weight mods listed with no chance. */
export function linesOf (all: readonly CraftMod[], chances: Map<CraftMod, number> | null): Record<Gen, AddLine[]> {
  const groups = new Map<string, AddLine>()
  for (const m of all) {
    const key = `${m.gen}|${m.family}|${template(m.text)}`
    let g = groups.get(key)
    if (!g) {
      g = { gen: m.gen, family: m.family, text: m.text, best: m.tier, worst: m.tier, chance: null, tiers: [] }
      groups.set(key, g)
    }
    const p = chances ? (chances.get(m) ?? null) : null
    g.tiers.push({ mod: m, chance: p })
    if (m.tier < g.best) { g.best = m.tier; g.text = m.text }
    if (m.tier > g.worst) g.worst = m.tier
    if (p != null) g.chance = (g.chance ?? 0) + p
  }
  const out: Record<Gen, AddLine[]> = { prefix: [], suffix: [] }
  for (const g of groups.values()) {
    g.tiers.sort((a, b) => a.mod.tier - b.mod.tier)
    out[g.gen].push(g)
  }
  for (const gen of ['prefix', 'suffix'] as const) {
    out[gen].sort((a, b) => (b.chance ?? -1) - (a.chance ?? -1) || a.text.localeCompare(b.text))
  }
  return out
}

const RARITY_NAME: Record<Rarity, string> = { normal: 'Normal', magic: 'Magic', rare: 'Rare', unique: 'Unique' }

function blank (action: CraftAction, omens: CraftOmen[], item: CraftItem): Outcome {
  return { action, omens, ok: true, destructive: false, rarity: action.becomes ?? item.rarity, mode: 'exact', adds: { prefix: [], suffix: [] }, removes: [], unknown: 0, notes: [], says: [] }
}

function refuse (o: Outcome, why: string): Outcome {
  return { ...o, ok: false, why }
}

/** Mods a removal can pick: never fractured ones or a locked side's; an omen narrows it. */
function removable (item: CraftItem, omens: readonly CraftOmen[]): ItemMod[] {
  const kept = keptMods(item)
  let list = item.mods.filter(m => !kept.includes(m))
  const side = omens.find(o => o.side)?.side
  if (side) list = list.filter(m => m.gen === side)
  if (omens.some(o => o.desecratedOnly)) list = list.filter(m => m.desecrated)
  if (omens.some(o => o.lowest)) {
    const level = (m: ItemMod) => m.mod?.level ?? Infinity
    const low = Math.min(...list.map(level))
    if (Number.isFinite(low)) list = list.filter(m => level(m) === low)
  }
  return list
}

/** What Scouring leaves (PoE 1): Normal with nothing on it, Magic with one
 *  modifier, as it was with two or more (poewiki, Orb of Scouring). */
export const clearedRarity = (was: Rarity, kept: number): Rarity => !kept ? 'normal' : kept === 1 ? 'magic' : was

/** Says that the locked sides stay. */
function sayKept (o: Outcome, keeps: readonly Gen[], more = '') {
  if (!keeps.length) return
  o.says.push(`keeps ${sidesText(keeps)}`)
  o.notes.push(`The ${sidesText(keeps)} cannot be changed, so they stay.${more}`)
}

/** The outcome of using `action` (with `omens` active) on `item`. */
/** The mods a Forgemark can go on: not fractured, desecrated, a unique's own,
 *  or marked already; a Bloodvial's only on a suffix. */
export function markable (item: CraftItem, action: CraftAction): ItemMod[] {
  return item.mods.filter(m => !m.fractured && !m.desecrated && !m.unrevealed && !m.unique && !m.mark && (action.mark !== 'blood' || m.gen === 'suffix'))
}

export function outcomeOf (item: CraftItem, pool: ModPool, action: CraftAction, omens: CraftOmen[] = []): Outcome {
  const o = blank(action, omens, item)
  if (item.rarity === 'unique' && !action.takes.includes('unique')) return refuse(o, "Can't be used on a Unique item.")
  if (action.op === 'architect') {
    if (!item.corrupted) return refuse(o, 'Takes a corrupted item.')
    if ((item as { enchant2?: string | null }).enchant2) return refuse(o, 'Already corrupted twice.')
    o.mode = 'none'
    o.notes.push('Half the time a second corruption enchantment, half the time the item is destroyed (guides; GGG publishes no odds).')
    return o
  }
  if (action.op === 'cultivate' || action.op === 'sacrifice') {
    if (!item.corrupted) return refuse(o, 'Takes a corrupted item.')
    if (!action.takes.includes(item.rarity)) return refuse(o, `Takes a ${action.takes.map(r => RARITY_NAME[r]).join(' or ')} item.`)
    if (action.classes && !action.classes.test(item.itemClass)) return refuse(o, `Doesn't take ${item.itemClass || 'this item'}.`)
    if (action.op === 'sacrifice' && !(item as { enchant?: string | null }).enchant) return refuse(o, 'Needs a corruption enchantment to upgrade.')
    o.mode = 'none'
    o.notes.push(action.op === 'cultivate'
      ? 'A Vaal unique: 1 or 2 of its modifiers replaced from its own pool. Any other unique: replaced by another corrupted unique of its class.'
      : 'Upgrades its corruption enchantment and removes a random modifier.')
    return o
  }
  if (item.corrupted) return refuse(o, 'The item is corrupted: no currency changes it.')
  if (item.mirrored) return refuse(o, 'The item is mirrored: it can\'t be changed.')
  if (!action.takes.includes(item.rarity)) return refuse(o, `Takes a ${action.takes.map(r => RARITY_NAME[r]).join(' or ')} item; this one is ${RARITY_NAME[item.rarity]}.`)
  if (o.rarity === 'rare' && item.rarity !== 'rare' && magicOnly(item.kind)) return refuse(o, NO_RARE)
  // A Fracturing Orb needs "at least 4 Fracturable modifiers", and "Desecrated Modifiers cannot be Fractured".
  const counted = action.op === 'fracture' ? item.mods.filter(m => !m.desecrated) : item.mods
  if (action.minMods && counted.length < action.minMods) return refuse(o, `Needs at least ${action.minMods} modifiers${counted.length < item.mods.length ? " that can be fractured (a desecrated one can't)" : ''}; this item has ${counted.length}.`)
  if (action.classes && !action.classes.test(item.itemClass)) return refuse(o, `Doesn't take ${item.itemClass || 'this item'}.`)
  if (action.maxItemLevel && item.itemLevel > action.maxItemLevel) return refuse(o, `Takes items of level ${action.maxItemLevel} or lower; this one is ${item.itemLevel}.`)
  if (!item.kind) {
    if (['add', 'reroll', 'swap', 'desecrate', 'forgemark'].includes(action.op)) return refuse(o, 'No mod list for this kind of item yet.')
  }
  if (action.op === 'forgemark') {
    // poe2db: "you cannot Forgemark an item that already has a Fractured Modifier".
    if (item.mods.some(m => m.fractured)) return refuse(o, "Has a fractured modifier: it can't be Forgemarked.")
    if (action.mark === 'blood' && item.mods.some(m => m.mark?.kind === 'blood')) return refuse(o, 'Already has a Bloodmark (one per item).')
    if (!markable(item, action).length) return refuse(o, action.mark === 'blood' ? 'No suffix it can mark.' : 'No modifier it can mark.')
    o.mode = 'none'
    // A forge mark: what the Reforging Bench may turn it into, on each side it
    // can go (the marked mod's family is free again). The chance is that of a
    // mark on one of that side's mods, averaged over which one you click.
    if ((action.mark ?? 'forge') === 'forge') {
      const limits = limitsFor(item, item.rarity)
      const seen = new Set<CraftMod>()
      const sum = new Map<CraftMod, number>()
      for (const side of ['prefix', 'suffix'] as const) {
        const on = markable(item, action).filter(m => m.gen === side)
        const f: Filter = { itemLevel: item.itemLevel, minLevel: action.minLevel ?? 0, side }
        for (const t of on) {
          const s = stateOf(item.mods.filter(m => m !== t), limits)
          candidates(pool.mods, s, f).forEach(m => seen.add(m))
          for (const [m, p] of drawOnce(pool.mods, s, f)) sum.set(m, (sum.get(m) ?? 0) + p / on.length)
        }
      }
      const all = [...seen]
      o.unknown = all.filter(m => !(m.weight > 0)).length
      o.adds = linesOf(all, sum.size ? sum : null)
      if (sum.size) o.mode = 'exact'
      if (all.length) o.notes.push('A chance is for a mark on a modifier of that side.')
    }
    o.notes.push(action.mark === 'upgrade'
      ? 'The Reforging Bench raises the marked modifier by one tier and fractures it.'
      : action.mark === 'blood'
        ? 'The Reforging Bench turns the mark into a Bloodforged suffix of this vial (level 65; no weights published, so each as likely).'
        : 'The Reforging Bench turns the mark into a new fractured modifier of the same side, by the usual weights.')
    return o
  }

  const side = omens.find(o => o.side)?.side
  const count = omens.find(o => o.count)?.count ?? action.count ?? 1
  // PoE 1's bench locks and blocks (metamods.ts).
  const meta = metamodsOf(item.game, item.mods)
  const f: Filter = { itemLevel: item.itemLevel, minLevel: action.minLevel ?? 0, side, blocks: blocksOn(item) }
  const base = item.cannotRoll ?? []
  if (base.length && (action.op === 'add' || action.op === 'reroll')) o.notes.push(`Its implicit: can't roll ${typesText(base, 'or')}.`)
  const limits = limitsFor(item, o.rarity)
  if (side) o.notes.push(`Only ${side}es (${omens.find(x => x.side)!.name}).`)
  if (action.minLevel) o.notes.push(`Only modifiers of level ${action.minLevel} or more.`)

  switch (action.op) {
    case 'desecrate': {
      // "Items with Desecrated Modifiers cannot be Desecrated again" (keywords.json, Abyssalify).
      if (item.mods.some(m => m.desecrated)) return refuse(o, "Has a desecrated modifier: it can't be desecrated again.")
      const s = stateOf(item.mods, limits)
      // A bone on an item with no room on the side(s) its mods go on replaces
      // one of that side's mods at random (never a fractured one).
      const full = boneReplaces(item, pool, limits, side)
      if (full) {
        const g = full.sides[0]
        if (full.mark && stateOf(item.mods.filter(m => m !== full.out[0]), limits).free[g] < 1) return refuse(o, `No free ${g} slot.`)
        if (!full.out.length) return refuse(o, `Every ${full.sides.join(' and ')} is fractured: nothing it can replace.`)
        const room: State = { ...s, free: { prefix: full.sides.includes('prefix') ? 1 : 0, suffix: full.sides.includes('suffix') ? 1 : 0 } }
        const list = candidates(pool.desecrated, room, { ...f, itemLevel: 100 })
        if (!list.length) return refuse(o, 'No desecrated modifier fits this item.')
        o.mode = 'none'
        o.destructive = true
        o.adds = linesOf(list, null)
        o.removes = full.out.map(m => ({ mod: m, chance: 1 / full.out.length }))
        o.notes.push(full.mark ? 'It always replaces the Mark of the Abyssal Lord.' : `No room for it, so it replaces one of the ${full.sides.join(' or ')}es at random (1 in ${full.out.length} each; fractured ones stay).`)
        o.notes.push('Desecrated modifiers have no published weights: no chances.')
        return o
      }
      const list = candidates(pool.desecrated, s, { ...f, itemLevel: 100 })
      o.mode = 'none'
      o.adds = linesOf(list, null)
      o.notes.push('Desecrated modifiers have no published weights: no chances.')
      if (!list.length) return refuse(o, 'No desecrated modifier fits this item.')
      return o
    }
    case 'add': {
      const s = stateOf(item.mods, limits)
      const open = side ? s.free[side] : s.free.prefix + s.free.suffix
      if (open < 1) return refuse(o, side ? `No free ${side} slot.` : 'No free prefix or suffix slot.')
      if (meta.blocks.length) {
        o.says.push(`no ${typesText(meta.blocks, 'or')}`)
        o.notes.push(`The item can't roll ${typesText(meta.blocks, 'or')}, so it adds none.`)
      }
      const all = candidates(pool.mods, s, f)
      if (!all.length) return refuse(o, f.blocks?.length ? `No modifier can roll: the item can't roll ${typesText(f.blocks, 'or')}, and no other fits.` : 'No modifier can roll: every family is taken or the item level is too low.')
      const chances = drawMany(pool.mods, s, f, Math.min(count, open))
      o.unknown = all.filter(m => !(m.weight > 0)).length
      if (!chances.size) o.mode = 'none'
      o.adds = linesOf(all, chances.size ? chances : null)
      if (count > 1) o.notes.push(`Adds ${count}: the chance is of each one being among them.`)
      if (omens.some(x => /Homogenising/.test(x.name))) o.notes.push('Homogenising: only modifiers sharing a type with one on the item can roll; the chances shown are for every modifier.')
      return o
    }
    case 'swap': {
      o.destructive = true
      const out = removable(item, omens)
      if (!out.length) return refuse(o, 'No modifier it can remove.')
      o.removes = out.map(m => ({ mod: m, chance: 1 / out.length }))
      const sum = new Map<CraftMod, number>()
      const seen = new Set<CraftMod>()
      for (const r of out) {
        const rest = item.mods.filter(m => m !== r)
        const s = stateOf(rest, limits)
        // A side omen limits what goes, not what comes (sim.ts drops it for the add).
        const fa: Filter = { ...f, side: undefined }
        candidates(pool.mods, s, fa).forEach(m => seen.add(m))
        for (const [m, p] of drawOnce(pool.mods, s, fa)) sum.set(m, (sum.get(m) ?? 0) + p / out.length)
      }
      const all = [...seen]
      o.unknown = all.filter(m => !(m.weight > 0)).length
      if (!sum.size) o.mode = 'none'
      o.adds = linesOf(all, sum.size ? sum : null)
      o.notes.push('Removes a random modifier first: the removed one\'s family can come back too.')
      return o
    }
    case 'remove': {
      o.destructive = true
      const out = removable(item, omens)
      if (!out.length) return refuse(o, omens.some(x => x.desecratedOnly) ? 'No desecrated modifier to remove.' : 'No modifier it can remove.')
      sayKept(o, meta.keeps)
      if (meta.blocks.length) o.notes.push(`"Cannot roll" doesn't protect ${typesText(meta.blocks, 'or')}: it can still remove them.`)
      const k = Math.min(count, out.length)
      o.removes = out.map(m => ({ mod: m, chance: k / out.length }))
      o.mode = 'none'
      if (item.mods.some(m => m.fractured)) o.notes.push('Fractured modifiers stay.')
      return o
    }
    case 'reroll': {
      const kept = keptMods(item)
      o.destructive = kept.length < item.mods.length
      const s = stateOf(kept, limits)
      // Only the blocks that stay on the item count: the new mods roll once the rest are off.
      const stay = metamodsOf(item.game, kept).blocks
      const gone = meta.blocks.filter(b => !stay.includes(b) && !base.includes(b))
      const fr: Filter = { ...f, blocks: blocksOn(item, kept) }
      const all = candidates(pool.mods, s, fr)
      if (!all.length) return refuse(o, 'No modifier can roll on this item.')
      const chances = shares(pool.mods, s, fr)
      sayKept(o, meta.keeps, ' Its open slots can still fill.')
      if (stay.length) {
        o.says.push(`no ${typesText(stay, 'or')}`)
        o.notes.push(`The item keeps its "Cannot roll" modifier, so no ${typesText(stay, 'or')} roll.`)
      }
      if (gone.length) {
        o.says.push(`can roll ${typesText(gone)}`)
        o.notes.push(`Its "Cannot roll" modifier is rerolled away with the other suffixes, so ${typesText(gone)} can roll. "Suffixes Cannot Be Changed" would keep it.`)
      }
      o.mode = chances.size ? 'share' : 'none'
      o.unknown = all.filter(m => !(m.weight > 0)).length
      o.adds = linesOf(all, chances.size ? chances : null)
      const [lo, hi] = rollsOf(action, item.kind, limits)
      o.notes.push(`Rolls ${lo === hi ? lo : `${lo} to ${hi}`} modifiers. A chance is the mod's share of its side's weight, for each one rolled there.`)
      const most = omens.find(x => x.most)?.most
      if (most) {
        // The omen fills its side first (sim.ts), so the split is known; each
        // mod's share within its side is unchanged.
        const other: Gen = most === 'prefix' ? 'suffix' : 'prefix'
        const split = (n: number) => {
          const fresh = Math.max(0, n - kept.length)
          const a = Math.min(s.free[most], fresh)
          const b = Math.min(s.free[other], fresh - a)
          const say = (k: number, g: Gen) => `${k} ${g}${k === 1 ? '' : 'es'}`
          return most === 'prefix' ? `${say(a, most)} and ${say(b, other)}` : `${say(b, other)} and ${say(a, most)}`
        }
        const sp = lo === hi ? split(lo) : `${split(lo)} to ${split(hi)}`
        o.notes.push(`Most ${most}es (${omens.find(x => x.most)!.name}): ${sp}${kept.length ? ' new' : ''}.`)
      }
      if (kept.some(m => m.fractured)) o.notes.push('Fractured modifiers stay.')
      return o
    }
    case 'clear': {
      const kept = keptMods(item)
      o.mode = 'none'
      if (meta.keeps.length && kept.length === item.mods.length) return refuse(o, 'No modifier it can remove.')
      o.destructive = kept.length < item.mods.length
      o.removes = item.mods.filter(m => !kept.includes(m)).map(m => ({ mod: m, chance: 1 }))
      o.rarity = clearedRarity(item.rarity, kept.length)
      sayKept(o, meta.keeps)
      if (kept.length) o.notes.push(`With ${kept.length === 1 ? 'one modifier' : `${kept.length} modifiers`} left the item is ${RARITY_NAME[o.rarity]}.`)
      return o
    }
    case 'values':
      o.mode = 'none'
      sayKept(o, meta.keeps, ' Their numbers stay too.')
      o.notes.push('Rerolls the numbers of every modifier within its tier; no modifier changes.')
      return o
    case 'corrupt':
      o.mode = 'none'
      o.notes.push('Corrupts the item: unchanged, a corrupted modifier, rerolled, or (PoE 1) sockets and links change. After that, no currency changes it.')
      if (meta.keeps.length) {
        o.says.push(`keeps ${sidesText(meta.keeps)} if rerolled`)
        o.notes.push(`If it is rerolled as a rare, the ${sidesText(meta.keeps)} stay.`)
      }
      return o
    case 'fracture': {
      const out = item.mods.filter(m => !m.fractured && !m.desecrated)
      if (item.fractured || item.mods.some(m => m.fractured)) return refuse(o, 'The item is already fractured.')
      o.removes = out.map(m => ({ mod: m, chance: 1 / out.length }))
      o.mode = 'none'
      o.notes.push('Locks one of these in place (listed with its chance of being the one).')
      return o
    }
    case 'essence':
      return refuse(o, 'Pick an essence from the essence list.')
  }
  return o
}

// PoE 2 essences that swap a mod on a Rare item (the rest upgrade a Magic item to Rare).
// Every alloy swaps: "Removes a random modifier and augments a Rare item with a
// new guaranteed modifier".
export const POE2_SWAP_ESSENCE = /^Perfect |^Bloodbound Essence$|^Essence of (?:Hysteria|Delirium|Horror|Insanity|the Abyss|the Breach|the Sanguar)$| Alloy$/

// PoE 1's essences that only take a Normal item.
const POE1_LOW_ESSENCE = /^(?:Whispering|Muttering|Weeping|Wailing) /

// An emotion's mod by its wording, its Prefix and Suffix versions as one: they
// share a family ("(40-60)% increased Effect of Suffixes" / "of Prefixes").
const eitherSide = (wording: string) => wording.replace(/\b(?:Prefix|Suffix)(?:es)?\b/g, 'side')
/** Whether a copied mod the jewel's own list doesn't have is this emotion's. */
const isEmotionMod = (m: ItemMod, add: EssenceMod) =>
  !m.mod && m.lines.length > 0 && eitherSide(m.lines.map(itemLineWording).join('\n')) === eitherSide(template(add.text))

/** The (removed, added) pairs a Liquid Emotion can make: the added mod needs
 *  room on its side once the removed one is gone, and no mod of its family left. */
export function emotionPairs (item: CraftItem, emotion: EssenceMod): Array<{ gone: ItemMod, add: EssenceMod }> {
  const limits = limitsFor(item, 'rare')
  const out: Array<{ gone: ItemMod, add: EssenceMod }> = []
  for (const gone of removable(item, [])) {
    const rest = item.mods.filter(m => m !== gone)
    const s = stateOf(rest, limits)
    for (const add of [emotion, ...(emotion.emotion?.alts ?? [])]) {
      if (s.free[add.gen] > 0 && !rest.some(m => isEmotionMod(m, add)) && !familyParts(add.family).some(x => s.families.has(x))) out.push({ gone, add })
    }
  }
  return out
}

/** The mods a Liquid Emotion can add to the item now (one, or each of its two
 *  that fits), in its own order. */
export function emotionAdds (item: CraftItem, emotion: EssenceMod): EssenceMod[] {
  const fit = new Set(emotionPairs(item, emotion).map(p => p.add))
  return [emotion, ...(emotion.emotion?.alts ?? [])].filter(a => fit.has(a))
}

/** A Liquid Emotion on a rare jewel: a random modifier goes, its crafted one comes. */
function emotionOutcome (o: Outcome, item: CraftItem, emotion: EssenceMod): Outcome {
  if (item.rarity !== 'rare') return refuse(o, 'Liquid Emotions take a Rare jewel.')
  o.rarity = 'rare'
  o.destructive = true
  const pairs = emotionPairs(item, emotion)
  if (!pairs.length) return refuse(o, removable(item, []).length ? 'No room for its modifier once one is gone.' : 'No modifier it can remove.')
  // Craft takes the removal to leave room (as with a Perfect essence); the game's own rule isn't published.
  const gone = [...new Set(pairs.map(p => p.gone))]
  o.removes = gone.map(m => ({ mod: m, chance: 1 / gone.length }))
  o.notes.push('Removes a random modifier, then adds its own, crafted.')
  if (emotion.emotion?.alts?.length) o.notes.push('It adds one of its two modifiers: which one isn\'t published, so Craft picks one that fits.')
  return o
}

/** An essence's outcome: its guaranteed mod, and what it removes or rolls besides. */
/** Whether the item has a mod only an essence gives: one the simulator added
 *  from an essence, or one whose text no orb rolls on this kind of item. */
export function hasEssenceMod (item: CraftItem, pool: ModPool): boolean {
  const normal = new Set(pool.mods.map(m => template(m.text)))
  const only = new Set(pool.essences.map(e => template(e.text)).filter(t => !normal.has(t)))
  return item.mods.some(m => !!m.mod && (pool.essences.some(e => e.essence === m.mod!.name) || only.has(template(m.mod.text))))
}

/** The sides an essence's mod can go on with these mods on the item: a free
 *  slot there and no mod of its family. One side for most; both for PoE 2's
 *  Essence of the Abyss when both have room. */
export function essenceSides (mods: readonly ItemMod[], limits: Limits, essence: EssenceMod): Gen[] {
  const s = stateOf(mods, limits)
  if (familyParts(essence.family).some(x => s.families.has(x))) return []
  return sidesOf(essence).filter(g => s.free[g] > 0)
}

/** "prefix", or "prefix or suffix" for an essence that can add either. */
const sideWords = (e: EssenceMod) => sidesOf(e).join(' or ')

export function essenceOutcome (item: CraftItem, pool: ModPool, essence: EssenceMod, action: CraftAction, omens: CraftOmen[] = []): Outcome {
  const o = blank(action, omens, item)
  o.forced = essence
  o.mode = 'none'
  if (item.corrupted) return refuse(o, 'The item is corrupted: no currency changes it.')
  if (item.mirrored) return refuse(o, 'The item is mirrored: it can\'t be changed.')
  if (essence.emotion) return emotionOutcome(o, item, essence)
  if (sidesOf(essence).length > 1) o.notes.push(`Adds ${sidesOf(essence).map(g => `a ${g}`).join(' or ')} (${essence.text.replace(/\n/g, ' / ')}).`)
  if (magicOnly(item.kind)) return refuse(o, NO_RARE)
  if (item.game === 'poe2') {
    // One essence modifier per item. Alloys share the essences' table, so Craft counts them in this rule (open: the
    // game's own rule isn't published).
    if (hasEssenceMod(item, pool)) return refuse(o, 'The item already has an essence or alloy modifier: one per item.')
    const swap = POE2_SWAP_ESSENCE.test(essence.essence)
    const takes: Rarity = swap ? 'rare' : 'magic'
    if (item.rarity !== takes) return refuse(o, `${essence.essence} takes a ${RARITY_NAME[takes]} item.`)
    o.rarity = 'rare'
    const limits = limitsFor(item, 'rare')
    if (swap) {
      o.destructive = true
      const out = removable(item, omens)
      if (!out.length) return refuse(o, 'No modifier it can remove.')
      // The guaranteed mod must fit once one is gone: its side (either side, for
      // the Abyss) needs a slot after the removal. Craft takes only such a
      // removal (as sim.ts does), so those are the mods that can go, each as likely.
      const fits = out.filter(r => essenceSides(item.mods.filter(m => m !== r), limits, essence).length > 0)
      if (!fits.length) return refuse(o, `No room for its ${sideWords(essence)}.`)
      o.removes = fits.map(m => ({ mod: m, chance: 1 / fits.length }))
      o.notes.push('Removes a random modifier, then adds the guaranteed one.')
      return o
    }
    const s = stateOf(item.mods, limits)
    if (familyParts(essence.family).some(x => s.families.has(x))) return refuse(o, 'The item already has a modifier of that family.')
    if (!essenceSides(item.mods, limits, essence).length) return refuse(o, `No free ${sideWords(essence)} slot.`)
    o.notes.push('Upgrades to Rare, adding the guaranteed modifier.')
    return o
  }
  // The game: "You can't use this currency on items with a modifier that affects mod outcomes."
  const stopper = essenceStopper(item)
  if (stopper) return refuse(o, `Can't be used on an item with "${stopper}".`)
  // PoE 1: a Normal or Rare item is reforged as Rare with the guaranteed mod and 3 to 5 random ones.
  // Whispering to Wailing: "left click a normal item to apply it"; Screaming up: "a normal or rare item".
  if (item.rarity !== 'normal' && POE1_LOW_ESSENCE.test(essence.essence)) return refuse(o, 'Takes a Normal item.')
  if (item.rarity !== 'normal' && item.rarity !== 'rare') return refuse(o, 'Takes a Normal or Rare item.')
  o.rarity = 'rare'
  o.destructive = item.mods.some(m => !m.fractured)
  const kept = item.mods.filter(m => m.fractured)
  const s = stateOf(kept, limitsFor(item, 'rare'))
  if (familyParts(essence.family).some(x => s.families.has(x))) return refuse(o, 'A fractured modifier of that family stays on the item.')
  const side = sidesOf(essence).find(g => s.free[g] > 0)
  if (!side) return refuse(o, `No free ${sideWords(essence)} slot (fractured modifiers stay).`)
  const after = { free: { ...s.free, [side]: s.free[side] - 1 }, families: new Set([...s.families, ...familyParts(essence.family)]) }
  // An item with a bench block never gets here: only its implicit's are left.
  const f: Filter = { itemLevel: item.itemLevel, minLevel: 0, blocks: blocksOn(item, kept) }
  const all = candidates(pool.mods, after, f)
  const chances = shares(pool.mods, after, f)
  o.mode = chances.size ? 'share' : 'none'
  o.adds = linesOf(all, chances.size ? chances : null)
  o.notes.push('Reforges the item as Rare: the guaranteed modifier and 3 to 5 random ones. A chance is the mod\'s share of its side\'s weight.')
  return o
}

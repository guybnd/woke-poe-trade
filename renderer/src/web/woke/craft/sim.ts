// The Craft tool's simulator: press a currency and get one real result, drawn
// with the same chances the lists show (engine.ts), so you can try a craft,
// undo, and go on. Pure: the item, the data and a random source in, the next
// item out. Both games; PoE 2's bones, the Well of Souls and runes included.
import type { CraftAction, CraftOmen } from './actions'
import { boneReplaces, clearedRarity, emotionPairs, essenceOutcome, essenceSides, limitsFor, markable, outcomeOf, rollsOf } from './engine'
import type { CraftItem, ItemMod } from './item'
import { keptMods, metamodsOf, sidesText } from './metamods'
import type { CraftMod, EssenceMod, Gen, ModPool } from './pool'
import { essenceAsMod, familyParts, itemLineWording, sidesOf, template } from './pool'
import type { ImplicitRoll } from './implicits'
import { cultivate, sacrifice, type SpecialData } from './special'

export type Random = () => number

// The lord a Necromancy-style omen narrows a bone to.
export type Lord = 'Ulaman' | 'Amanamu' | 'Kurgal'

export interface SimItem extends CraftItem {
  // Runes socketed here (their names), in order.
  runes: string[]
  // Runes the copy already had: their lines (sockets with them count as full).
  runeLines: string[]
  sockets: number
  // How many of its sockets those fill (all the copy had); ones added here are free.
  runeSockets?: number
  // Its implicits where Craft changed them (a PoE 1 Vaal Orb's, or the base's own
  // once uncorrupted); left out, the copy's.
  implicits?: string[]
  // The item just before Craft corrupted it: what Uncorrupt brings back.
  before?: SimItem
  // Corrupted enchantment added by a Vaal Orb here.
  enchant: string | null
  // A second one, from an Architect's Orb (PoE 2).
  enchant2?: string | null
  // The notables its anoint allocates (PoE 2: instilled); most amulets take one.
  anoints?: string[]
  // An Architect's Orb that failed: the item is gone.
  // Gone: an Architect's Orb that failed (true), or a unique a Vaal Cultivation Orb replaced (its stamp).
  destroyed?: boolean | string
}

export interface Step {
  item: SimItem
  // What was pressed, for the steps strip ("Exalted Orb", "Rune", "Reveal").
  label: string
  // What changed ("Added +34 to maximum Life"), and how likely that was.
  note: string
  odds: string
  // The currency's name (for its icon), when one was used.
  used?: string
  // Every currency it took, when more than one (an anoint's three oils); spent counts these.
  uses?: string[]
  // A roll set from the card's bar: which mod (its place on the item) and line, so moves in a row are one step.
  rollAt?: number
  rollLine?: number
}

/** A mod line with a PoE 2 Aldur rune's transform on it: "Adds 3 to 5 Fire Damage" -> "... Cold Damage". */
export function transformLine (line: string, t: Record<string, string> | undefined) {
  if (!t) return line
  return line.replace(/\b(Fire|Cold|Lightning)\b/g, w => t[w] ?? w)
}

/** A rolled line: every "(a-b)" range in the data's text replaced by a number in it. */
export function rollText (text: string, rnd: Random): string {
  return text.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, (_, a: string, b: string) => {
    const lo = Number(a)
    const hi = Number(b)
    const dp = Math.max((a.split('.')[1] ?? '').length, (b.split('.')[1] ?? '').length)
    if (!dp) return String(Math.min(lo, hi) + Math.floor(rnd() * (Math.abs(hi - lo) + 1)))
    const f = 10 ** dp
    return String(Math.round((Math.min(lo, hi) + rnd() * Math.abs(hi - lo)) * f) / f)
  })
}

const COPY_RANGE = /-?[\d.]+(\(-?[\d.]+--?[\d.]+\))/g

/**
 * A mod's lines with new numbers in their tier's ranges. A line from an
 * advanced copy carries its own range ("177(170-179)%"): that one is used and
 * kept; otherwise the data's tier text gives it.
 */
export function rerolled (m: ItemMod, rnd: Random): string[] {
  const data = m.mod?.text.split('\n') ?? []
  const count = Math.max(m.lines.length, data.length)
  return Array.from({ length: count }, (_, j) => {
    const line = m.lines[j]
    if (line && COPY_RANGE.test(line)) {
      COPY_RANGE.lastIndex = 0
      return line.replace(COPY_RANGE, (_, r: string) => `${rollText(r, rnd).replace(/^\(|\)$/g, '')}${r}`)
    }
    COPY_RANGE.lastIndex = 0
    // Nothing to roll in this line: it stays as the item has it ("+3 to Level
    // of all Attack Skills", from an older patch than the data's "+2").
    if (line && data[j] != null && !/\(-?[\d.]+--?[\d.]+\)/.test(data[j])) return line
    return data[j] != null ? rollKeep(data[j], rnd) : line ?? ''
  })
}

/** A rolled line that keeps each number's tier range, as an advanced copy shows it: "+10(6-10)% to X". */
export function rollKeep (text: string, rnd: Random): string {
  return text.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, (r: string) => `${rollText(r, rnd)}${r}`)
}

/** A mod from the data as an item mod, numbers rolled. */
export function rolledMod (mod: CraftMod, rnd: Random, extra: Partial<ItemMod> = {}): ItemMod {
  return {
    gen: mod.gen,
    name: mod.name,
    tier: mod.tier,
    lines: mod.text.split('\n').map(l => rollKeep(l, rnd)),
    tags: [],
    fractured: false,
    crafted: false,
    desecrated: false,
    unrevealed: false,
    mod,
    ...extra
  }
}

/** An essence's guaranteed mod as an item mod. Essence of the Breach's is a
 *  "guaranteed Fractured Crafted modifier" (its own text). */
function essenceMod (e: EssenceMod, rnd: Random): ItemMod {
  const breach = e.essence === 'Essence of the Breach'
  return {
    gen: e.gen,
    name: e.essence,
    lines: e.text.split('\n').map(l => rollText(l, rnd)),
    tags: [],
    fractured: breach,
    crafted: breach,
    desecrated: false,
    unrevealed: false,
    mod: essenceAsMod(e)
  }
}

export const modText = (m: ItemMod) => m.unrevealed ? `Unrevealed desecrated ${m.gen}` : m.lines.join(' / ')

/** A chance as Craft writes it: "24%", "3.1%", "<0.1%". */
export function pct (p: number) {
  const v = p * 100
  if (v >= 10) return `${v.toFixed(0)}%`
  if (v >= 0.1) return `${v.toFixed(1)}%`
  return v > 0 ? '<0.1%' : '0%'
}

/** What a press says when no weight is known for the mods it adds. */
export const UNKNOWN_ODDS = 'Odds unknown: no weights for these mods (each taken as equally likely)'

/** One pick, weighted. */
function weighted<T> (list: Array<{ x: T, w: number }>, rnd: Random): T | null {
  const total = list.reduce((n, e) => n + e.w, 0)
  if (!(total > 0)) return null
  let r = rnd() * total
  for (const e of list) { r -= e.w; if (r <= 0) return e.x }
  return list[list.length - 1].x
}

const one = <T>(list: readonly T[], rnd: Random): T => list[Math.floor(rnd() * list.length)]

/** A mod a Divine Orb rerolls: a rolled or unique mod, not a fractured one (locked, roll and all). */
export const divinable = (m: ItemMod) => Boolean((m.mod || m.unique) && !m.unrevealed && !m.fractured)

/** The mods a Divine Orb rerolls on this item: not a side its bench mod locks (PoE 1). */
export function divinableOn (item: Pick<CraftItem, 'game' | 'mods'>): ItemMod[] {
  const { keeps } = metamodsOf(item.game, item.mods)
  return item.mods.filter(m => divinable(m) && !keeps.includes(m.gen))
}

/** ", kept the suffixes", when a bench mod locks a side. */
function keptNote (item: CraftItem) {
  const { keeps } = metamodsOf(item.game, item.mods)
  return keeps.length ? `, kept the ${sidesText(keeps)}` : ''
}

/** Adds one mod the way `action` does (its minimum level, an omen's side). */
function addOne (item: SimItem, pool: ModPool, action: CraftAction, omens: CraftOmen[], rnd: Random): { item: SimItem, mod: ItemMod, chance: number, line: number } | null {
  const single = omens.filter(o => !o.count)
  const out = outcomeOf(item, pool, { ...action, op: 'add', takes: ['normal', 'magic', 'rare'], becomes: undefined, count: 1, minMods: undefined }, single)
  if (!out.ok) return null
  const tiers = [...out.adds.prefix, ...out.adds.suffix].flatMap(l => l.tiers.map(t => ({ x: { t, l }, w: t.chance ?? 0 })))
  let got = weighted(tiers, rnd)
  // No weights known (PoE 2's flasks and jewels): every mod as likely.
  if (!got) {
    const all = tiers.map(e => e.x)
    if (!all.length) return null
    got = one(all, rnd)
  }
  const mod = rolledMod(got.t.mod, rnd)
  return { item: { ...item, mods: [...item.mods, mod] }, mod, chance: got.t.chance ?? 0, line: got.l.chance ?? 0 }
}

/** Mods a removal can take (fractured ones and a locked side's never; an omen narrows it). */
function removable (item: SimItem, pool: ModPool, action: CraftAction, omens: CraftOmen[]): ItemMod[] {
  const out = outcomeOf(item, pool, { ...action, op: 'remove', count: 1 }, omens)
  return out.ok ? out.removes.map(r => r.mod) : []
}

export interface PressResult { item: SimItem, note: string, odds: string }

/** One press of `action` on the item: a real result, drawn at random. null when it can't be used. */
export interface PressExtra {
  corruptions?: string[]
  // The implicits it can give (PoE 1), with their chances.
  implicits?: ImplicitRoll[]
  game: 'poe1' | 'poe2'
  socketable?: boolean
  // The Vaal Orb's outcomes for this item (corruptShape).
  shape?: CorruptShape
  // PoE 2's special corruption data (special.ts), once loaded.
  special?: SpecialData | null
  // The mod a Forgemark goes on: the one clicked.
  target?: ItemMod
  // A unique's white base and its mods: what a Vaal Orb that makes it a Rare builds on.
  white?: { item: SimItem, pool: ModPool } | null
}

/** public/data/poe2/forgemarks.json: the Bloodforged suffixes per mod-tiers kind, from the game files (scripts/build-poe2-forgemarks.mjs). */
export interface ForgeData {
  level: number
  blood: Record<string, Array<{ text: string, vials: string[] }>>
}

export function press (item: SimItem, pool: ModPool, action: CraftAction, omens: CraftOmen[], rnd: Random, extra: PressExtra): PressResult | null {
  const r = pressed(item, pool, action, omens, rnd, extra)
  return r && !item.corrupted && r.item.corrupted ? { ...r, item: { ...r.item, before: item } } : r
}

function pressed (item: SimItem, pool: ModPool, action: CraftAction, omens: CraftOmen[], rnd: Random, extra: PressExtra): PressResult | null {
  if (item.destroyed) return null
  if (action.op === 'architect') return architect(item, rnd, extra)
  if (action.op === 'cultivate') return item.corrupted ? cultivate(item, extra.special ?? null, rnd) : null
  if (action.op === 'sacrifice') return item.corrupted ? sacrifice(item, extra.special ?? null, rnd) : null
  if (item.corrupted) return null
  const check = outcomeOf(item, pool, action, omens)
  if (!check.ok) return null
  if (action.op === 'forgemark') return forgemark(item, action, extra.target)
  const becomes = action.becomes ?? item.rarity
  switch (action.op) {
    case 'add': {
      const count = Math.max(1, omens.find(o => o.count)?.count ?? action.count ?? 1)
      let next: SimItem = { ...item, rarity: becomes }
      const notes: string[] = []
      let odds = ''
      for (let i = 0; i < count; i++) {
        const r = addOne(next, pool, action, omens, rnd)
        if (!r) break
        next = r.item
        notes.push(modText(r.mod))
        if (!odds) odds = r.chance > 0 ? `This tier: ${pct(r.chance)} · this line: ${pct(r.line)}` : UNKNOWN_ODDS
      }
      if (!notes.length) return null
      return { item: next, note: `Added ${notes.join(', and ')}`, odds }
    }
    case 'swap': {
      const out = removable(item, pool, action, omens)
      if (!out.length) return null
      const gone = one(out, rnd)
      const rest: SimItem = { ...item, mods: item.mods.filter(m => m !== gone) }
      const r = addOne(rest, pool, { ...action, op: 'add' }, omens.filter(o => !o.side && !o.lowest), rnd)
      if (!r) return { item: rest, note: `Removed ${modText(gone)}; nothing could be added`, odds: `Each of ${out.length} could go` }
      return { item: r.item, note: `Removed ${modText(gone)}, added ${modText(r.mod)}`, odds: `Removed: 1 in ${out.length} · added: ${r.chance > 0 ? `tier ${pct(r.chance)}` : 'odds unknown'}` }
    }
    case 'remove': {
      let next = item
      const gone: ItemMod[] = []
      const count = omens.find(o => o.count)?.count ?? action.count ?? 1
      let pool1 = 0
      for (let i = 0; i < count; i++) {
        const out = removable(next, pool, action, omens)
        if (!out.length) break
        pool1 ||= out.length
        const g = one(out, rnd)
        gone.push(g)
        next = { ...next, mods: next.mods.filter(m => m !== g) }
      }
      if (!gone.length) return null
      return { item: next, note: `Removed ${gone.map(modText).join(', and ')}`, odds: `Each of ${pool1} could go` }
    }
    case 'reroll': {
      // Fractured mods and a locked side's stay; the rest roll anew, lo to hi mods.
      let next: SimItem = { ...item, rarity: becomes, mods: keptMods(item) }
      const [lo, hi] = rollsOf(action, item.kind)
      const n = lo + Math.floor(rnd() * (hi - lo + 1))
      const most = omens.find(o => o.most)?.most
      const added: string[] = []
      for (let i = next.mods.length; i < n; i++) {
        const side = most && freeOf(next)[most] > 0 ? [{ name: 'most', on: [], side: most, text: '' } as CraftOmen] : []
        const r = addOne(next, pool, { ...action, op: 'add' }, side, rnd)
        if (!r) break
        next = r.item
        added.push(modText(r.mod))
      }
      return { item: next, note: `Rolled ${added.length} new modifier${added.length === 1 ? '' : 's'}${keptNote(item)}`, odds: `${lo === hi ? lo : `${lo} to ${hi}`} modifiers, each by its weight` }
    }
    case 'clear': {
      const kept = keptMods(item)
      const locked = keptNote(item)
      const rarity = clearedRarity(item.rarity, kept.length)
      // The rare's own name goes with its mods, as Back to white, unless it stays Rare.
      return { item: { ...item, rarity, name: rarity === 'rare' ? item.name : item.base, mods: kept }, note: locked ? `Removed ${check.removes.map(r => modText(r.mod)).join(', and ')}${locked}` : 'Removed every modifier', odds: 'Always' }
    }
    case 'values': {
      const rolls = divinableOn(item)
      return {
        item: { ...item, mods: item.mods.map(m => rolls.includes(m) ? { ...m, lines: rerolled(m, rnd) } : m) },
        note: `Rerolled every number within its tier${keptNote(item)}`,
        odds: 'Each number anywhere in its tier'
      }
    }
    case 'fracture': {
      const out = check.removes.map(r => r.mod)
      const f = one(out, rnd)
      return { item: { ...item, fractured: true, mods: item.mods.map(m => m === f ? { ...m, fractured: true } : m) }, note: `Fractured ${modText(f)}`, odds: `1 in ${out.length}` }
    }
    case 'desecrate': {
      const side = omens.find(o => o.side)?.side
      const free = freeOf(item)
      // No room on the side(s) its mods go on: it replaces one of those at random.
      const full = boneReplaces(item, pool, limitsFor(item), side)
      const gone = full?.out.length ? one(full.out, rnd) : null
      if (full && !gone) return null
      const sides = full ? full.mark ? full.sides : [gone!.gen] : (['prefix', 'suffix'] as const).filter(g => (!side || g === side) && free[g] > 0 && pool.desecrated.some(d => d.gen === g))
      if (!sides.length) return null
      const g = one(sides, rnd)
      const lord = omens.find(o => o.lord)
      const veiled: ItemMod = {
        gen: g,
        name: '',
        lines: [],
        tags: [],
        fractured: false,
        crafted: false,
        desecrated: true,
        unrevealed: true,
        veil: { lord: lord?.lord, minLevel: action.minLevel }
      }
      if (gone) {
        return {
          item: { ...item, mods: [...item.mods.filter(m => m !== gone), veiled] },
          note: `Replaced ${modText(gone)} with an unrevealed desecrated ${g}${lord ? ` (${lord.lord} only)` : ''}`,
          odds: full!.mark ? 'The Mark of the Abyssal Lord: always' : `No room: 1 in ${full!.out.length} of the ${g}es replaced`
        }
      }
      return {
        item: { ...item, mods: [...item.mods, veiled] },
        note: `Added an unrevealed desecrated ${g}${lord ? ` (${lord.lord} only)` : ''}`,
        odds: side ? 'Side set by the omen' : sides.length > 1 ? 'Prefix or suffix: 1 in 2' : `Only a ${g} had room`
      }
    }
    case 'corrupt':
      return corrupt(item, pool, rnd, extra)
  }
  return null
}

/** A Forgemark on the clicked mod: forge and blood marks take its place, an
 *  Upgrading one sits on it. Nothing happens off a mod it can mark. */
function forgemark (item: SimItem, action: CraftAction, target: ItemMod | undefined): PressResult | null {
  if (!target || !markable(item, action).includes(target)) return null
  const kind = action.mark ?? 'forge'
  const grade = action.id.endsWith(':greater') ? 'Greater' : action.id.endsWith(':perfect') ? 'Perfect' : undefined
  const mark: NonNullable<ItemMod['mark']> = { kind, ...(grade ? { grade } : {}), ...(action.minLevel ? { minLevel: action.minLevel } : {}), ...(action.vial ? { vial: action.vial } : {}) }
  const marked: ItemMod = kind === 'upgrade'
    ? { ...target, mark }
    : { gen: target.gen, name: '', lines: [], tags: [], fractured: false, crafted: false, desecrated: false, unrevealed: false, mark }
  const what = kind === 'upgrade' ? 'an Upgrading Forgemark on' : kind === 'blood' ? `a Bloodmark (${action.vial}) in place of` : `a${grade ? ` ${grade}` : ''} Forgemark in place of`
  return { item: { ...item, mods: item.mods.map(m => m === target ? marked : m) }, note: `Put ${what} ${modText(target)}`, odds: 'Your pick' }
}

/** What a mark shows on the item. */
export const markLabel = (m: ItemMod) => !m.mark
  ? ''
  : m.mark.kind === 'upgrade' ? 'Upgrading Forgemark' : m.mark.kind === 'blood' ? `Bloodmark (${m.mark.vial})` : `${m.mark.grade ? `${m.mark.grade} ` : ''}Forgemark`

/** The Reforging Bench: every mark at once becomes a fractured mod. A forge mark
 *  rolls a new mod on its side by the usual weights (Greater: level 35+,
 *  Perfect: 50+); an Upgrading mark raises its mod one tier (past the item's
 *  level); a Bloodmark becomes one of its vial's Bloodforged suffixes. */
export function reforge (item: SimItem, pool: ModPool, forge: ForgeData | null, rnd: Random): PressResult | null {
  const marks = item.mods.filter(m => m.mark)
  if (!marks.length) return null
  let next: SimItem = item
  const notes: string[] = []
  for (const mk of marks) {
    const mark = mk.mark!
    const rest: SimItem = { ...next, mods: next.mods.filter(m => m !== mk) }
    let got: ItemMod | null = null
    if (mark.kind === 'upgrade') {
      // The same stat one tier up: a family can hold several stats with their own tiers.
      const better = mk.mod && pool.mods.find(m => m.family === mk.mod!.family && m.gen === mk.gen && m.tier === mk.mod!.tier - 1 && template(m.text) === template(mk.mod!.text))
      got = better ? rolledMod(better, rnd) : { ...mk }
      if (!better) notes.push(`${modText(mk)} was already its best tier`)
    } else if (mark.kind === 'blood') {
      const list = (forge?.blood[pool.kind] ?? []).filter(r => r.vials.includes(mark.vial ?? ''))
      if (list.length) {
        const r = one(list, rnd)
        const level = forge?.level ?? 65
        got = rolledMod({ name: 'of Blood', gen: 'suffix', family: `Bloodforged: ${r.text}`, level, text: r.text, weight: 0, tier: 1, tiers: 1 }, rnd)
      }
    } else {
      const side = [{ name: 'mark', on: [], side: mk.gen, text: '' } as CraftOmen]
      const base: CraftAction = { id: 'reforge', name: 'Reforging Bench', game: 'poe2', group: 'forge', takes: ['rare'], op: 'add', ...(mark.minLevel ? { minLevel: mark.minLevel } : {}), text: '' }
      got = addOne(rest, pool, base, side, rnd)?.mod ?? null
    }
    if (!got) { notes.push(`a ${markLabel(mk)} found nothing to become`); next = rest; continue }
    const fractured: ItemMod = { ...got, fractured: true }
    delete fractured.mark
    next = { ...next, mods: next.mods.map(m => m === mk ? fractured : m) }
    if (mark.kind !== 'upgrade' || fractured.mod !== mk.mod) notes.push(modText(fractured))
  }
  return {
    item: { ...next, fractured: true },
    note: `Reforged ${marks.length} mark${marks.length === 1 ? '' : 's'}: ${notes.join(', ')}`,
    odds: marks.some(m => m.mark!.kind === 'blood') ? 'Bloodforged: each as likely (no weights published)' : 'Each by its weight'
  }
}

/** The free prefix and suffix slots, with a rune's extra room. */
export function freeOf (item: CraftItem): Record<Gen, number> {
  const l = limitsFor(item)
  const used = { prefix: 0, suffix: 0 }
  for (const m of item.mods) if (!m.unique) used[m.gen]++
  return { prefix: Math.max(0, l.prefix - used.prefix), suffix: Math.max(0, l.suffix - used.suffix) }
}

/** What a Vaal Orb can do to this item (PoE 2, 1.0; see scratch research). */
export interface CorruptShape {
  // Armour, shields, foci and martial weapons: +1 augment socket past the limit.
  socketable: boolean
  // Wands, staves, flasks and charms: quality up to 23% instead.
  qualityUp: boolean
  // A unique: its values multiplied (×0.78–1.22) instead of mods rerolled.
  unique: boolean
  // Headhunter's own corruption enchantments.
  headhunter?: string[]
  // Strugglescream: can be corrupted into a rare.
  toRare?: boolean
  // Jewellery, jewels, quivers and flasks (PoE 1): no sockets or links to reroll.
  socketless?: boolean
}
// Maxroll's 1.0 corruption page: caster weapons, flasks and charms get quality, not a socket.
const QUALITY_UP = /^(?:Wands|Staves|Life Flasks|Mana Flasks|Flasks|Charms)$/
// Armour, shields, foci and martial weapons gain a socket; jewellery, jewels and quivers never.
const NO_SOCKET = /^(?:Rings|Amulets|Belts|Jewels|Quivers|Waystones|Tablets|Relics)$/
// PoE 1's classes whose copy has no "Sockets:" line, past the ones above.
const SOCKETLESS_1 = /^(?:Abyss Jewels|(?:Life|Mana|Hybrid|Utility) Flasks|Tinctures)$/
export function corruptShape (itemClass: string, rarity: string, hasRunes: boolean, name = '', special: SpecialData | null = null): CorruptShape {
  const qualityUp = QUALITY_UP.test(itemClass)
  // A unique has no mod list, so no rune list either: its class decides.
  const socketable = !qualityUp && !NO_SOCKET.test(itemClass) && (hasRunes || rarity === 'unique')
  return {
    socketable,
    qualityUp,
    unique: rarity === 'unique',
    // 1.0: Headhunter can gain one of its own enchantments, Strugglescream can become a rare.
    headhunter: rarity === 'unique' && name === 'Headhunter' ? special?.headhunter ?? [] : undefined,
    toRare: rarity === 'unique' && name === 'Strugglescream',
    ...(NO_SOCKET.test(itemClass) || SOCKETLESS_1.test(itemClass) ? { socketless: true } : {})
  }
}

/** The Vaal Orb's outcomes, as the window lists them. Their odds aren't published. */
export function corruptOutcomes (game: 'poe1' | 'poe2', enchants: string[], shape: CorruptShape | boolean = true, implicits: ImplicitRoll[] = []): Array<{ id: string, label: string, list?: string[], chances?: number[] }> {
  if (game === 'poe2') {
    const sh: CorruptShape = typeof shape === 'boolean' ? { socketable: shape, qualityUp: false, unique: false } : shape
    return [
      { id: 'none', label: 'No change: only Corrupted' },
      { id: 'enchant', label: 'Gains a corrupted enchantment', list: enchants },
      sh.unique
        ? { id: 'multiply', label: 'Each modifier\'s values ×0.78–1.22 (can pass its range)' }
        : { id: 'reroll', label: '1 to 3 modifiers rerolled' },
      ...(sh.socketable ? [{ id: 'socket', label: 'Gains an augment socket, past the limit' }] : []),
      ...(sh.qualityUp ? [{ id: 'quality', label: 'Quality raised, up to 23%' }] : []),
      ...(sh.headhunter?.length ? [{ id: 'headhunter', label: 'Gains a Headhunter enchantment', list: sh.headhunter }] : []),
      ...(sh.toRare ? [{ id: 'to-rare', label: "Becomes a Rare (what it rolls then isn't published)" }] : [])
    ]
  }
  return [
    { id: 'none', label: 'No change: only Corrupted' },
    { id: 'implicit', label: 'Gains a corrupted implicit, in place of its own', ...(implicits.length ? { list: implicits.map(x => x.text), chances: implicits.map(x => x.chance) } : {}) },
    ...(typeof shape === 'object' && shape.socketless ? [] : [{ id: 'sockets', label: 'Sockets and links reroll' }]),
    { id: 'brick', label: 'Rerolled as a rare with new modifiers' }
  ]
}

/** Those it can really give: no enchantment where the class has none in the data. */
export const vaalOutcomes = (game: 'poe1' | 'poe2', enchants: string[], shape: CorruptShape, implicits: ImplicitRoll[] = []) =>
  corruptOutcomes(game, enchants, shape, implicits).filter(o => o.id !== 'enchant' || o.list?.length)

/** The corruption enchantments an Architect's Orb can still give: not the one
 *  the item has, whatever it rolled ("45% increased X" is "(40-50)% increased X"). */
export const secondEnchants = (item: Pick<SimItem, 'enchant'>, list: readonly string[]) =>
  list.filter(e => template(e) !== itemLineWording(item.enchant ?? ''))

/** Architect's Orb (PoE 2): on a corrupted item, a second corruption
 *  enchantment or the item destroyed. Guides give 50/50 (unpublished). */
function architect (item: SimItem, rnd: Random, extra: PressExtra): PressResult | null {
  if (!item.corrupted || item.enchant2) return null
  const odds = 'Half the time each, by guides (GGG publishes no odds)'
  if (rnd() < 0.5) return { item: { ...item, destroyed: true }, note: "Architect's Orb: the item was destroyed", odds }
  const list = secondEnchants(item, extra.corruptions ?? [])
  if (!list.length) return { item: { ...item, destroyed: true }, note: "Architect's Orb: the item was destroyed", odds }
  const e = rollText(one(list, rnd), rnd)
  return { item: { ...item, enchant2: e }, note: `Architect's Orb: gained ${e}`, odds }
}

/** A unique's values after the Vaal outcome: each number times one factor per mod, its range kept. */
export function multiplied (m: ItemMod, k: number): ItemMod {
  const times = (v: string) => {
    const n = Number(v)
    const out = Math.abs(n) >= 10 || Number.isInteger(n) ? Math.round(n * k) : Math.round(n * k * 10) / 10
    // A 1 never drops to 0 (0.2.0).
    return String(Math.abs(n) >= 1 && out === 0 ? Math.sign(n) : out)
  }
  return {
    ...m,
    lines: m.lines.map(l => l.replace(/(-?\d+(?:\.\d+)?)(\(-?[\d.]+-?-?[\d.]+\))?/g, (all, v: string, range?: string) => `${times(v)}${range ?? ''}`))
  }
}

function corrupt (item: SimItem, pool: ModPool, rnd: Random, extra: PressExtra): PressResult {
  const odds = 'Which outcome: not published, each taken as equally likely'
  const shape = extra.shape ?? { socketable: extra.socketable ?? true, qualityUp: false, unique: item.rarity === 'unique' }
  const o = one(vaalOutcomes(extra.game, extra.corruptions ?? [], shape, extra.implicits), rnd)
  const done: SimItem = { ...item, corrupted: true }
  // As a Rare it is its base, with that base's mods.
  const white = item.rarity === 'unique' ? extra.white : null
  const asBase = white ? { kind: white.item.kind, base: white.item.base, cannotRoll: white.item.cannotRoll } : {}
  switch (o.id) {
    case 'enchant':
    case 'headhunter': {
      const e = rollText(one(o.list!, rnd), rnd)
      return { item: { ...done, enchant: e }, note: `Corrupted: gained ${e}`, odds }
    }
    case 'to-rare':
      return { item: { ...done, ...asBase, rarity: 'rare', mods: item.mods.map(m => ({ ...m, unique: false })) }, note: 'Corrupted: became a Rare', odds }
    case 'multiply': {
      const mods = item.mods.map(m => m.unrevealed ? m : multiplied(m, 0.78 + rnd() * 0.44))
      return { item: { ...done, mods }, note: 'Corrupted: each modifier\'s values multiplied (×0.78–1.22)', odds }
    }
    case 'quality': {
      const q = Math.min(23, Math.max(item.quality, 20) + 1 + Math.floor(rnd() * 3))
      return { item: { ...done, quality: q }, note: `Corrupted: quality to ${q}%`, odds }
    }
    case 'reroll': {
      // 1 to 3 of the explicit mods replaced by new ones (fractured ones stay).
      const can = item.mods.filter(m => !m.fractured && !m.unrevealed)
      const k = 1 + Math.floor(rnd() * 3)
      let next: SimItem = { ...item }
      const gone: ItemMod[] = []
      for (let i = 0; i < k && can.length; i++) gone.push(can.splice(Math.floor(rnd() * can.length), 1)[0])
      next = { ...next, mods: next.mods.filter(m => !gone.includes(m)) }
      for (let i = 0; i < gone.length; i++) {
        const r = addOne(next, pool, { id: 'vaal', name: 'Vaal Orb', game: extra.game, group: 'other', takes: ['rare'], op: 'add', text: '' }, [], rnd)
        if (!r) break
        next = r.item
      }
      return { item: { ...next, corrupted: true }, note: `Corrupted: ${gone.length} modifier${gone.length === 1 ? '' : 's'} rerolled`, odds }
    }
    case 'socket':
      return { item: { ...done, sockets: item.sockets + 1 }, note: 'Corrupted: gained an augment socket', odds }
    case 'brick': {
      // Any rarity (white, magic, unique) comes out a rare.
      let next: SimItem = { ...done, ...asBase, ...(white ? { name: white.item.base } : {}), corrupted: false, rarity: 'rare', mods: keptMods(item) }
      for (let i = next.mods.length, n = 4 + Math.floor(rnd() * 3); i < n; i++) {
        const r = addOne(next, white?.pool ?? pool, { id: 'chaos', name: 'Chaos Orb', game: 'poe1', group: 'basic', takes: ['rare'], op: 'add', text: '' }, [], rnd)
        if (!r) break
        next = r.item
      }
      return { item: { ...next, corrupted: true }, note: `Corrupted: rerolled as a rare${keptNote(item)}`, odds }
    }
    case 'implicit': {
      const got = weighted((extra.implicits ?? []).map(x => ({ x, w: x.chance })), rnd)
      if (!got) return { item: done, note: 'Corrupted: gained a corrupted implicit (which one is not in our data)', odds }
      const lines = got.text.split('\n').map(l => rollText(l, rnd))
      return { item: { ...done, implicits: lines }, note: `Corrupted: its implicit became ${lines.join(' / ')}`, odds: `${odds} · this implicit: ${pct(got.chance)}` }
    }
    case 'sockets':
      return { item: done, note: 'Corrupted: sockets and links rerolled', odds }
  }
  return { item: done, note: 'Corrupted: no other change', odds }
}

/** An essence on the item: its mod added (and, for some, one removed first). */
export function pressEssence (item: SimItem, pool: ModPool, essence: EssenceMod, action: CraftAction, omens: CraftOmen[], rnd: Random): PressResult | null {
  const out = essenceOutcome(item, pool, essence, action, omens)
  if (!out.ok) return null
  if (essence.emotion) return pressEmotion(item, essence, rnd)
  if (item.game === 'poe2') {
    let mods = item.mods
    const gone = out.removes.length ? one(out.removes.map(r => r.mod), rnd) : null
    // essenceOutcome lists only removals that leave room for the essence's mod.
    if (gone) mods = mods.filter(m => m !== gone)
    // The side it lands on: one of those with room after the removal, at random
    // (Essence of the Abyss: 50/50 when both have room). Unverified: what the
    // game does when only one side has room; assumed it takes that side.
    const sides = essenceSides(mods, limitsFor({ ...item, rarity: 'rare' }), essence)
    const side = sides.length ? one(sides, rnd) : essence.gen
    const forced = essenceMod({ ...essence, gen: side }, rnd)
    const note = gone ? `Removed ${modText(gone)}, added ${modText(forced)}` : `Added ${modText(forced)}`
    const which = sides.length > 1 ? ` · ${side}: 1 in ${sides.length}` : ''
    return { item: { ...item, rarity: 'rare', mods: [...mods, forced], fractured: item.fractured || forced.fractured }, note, odds: (gone ? `Removed: 1 in ${out.removes.length}` : 'The essence\'s modifier: always') + which }
  }
  const kept0 = item.mods.filter(m => m.fractured)
  const room = freeOf({ ...item, rarity: 'rare', mods: kept0 })
  const forced = essenceMod({ ...essence, gen: sidesOf(essence).find(g => room[g] > 0) ?? essence.gen }, rnd)
  // PoE 1: reforged as rare, the guaranteed mod and random ones (4 to 6 in all).
  let next: SimItem = { ...item, rarity: 'rare', mods: [...item.mods.filter(m => m.fractured), forced] }
  for (let i = next.mods.length, n = 4 + Math.floor(rnd() * 3); i < n; i++) {
    const r = addOne(next, pool, { ...action, op: 'add' }, [], rnd)
    if (!r) break
    next = r.item
  }
  return { item: next, note: `Reforged with ${modText(forced)}`, odds: 'The essence\'s modifier: always; the rest by weight' }
}

/** A Liquid Emotion on a rare jewel: one removal that leaves room, then its crafted mod. */
function pressEmotion (item: SimItem, emotion: EssenceMod, rnd: Random): PressResult | null {
  const pairs = emotionPairs(item, emotion)
  if (!pairs.length) return null
  const gones = [...new Set(pairs.map(p => p.gone))]
  const gone = one(gones, rnd)
  const add = one(pairs.filter(p => p.gone === gone), rnd).add
  const e = add.emotion
  const mod: ItemMod = { ...essenceMod(add, rnd), name: e?.name ?? add.essence, crafted: true, fractured: !!e?.fractured }
  const x = e?.slots
  const extraSlots = x ? { prefix: (item.extraSlots?.prefix ?? 0) + (x.prefix ?? 0), suffix: (item.extraSlots?.suffix ?? 0) + (x.suffix ?? 0) } : item.extraSlots
  return {
    item: { ...item, rarity: 'rare', mods: [...item.mods.filter(m => m !== gone), mod], fractured: item.fractured || mod.fractured, extraSlots },
    note: `Removed ${modText(gone)}, added ${modText(mod)}`,
    odds: `Removed: 1 in ${gones.length}${emotion.emotion?.alts?.length ? ' · which of its two: not published' : ''}`
  }
}

/** The desecrated mods a veiled mod can be revealed as. */
/** Every mod the Well can show, flat (each tier of a normal line on its own):
 *  for "can it show this". Draw from `wellChoices`, not this. */
export function revealPool (item: SimItem, pool: ModPool, veiled: ItemMod): CraftMod[] {
  return wellChoices(item, pool, veiled).flat()
}

/** What the Well of Souls draws its three from, one choice each: every
 *  desecrated mod of the veiled side and, unless an omen named a lord, the
 *  item's own mods of that side too (the game offers both). A normal mod is
 *  one choice whatever its tier: its tiers that fit the item level and the
 *  bone's level, the one shown drawn by weight. No odds are published between
 *  the two kinds, so each choice counts as equally likely. */
export function wellChoices (item: SimItem, pool: ModPool, veiled: ItemMod): CraftMod[][] {
  const veil = veiled.veil
  const min = veil?.minLevel ?? 0
  const taken = new Set(item.mods.filter(m => m !== veiled && m.mod).flatMap(m => familyParts(m.mod!.family)))
  const free = (m: CraftMod) => m.gen === veiled.gen && m.level >= min && !familyParts(m.family).some(f => taken.has(f))
  const out: CraftMod[][] = pool.desecrated
    // No item level check: every armour/weapon desecrated mod is level 65 in the
    // data, yet Gnawed bones are made for items up to 64 (poe2db).
    .filter(d => free(d) && (!veil?.lord || lordOf(d) === veil.lord))
    .map(d => [d])
  if (veil?.lord) return out
  const lines = new Map<string, CraftMod[]>()
  for (const m of pool.mods) {
    if (!free(m) || m.level > item.itemLevel) continue
    const k = `${m.family}|${template(m.text)}`
    const had = lines.get(k)
    if (had) had.push(m); else lines.set(k, [m])
  }
  for (const tiers of lines.values()) out.push(tiers.sort((a, b) => a.tier - b.tier))
  return out
}

/** Whether a Well choice is one of the item's normal mods (not a desecrated one). */
export const isNormalChoice = (pool: ModPool, choice: readonly CraftMod[]) => !pool.desecrated.includes(choice[0])

/** The lord a desecrated mod's name says ("Kurgal's", "of Ulaman"); null for the Abyss's own. */
export function lordOf (mod: CraftMod): Lord | null {
  const m = /\b(Ulaman|Amanamu|Kurgal)\b/.exec(mod.name)
  return m ? m[1] as Lord : null
}

/** The Well of Souls: three to pick from (fewer if the pool is smaller), each
 *  choice as likely (the data has no weights for them); a normal mod's tier by
 *  its spawn weight. Takes `wellChoices`, or a flat list (each mod one choice). */
export function drawReveal (choices: ReadonlyArray<CraftMod | readonly CraftMod[]>, rnd: Random, count = 3): CraftMod[] {
  const left = choices.map(c => Array.isArray(c) ? c as readonly CraftMod[] : [c as CraftMod]).filter(c => c.length)
  const out: CraftMod[] = []
  while (out.length < count && left.length) out.push(tierOf(left.splice(Math.floor(rnd() * left.length), 1)[0], rnd))
  return out
}

function tierOf (tiers: readonly CraftMod[], rnd: Random): CraftMod {
  if (tiers.length === 1) return tiers[0]
  const total = tiers.reduce((n, m) => n + (m.weight || 0), 0)
  if (!total) return tiers[Math.floor(rnd() * tiers.length)]
  let r = rnd() * total
  for (const m of tiers) { r -= m.weight || 0; if (r < 0) return m }
  return tiers[tiers.length - 1]
}

/** The veiled mod replaced by the one picked at the Well. */
export function reveal (item: SimItem, veiled: ItemMod, picked: CraftMod, rnd: Random): SimItem {
  return { ...item, mods: item.mods.map(m => m === veiled ? rolledMod(picked, rnd, { desecrated: true }) : m) }
}

/** A rune socketed: its name kept, its extra room added. */
export function socket (item: SimItem, rune: { name: string, effect: { extra?: Partial<Record<Gen, number>> } }): SimItem {
  const x = rune.effect.extra
  const extraSlots = x ? { prefix: (item.extraSlots?.prefix ?? 0) + (x.prefix ?? 0), suffix: (item.extraSlots?.suffix ?? 0) + (x.suffix ?? 0) } : item.extraSlots
  return { ...item, runes: [...item.runes, rune.name], extraSlots }
}

/** Whether this class of PoE 2 gear has augment sockets at all. */
export const canSocket = (itemClass: string) => !NO_SOCKET.test(itemClass) && !/^(?:Life Flasks|Mana Flasks|Flasks|Charms)$/.test(itemClass)

/** Sockets the copy's own runes fill: all it had, as it doesn't say which runes, or how many. */
export const copiedSockets = (item: SimItem) => item.runeLines.length ? item.runeSockets ?? item.sockets : 0
/** Free rune sockets. */
export const freeSockets = (item: SimItem) => Math.max(0, item.sockets - copiedSockets(item) - item.runes.length)

/** Anoint (PoE 2: instil) an amulet: its notable replaces the one it had. */
export function anointStep (item: SimItem, recipe: { name: string, oils: string[] }, game: 'poe1' | 'poe2'): Step {
  const verb = game === 'poe2' ? 'Instilled' : 'Anointed'
  const was = item.anoints?.length ? ` (was ${item.anoints.join(', ')})` : ''
  return {
    item: { ...item, anoints: [recipe.name] },
    label: game === 'poe2' ? 'Instil' : 'Anoint',
    note: `${verb} ${recipe.name}${was}`,
    odds: 'Always',
    used: recipe.oils[recipe.oils.length - 1],
    uses: [...recipe.oils]
  }
}

// "1 Suffix Modifier allowed" (a PoE 2 rune), "+1 Prefix Modifier allowed" (a
// crafted Liquid Emotion mod): more room on that side.
const ROOM = /^([+-]?\d+) (Prefix|Suffix) Modifiers? allowed$/

/** The extra room a copy has from its socketed runes' lines and its own mods'
 *  lines; undefined when none. (An implicit's room, "-1 Prefix Modifier
 *  allowed" on some amulets, isn't read: implicits aren't in `mods`.) */
export function copiedExtraSlots (mods: readonly ItemMod[], runeLines: readonly string[]): Partial<Record<Gen, number>> | undefined {
  let out: Partial<Record<Gen, number>> | undefined
  for (const line of [...runeLines, ...mods.flatMap(m => m.lines)]) {
    const r = ROOM.exec(line.trim())
    if (!r) continue
    const side: Gen = r[2] === 'Prefix' ? 'prefix' : 'suffix'
    out = { ...out, [side]: (out?.[side] ?? 0) + Number(r[1]) }
  }
  return out
}

export function simItemOf (item: CraftItem, sockets: number, runeLines: string[]): SimItem {
  // A copy's room from its runes and a Liquid Emotion's crafted mod.
  const extraSlots = item.extraSlots ?? copiedExtraSlots(item.mods, runeLines)
  return { ...item, ...(extraSlots ? { extraSlots } : {}), runes: [], runeLines, sockets, ...(runeLines.length ? { runeSockets: sockets } : {}), enchant: null }
}

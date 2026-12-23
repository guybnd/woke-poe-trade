// The presets' rules (presets.ts has their settings): some add rules at the
// top (cheap currency, chaos recipe, 6-sockets); the others adjust NeverSink's
// own rules after your edits (quiet mode, bigger labels, colour-blind beams and
// icons). Your own rules are never touched; the safety net only takes the
// colour-blind colours.
import { BUILD_RULE_TYPE, gameWeaponClasses } from './build-rules'
import { CURRENCY_TYPE } from './currency-settings'
import { ECONOMY_GROUPS } from './economy'
import type { EconomyGroup, PriceLookup } from './economy'
import { act, cond, copyActions, insertBefore, removeBlock } from './filter-parts'
import { GEAR_TYPE } from './gear'
import { isPoe2Loot } from './loot-game'
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from './parse'
import { RECIPE_SLOTS, archetypeClasses } from './presets'
import type { Presets } from './presets'
import { RULE_TYPE, addedBlock } from './rules'
import { WEIGHT_TYPE } from './weight-settings'

export const PRESET_TYPE = 'woke->preset'

// Dust in the price rule is worked out for drops at this item level or more.
export const DUST_ILVL = 82
const NEVERSINK_DUST_TIERS = /^exdust\d+$/

export function isNeverSinkDustTier (b: Pick<FilterBlock, 'type' | 'tier'>): boolean {
  return b.type === 'uniques' && NEVERSINK_DUST_TIERS.test(b.tier ?? '')
}

// Below this, you're still in the campaign.
const MAPS_FROM = 68
// A tier N map is area level 67 + N.
const MAP_LEVEL_BASE = 67

// The smallest stack of each base that NeverSink gives its top looks (a red
// beam: the apex tier and the one below), from its rules of a kind that test
// nothing but class, rarity, base and a minimum stack size. An exception rule
// (unsocketed Kaom's Heart) doesn't make every copy valuable. A single item
// counts as a stack of 1; `alsoTiers` count whatever their beam. The price
// presets never hide that much of these, so one wrong price on poe.ninja (a
// Divine at 0.5c) can't hide a top drop.
export type TopStacks = Map<string, number>
const PLAIN_KEYS = ['Class', 'Rarity', 'BaseType']
function topStacks (doc: FilterDoc, kind: (type: string) => boolean, alsoTiers: string[] = []): TopStacks {
  const out: TopStacks = new Map()
  for (const b of doc.blocks) {
    if (b.disabled || !b.type || b.type.startsWith('woke->') || !kind(b.type)) continue
    if (!alsoTiers.includes(b.tier ?? '') && !b.actions.some(a => a.key === 'PlayEffect' && a.args[0] === 'Red')) continue
    let min = 1
    let plain = true
    for (const c of b.conditions) {
      if (c.key === 'StackSize' && (c.op === '>=' || c.op === '>') && Number.isFinite(Number(c.values[0]))) {
        min = Math.max(min, Number(c.values[0]) + (c.op === '>' ? 1 : 0))
      } else if (!PLAIN_KEYS.includes(c.key)) plain = false
    }
    if (!plain) continue
    for (const c of b.conditions) {
      if (c.key !== 'BaseType' || c.op !== '==') continue
      for (const base of c.values) out.set(base, Math.min(out.get(base) ?? Infinity, min))
    }
  }
  return out
}

// What the price presets keep, per preset, read from NeverSink's rules as
// they came (before colour-blind colours or your restyles change a beam).
export interface PriceGuard {
  currency: TopStacks
  cards: TopStacks
  splinters: TopStacks
  uniques: TopStacks
}
export function priceGuard (doc: FilterDoc): PriceGuard {
  return {
    currency: topStacks(doc, t => t === 'currency' || t.startsWith('currency->')),
    cards: topStacks(doc, t => t === 'divination'),
    splinters: topStacks(doc, () => true),
    // Bases a top unique shares with cheap ones (Headhunter, Mageblood) wear
    // a blue beam.
    uniques: topStacks(doc, t => t === 'uniques' || t.startsWith('uniques->'), ['multispecialhigh'])
  }
}

// Currency cheaper than the line, from the filter's own currency rules, by
// the stack size from which it shows (Infinity: never). A base NeverSink
// lights up from a stack of N hides only below N; one it lights up alone
// never hides.
function cheapCurrencyStacks (doc: FilterDoc, lookup: PriceLookup, chaos: number, guard = priceGuard(doc)): Map<number, string[]> {
  const group = ECONOMY_GROUPS.find(g => g.type === 'currency')!
  const out = new Map<number, string[]>()
  const seen = new Set<string>()
  for (const b of doc.blocks) {
    if (b.disabled || b.type !== 'currency') continue
    const list = b.conditions.find(c => c.key === 'BaseType' && c.op === '==')
    for (const base of list?.values ?? []) {
      if (seen.has(base)) continue
      seen.add(base)
      const top = guard.currency.get(base) ?? Infinity
      if (top <= 1) continue
      const p = lookup(group, base)
      if (p && !p.thin && p.chaos < chaos) out.set(top, [...(out.get(top) ?? []), base])
    }
  }
  for (const list of out.values()) list.sort((a, z) => a.localeCompare(z))
  return new Map([...out].sort(([a], [z]) => a - z))
}

// Currency bases cheaper than the line (some only in small stacks).
export function cheapCurrencyBases (doc: FilterDoc, lookup: PriceLookup, chaos: number, guard = priceGuard(doc)): string[] {
  return [...cheapCurrencyStacks(doc, lookup, chaos, guard).values()].flat().sort((a, z) => a.localeCompare(z))
}

// Stack sizes a price rule is cut into. Each base goes to the largest size at
// or below where its stack reaches the line, so a stack worth the line never
// hides; a little more than that may stay shown.
const STACK_STEPS = [2, 3, 4, 5, 10, 20, 50, 100, 200, 500, 1000]

// Bases cheaper than `chaos` a piece, by the stack size from which they show.
// `top` caps that at the stack NeverSink lights up (see topStacks).
export function cheapStacks (bases: Iterable<string>, price: (base: string) => { chaos: number, thin: boolean } | null, chaos: number, top: TopStacks = new Map()): Map<number, string[]> {
  const out = new Map<number, string[]>()
  for (const base of new Set(bases)) {
    const p = price(base)
    if (!p || p.thin || !(p.chaos < chaos)) continue
    const need = p.chaos > 0 ? Math.ceil(chaos / p.chaos) : Infinity
    const fit = STACK_STEPS.filter(s => s <= need).pop()
    if (fit == null) continue
    const step = Math.min(fit, top.get(base) ?? Infinity)
    if (step <= 1) continue
    out.set(step, [...(out.get(step) ?? []), base])
  }
  for (const list of out.values()) list.sort((a, z) => a.localeCompare(z))
  return new Map([...out].sort(([a], [z]) => a - z))
}

function listedBases (doc: FilterDoc, keep: (b: FilterBlock) => boolean, name: (base: string) => boolean = () => true): string[] {
  const out = new Set<string>()
  for (const b of doc.blocks) {
    if (b.type?.startsWith('woke->') || !keep(b)) continue
    for (const c of b.conditions) {
      if (c.key === 'BaseType' && c.op === '==') c.values.filter(name).forEach(v => out.add(v))
    }
  }
  return [...out]
}

const groupOf = (type: string) => ECONOMY_GROUPS.find(g => g.type === type)!

// Divination cards cheaper than the line, from the filter's own card rules.
export function cheapCards (doc: FilterDoc, lookup: PriceLookup, chaos: number, guard = priceGuard(doc)): Map<number, string[]> {
  const group = groupOf('divination')
  return cheapStacks(listedBases(doc, b => b.type === 'divination'), base => lookup(group, base), chaos, guard.cards)
}

const SPLINTER = /\b(Splinter|Shard)\b/
// Splinters and shards cheaper than the line, priced as currency or fragments.
export function cheapSplinters (doc: FilterDoc, lookup: PriceLookup, chaos: number, guard = priceGuard(doc)): Map<number, string[]> {
  const groups = [groupOf('currency'), groupOf('fragments')]
  return cheapStacks(listedBases(doc, () => true, base => SPLINTER.test(base)), base => {
    for (const g of groups) {
      const p = lookup(g, base)
      if (p) return p
    }
    return null
  }, chaos, guard.splinters)
}

export type UniqueBreakdown = (group: EconomyGroup, base: string) => Array<{ name: string, chaos: number | null, thin: boolean }>

// Unique bases where every unique (priced, not thin) is under the line.
export function cheapUniqueBases (doc: FilterDoc, breakdown: UniqueBreakdown, chaos: number, keep: Iterable<string> = [], guard = priceGuard(doc)): string[] {
  const group = groupOf('uniques')
  const kept = new Set([...keep, ...guard.uniques.keys()])
  return listedBases(doc, b => b.type === 'uniques').filter(base => {
    if (kept.has(base)) return false
    const rows = breakdown(group, base)
    return rows.length > 0 && rows.every(r => r.chaos != null && !r.thin && r.chaos < chaos)
  }).sort((a, z) => a.localeCompare(z))
}

// Bases NeverSink's dust tiers list (shipped switched off).
export function neverSinkDustBases (doc: FilterDoc): string[] {
  return listedBases({ ...doc, blocks: doc.blocks.filter(isNeverSinkDustTier) }, () => true)
}

const FLASK_CLASSES = ['Life Flasks', 'Mana Flasks', 'Hybrid Flasks', 'Utility Flasks']
const MS_PREFIXES = ["Runner's", "Sprinter's", "Stallion's", "Gazelle's", "Cheetah's", "Hellion's"]
// The vendor rules show up to this area level (the white and yellow maps).
const EARLY_MAPS_TO = 77

function look (b: FilterBlock, rgb: readonly number[], size: number): FilterBlock {
  b.actions = [
    act('SetFontSize', String(size)),
    act('SetTextColor', ...rgb.map(String), '255'),
    act('SetBorderColor', ...rgb.map(String), '255'),
    act('SetBackgroundColor', '20', '20', '20', '230')
  ]
  return b
}

// NeverSink's look for its dust tiers, so both rules look alike.
const DUST_LOOK: FilterAction[] = [
  act('SetFontSize', '45'),
  act('SetTextColor', '175', '96', '37', '255'),
  act('SetBorderColor', '175', '96', '37', '255'),
  act('SetBackgroundColor', '10', '30', '45', '255'),
  act('PlayEffect', 'Purple'),
  act('MinimapIcon', '1', 'Purple', 'Star')
]

export interface PresetContext {
  // Every unique on a base with its price (prices.ts breakdown).
  breakdown?: UniqueBreakdown | null
  // From the active PoB build.
  build?: { uniqueBases: string[], weaponClasses: string[] } | null
}

// Magic and rare boots with movement speed, until maps (PoE 2's start at area
// level 65). The mod names and conditions are the same in both games.
export function speedBootsBlock (): FilterBlock {
  const b = addedBlock(PRESET_TYPE, 'msboots', 'boots with movement speed while levelling', [
    cond('AreaLevel', '<', [isPoe2Loot() ? 65 : MAPS_FROM]),
    cond('Rarity', '', ['Magic', 'Rare']),
    cond('Class', '==', ['Boots']),
    cond('HasExplicitMod', '', MS_PREFIXES)
  ], 'Show', 'Presets')
  b.actions = [
    act('SetFontSize', '42'),
    act('SetBorderColor', '0', '255', '200', '255'),
    act('SetBackgroundColor', '0', '40', '35', '240'),
    act('PlayAlertSound', '2', '300'),
    act('PlayEffect', 'Cyan', 'Temp'),
    act('MinimapIcon', '2', 'Cyan', 'Kite')
  ]
  return b
}

// Rules the presets add at the top, highest first. `dustBases` is the list
// from today's prices (disenchant/calc.ts dustBases), or null without prices.
export function presetBlocks (doc: FilterDoc, p: Presets, lookup: PriceLookup | null, dustBases: string[] | null = null, ctx: PresetContext = {}): FilterBlock[] {
  const out: FilterBlock[] = []
  const levelling = cond('AreaLevel', '<', [MAPS_FROM])
  const inMaps = cond('AreaLevel', '>=', [MAPS_FROM])
  if (p.dust.on && p.dust.fromPrices && dustBases?.length) {
    const b = addedBlock(PRESET_TYPE, 'dust', `uniques worth ${p.dust.line} dust per chaos or more`, [
      cond('Rarity', '==', ['Unique']),
      cond('Replica', '', ['False']),
      cond('Foulborn', '', ['False']),
      cond('ItemLevel', '>=', [String(DUST_ILVL)]),
      cond('BaseType', '==', dustBases)
    ], 'Show', 'Presets')
    b.actions = copyActions(DUST_LOOK)
    out.push(b)
  }
  if (p.sixSockets.on) {
    out.push(look(addedBlock(PRESET_TYPE, 'sixsockets', '6-socket items for the vendor', [
      cond('Sockets', '>=', ['6']),
      cond('Rarity', '<=', ['Rare'])
    ], 'Show', 'Presets'), [200, 200, 200], 38))
  }
  if (p.chaosRecipe.on) {
    for (const slot of RECIPE_SLOTS) {
      if (!p.chaosRecipe.slots.includes(slot.key)) continue
      const conditions = [
        cond('Rarity', '==', ['Rare']),
        cond('Identified', '', ['False']),
        cond('ItemLevel', '>=', ['60']),
        cond('ItemLevel', '<=', ['74']),
        cond('Class', '==', [...slot.classes])
      ]
      if (slot.key === 'weapon') conditions.push(cond('Height', '<=', ['3']))
      out.push(look(addedBlock(PRESET_TYPE, `recipe${slot.key}`, `chaos recipe: ${slot.label.toLowerCase()}`, conditions, 'Show', 'Presets'), slot.colour, 36))
    }
  }
  if (p.msBoots.on) out.push(speedBootsBlock())
  if (p.vendorQuality.on) {
    // Gems get theirs next to NeverSink's quality gem tier (applyPresetChanges),
    // so its exceptional and special gems keep their look.
    out.push(look(addedBlock(PRESET_TYPE, 'vendorflasks', '20% quality flasks for the vendor', [
      cond('AreaLevel', '<=', [EARLY_MAPS_TO]),
      cond('Quality', '>=', [20]),
      // NeverSink's own endgame flask tiers start at item level 82.
      cond('ItemLevel', '<', [82]),
      cond('Rarity', '', ['Normal', 'Magic']),
      cond('Class', '==', FLASK_CLASSES)
    ], 'Show', 'Presets'), [120, 220, 255], 38))
  }
  if (p.weapons.on) {
    const keep = archetypeClasses(p, ctx.build?.weaponClasses ?? null)
    const others = keep ? gameWeaponClasses().filter(c => !keep.includes(c)) : []
    if (others.length) {
      // 5- and 6-links and 6-socket items keep NeverSink's look (and the
      // 6-socket preset's): they're worth picking up whoever uses the weapon.
      const plain = [cond('LinkedSockets', '<', [5]), cond('Sockets', '<', [6])]
      out.push(addedBlock(PRESET_TYPE, 'otherweapons', 'white and blue weapons for other builds while levelling', [
        levelling,
        cond('Rarity', '', ['Normal', 'Magic']),
        cond('Class', '==', others),
        ...plain
      ], 'Hide', 'Presets'))
      const dim = addedBlock(PRESET_TYPE, 'otherweaponsrare', 'rare weapons for other builds, dimmed, while levelling', [
        levelling,
        cond('Rarity', '', ['Rare']),
        cond('Class', '==', others),
        ...plain
      ], 'Show', 'Presets')
      dim.actions = [
        act('SetFontSize', '26'),
        act('SetBorderColor', '0', '0', '0', '0'),
        act('SetBackgroundColor', '0', '0', '0', '150'),
        act('DisableDropSound', 'True')
      ]
      out.push(dim)
    }
  }
  if (p.cheapCurrency.on && lookup) {
    for (const [top, bases] of cheapCurrencyStacks(doc, lookup, p.cheapCurrency.chaos)) {
      // Currency NeverSink lights up from a stack (a 6-stack of Ancient Orbs)
      // hides only in smaller stacks.
      const few = Number.isFinite(top)
      out.push(addedBlock(PRESET_TYPE, few ? `cheapcurrency${top}` : 'cheapcurrency', `currency under ${p.cheapCurrency.chaos}c once in maps${few ? `, in stacks under ${top}` : ''}`, [
        inMaps,
        cond('Class', '==', ['Stackable Currency']),
        ...(few ? [cond('StackSize', '<', [top])] : []),
        cond('BaseType', '==', bases)
      ], 'Hide', 'Presets'))
    }
  }
  const stackRules = (tier: string, note: string, groups: Map<number, string[]>, area: typeof inMaps | null) => {
    for (const [size, bases] of groups) {
      out.push(addedBlock(PRESET_TYPE, `${tier}${size}`, `${note}, in stacks under ${size}`, [
        ...(area ? [area] : []),
        cond('StackSize', '<', [size]),
        cond('BaseType', '==', bases)
      ], 'Hide', 'Presets'))
    }
  }
  if (p.cheapCards.on && lookup) {
    stackRules('cheapcards', `divination cards under ${p.cheapCards.chaos}c`, cheapCards(doc, lookup, p.cheapCards.chaos), null)
  }
  if (p.cheapSplinters.on && lookup) {
    stackRules('cheapsplinters', `splinters and shards under ${p.cheapSplinters.chaos}c once in maps`, cheapSplinters(doc, lookup, p.cheapSplinters.chaos), inMaps)
  }
  if (p.cheapUniques.on && ctx.breakdown) {
    // Bases a dust rule or your build shows stay shown.
    const keep = [
      ...(p.dust.on ? neverSinkDustBases(doc) : []),
      ...(p.dust.on && p.dust.fromPrices ? dustBases ?? [] : []),
      ...(ctx.build?.uniqueBases ?? [])
    ]
    const bases = cheapUniqueBases(doc, ctx.breakdown, p.cheapUniques.chaos, keep)
    if (bases.length) {
      // Only plain copies: NeverSink's rules for 5-links, 6-sockets,
      // corrupted, synthesised, replica, foulborn, vestigial, Crucible,
      // influenced and over-quality uniques still decide those, wherever the
      // copies land (a base tiered above those rules).
      out.push(addedBlock(PRESET_TYPE, 'cheapuniques', `uniques under ${p.cheapUniques.chaos}c once in maps`, [
        inMaps,
        cond('Rarity', '', ['Unique']),
        cond('Replica', '', ['False']),
        cond('Foulborn', '', ['False']),
        cond('Corrupted', '', ['False']),
        cond('SynthesisedItem', '', ['False']),
        cond('Vestigial', '', ['False']),
        cond('HasCruciblePassiveTree', '', ['False']),
        cond('HasInfluence', '', ['None']),
        cond('Quality', '<=', [20]),
        cond('LinkedSockets', '<', [5]),
        cond('Sockets', '<', [6]),
        cond('BaseType', '==', bases)
      ], 'Hide', 'Presets'))
    }
  }
  if (p.hideFlasks.on) {
    out.push(addedBlock(PRESET_TYPE, 'hideflasks', 'flasks under 20% quality once in maps', [
      inMaps,
      cond('Quality', '<', [20]),
      cond('Rarity', '', ['Normal', 'Magic']),
      cond('Class', '==', FLASK_CLASSES)
    ], 'Hide', 'Presets'))
  }
  return out
}

// Red-green safe swaps for beam and minimap colours.
const COLOUR_BLIND: Record<string, string> = { Green: 'Blue', Brown: 'Yellow', Red: 'Orange', Pink: 'Purple' }

// Returns true when it changed a colour.
export function colourBlindActions (b: FilterBlock): boolean {
  let touched = false
  b.actions = b.actions.map(a => {
    if ((a.key === 'PlayEffect' && COLOUR_BLIND[a.args[0]]) || (a.key === 'MinimapIcon' && COLOUR_BLIND[a.args[1]])) {
      touched = true
      const args = [...a.args]
      const i = a.key === 'PlayEffect' ? 0 : 1
      args[i] = COLOUR_BLIND[args[i]]
      return { key: a.key, args }
    }
    return a
  })
  return touched
}

// The volume is the second argument of each, custom sounds included.
const SOUND_KEYS = ['PlayAlertSound', 'PlayAlertSoundPositional', 'CustomAlertSound', 'CustomAlertSoundOptional']

// How high NeverSink ranks a block, 1 the top. NeverSink 8.21's tiered gear
// names its rules by item tier and base rank (t5r1, any4, strandedveiled), so
// a "t5" there is the best, not the fifth tier. Its look marker says how
// high it ranks each one: `!exotics_t1` to `!exotics_t4`.
export function tierNumber (b: Pick<FilterBlock, 'type' | 'tier' | 'comment'>): number | null {
  if (b.type === 'gear->tiered' || b.type === GEAR_TYPE) {
    const look = /!exotics_t(\d+)\b/.exec(b.comment ?? '')
    return look ? Number(look[1]) : null
  }
  // The Loot and Equipment tabs' steps: Tink and Beam count as tier 1.
  const w = /^s([1-5])$/.exec(b.tier ?? '')
  // (NaN for any other rule named s1-s5: never above a kept tier.)
  if (w) return (b.type === CURRENCY_TYPE ? 6 : b.type === WEIGHT_TYPE ? 5 : NaN) - +w[1]
  const m = /^t(\d+)/.exec(b.tier ?? '')
  return m ? Number(m[1]) : null
}

// Quiet mode drops the sounds and fewer beams the beams and map icons of
// rules below the tiers they keep.
function quietBeams (b: FilterBlock, n: number | null, p: Presets): boolean {
  const had = b.actions.length
  for (const [on, keep, keys] of [[p.quiet.on, p.quiet.keepTiers, SOUND_KEYS], [p.beams.on, p.beams.keepTiers, BEAM_KEYS]] as const) {
    if (on && n != null && n > keep) b.actions = b.actions.filter(a => !keys.includes(a.key))
  }
  return b.actions.length < had
}

// The highest map tier a block can catch, or null when it has no cap.
export function mapTierCap (b: FilterBlock): number | null {
  let cap: number | null = null
  for (const c of b.conditions) {
    if (c.key !== 'MapTier') continue
    const n = Math.max(...c.values.map(Number))
    if (!Number.isFinite(n)) return null
    const top = c.op === '<' ? n - 1 : ['', '=', '==', '<='].includes(c.op) ? n : null
    if (top != null) cap = cap == null ? top : Math.min(cap, top)
  }
  return cap
}

// The lowest value of `key` a block catches (a `>=` or `>`), or null.
function floorOf (b: FilterBlock, key: string): number | null {
  const from = b.conditions.filter(c => c.key === key && (c.op === '>=' || c.op === '>'))
    .map(c => Number(c.values[0]) + (c.op === '>' ? 1 : 0)).filter(Number.isFinite)
  return from.length ? Math.max(...from) : null
}
const isRgbTier = (b: FilterBlock) => /^rgb/.test(b.tier ?? '') && /^(socketslinks|endgamergb|leveling->normalmagic->rgb)$/.test(b.type ?? '')
// NeverSink's white and blue rules in maps that the gear preset narrows to rares.
// Of the crafting bases, only NeverSink's lowest tier below item level 86,
// and never jewellery.
const JEWELLERY = / (Ring|Amulet|Belt|Talisman|Sash|Vise)$/
const isEarlyMapGear = (b: FilterBlock) => b.type === 'normalcraft->extra' ||
  (b.type === 'crafting->generalgear' && /^t3_/.test(b.tier ?? '') &&
    b.conditions.some(c => c.key === 'ItemLevel' && c.op === '>=' && Number(c.values[0]) < 86) &&
    !b.conditions.some(c => c.key === 'BaseType' && c.values.some(v => JEWELLERY.test(v))))

// Drops Normal and Magic from a block's Rarity. False when nothing is left:
// the Rarity then stays as it was (the game refuses an empty one) and the
// caller hides the block.
function onlyRares (b: FilterBlock): boolean | null {
  const at = b.conditions.findIndex(c => c.key === 'Rarity' && (c.op === '' || c.op === '=' || c.op === '=='))
  if (at < 0) return null
  const c = b.conditions[at]
  const left = c.values.filter(v => v !== 'Normal' && v !== 'Magic')
  if (left.length === c.values.length) return null
  if (!left.length) return false
  b.conditions[at] = { ...c, values: left }
  return true
}

// NeverSink's 20% quality gem tier: the vendor rule goes right above it.
const isQualityGemTier = (b: FilterBlock) => b.type === 'gems->generic' && !b.continue &&
  b.conditions.some(c => c.key === 'Quality' && c.op === '>=' && Number(c.values[0]) === 20)

// Hidden without a sound, beam or icon of its own.
function hideBlock (b: FilterBlock): void {
  b.visibility = 'Hide'
  b.actions = b.actions.filter(a => !SOUND_KEYS.includes(a.key) && !BEAM_KEYS.includes(a.key) && a.key !== 'DisableDropSound')
  b.actions.push(act('DisableDropSound', 'True'))
}

const BEAM_KEYS = ['PlayEffect', 'MinimapIcon']

// A block's drop sounds at `percent` of their volume. Returns true when it
// changed one.
export function scaleVolume (b: FilterBlock, percent: number): boolean {
  let touched = false
  b.actions = b.actions.map(a => {
    if (!SOUND_KEYS.includes(a.key) || a.args[1] == null || !Number.isFinite(Number(a.args[1]))) return a
    touched = true
    return { key: a.key, args: [a.args[0], String(Math.max(1, Math.round(Number(a.args[1]) * percent / 100))), ...a.args.slice(2)] }
  })
  return touched
}

// NeverSink's plain unique tiers: a Rarity and a list of bases, nothing more.
const isPlainUniqueTier = (b: FilterBlock) => b.type === 'uniques' && !b.disabled && !b.continue && !isNeverSinkDustTier(b) &&
  b.conditions.some(c => c.key === 'BaseType' && c.op === '==') &&
  b.conditions.every(c => c.key === 'Rarity' || (c.key === 'BaseType' && c.op === '=='))

// The cheap uniques rule, at the top of the file, would hide NeverSink's
// exceptions too (Shaper and Elder amulets, abyssal sockets, unsocketed,
// vestigial, Crucible). A copy goes right above each of NeverSink's plain
// unique tiers instead, with the bases that tier lists, so those exceptions
// still decide first. Bases no plain tier lists go above the catch-all.
function placeCheapUniques (doc: FilterDoc): void {
  const top = doc.blocks.find(b => b.type === PRESET_TYPE && b.tier === 'cheapuniques')
  const list = top?.conditions.find(c => c.key === 'BaseType')
  if (!top || !list) return
  const left = new Set(list.values)
  const copy = (names: string[]): FilterBlock => ({
    ...top,
    conditions: top.conditions.map(c => ({ ...c, values: c.key === 'BaseType' ? names : [...c.values] })),
    actions: copyActions(top.actions)
  })
  const placed: Array<[FilterBlock, FilterBlock]> = []
  for (const b of doc.blocks) {
    if (!isPlainUniqueTier(b)) continue
    const names = b.conditions.find(c => c.key === 'BaseType')!.values.filter(v => left.has(v))
    if (!names.length) continue
    names.forEach(v => left.delete(v))
    placed.push([b, copy(names)])
  }
  // Not a NeverSink filter: the rule stays where it is.
  if (!placed.length) return
  const restex = doc.blocks.find(b => b.type === 'uniques' && b.tier === 'restex' && !b.disabled)
  if (left.size && restex) placed.push([restex, copy([...left])])
  if (!left.size || restex) removeBlock(doc, top)
  else list.values = [...left]
  for (const [anchor, b] of placed) insertBefore(doc, anchor, b)
}

// The 6-socket rule, at the top of the file, would catch every 6-socket item
// before NeverSink sees it: 6-links, influenced and top crafting bases, tiered
// gear all lost their look, sound and beam to a plain vendor label. It goes
// right above NeverSink's own 6-socket tier instead, so only what reaches that
// tier gets it. Stricter files ship the tier switched off; it still marks the
// place. Not a NeverSink filter: the rule stays at the top.
function placeSixSockets (doc: FilterDoc): void {
  const top = doc.blocks.find(b => b.type === PRESET_TYPE && b.tier === 'sixsockets')
  const anchor = doc.blocks.find(b => b.type === 'socketslinks' && /^6sockets/.test(b.tier ?? ''))
  if (!top || !anchor) return
  removeBlock(doc, top)
  insertBefore(doc, anchor, top)
}

// NeverSink's plain tiered and rare gear rules: only these keys, so anything
// it marks out (fractured, veiled, fated, identified, influenced, memory
// strands) keeps its own rule. Its special classes (jewels, Heist gear,
// flasks) aren't gear.
const PLAIN_GEAR_KEYS = new Set(['UnidentifiedItemTier', 'ItemLevel', 'Rarity', 'Class', 'BaseType', 'DropLevel', 'Width', 'Height'])
const isItemTierCond = (c: { key: string, op: string }) => c.key === 'UnidentifiedItemTier' && (c.op === '>=' || c.op === '>')
const isPlainGearTier = (b: FilterBlock) => !b.disabled && !b.continue && b.visibility === 'Show' &&
  ((b.type === 'gear->tiered' && b.tier !== 'specialclasses') || b.type === GEAR_TYPE || b.type === 'rr' || b.type?.startsWith('rr->') === true) &&
  b.conditions.every(c => PLAIN_GEAR_KEYS.has(c.key)) &&
  // Its gear-only bases, never a unique: the Rarity is all three or fewer.
  b.conditions.some(c => c.key === 'Rarity' && c.values.length > 0 && c.values.every(v => v === 'Normal' || v === 'Magic' || v === 'Rare'))
// NeverSink's catch-alls for white, blue and rare gear: shipped hidden, but a
// player may show them.
const isGearCatchAll = (b: FilterBlock) => !b.disabled && !b.continue && b.type === 'hidelayer' &&
  (b.tier === 'normalmagicendgame' || b.tier === 'raresendgame')

// Gear below item tier `tier` in maps. NeverSink's plain tiered and rare gear
// rules ask for the tier (`UnidentifiedItemTier >= tier`), so lower drops fall
// through to what it ranks higher further down (item level 86 and crafting
// bases, fractured, synthesised, 5-links) and then to its hidden catch-all.
// Only rules for item level 68 and up: those drop in maps alone, so the
// campaign stays as it was. A drop with no tier fails `>=` whether the game
// reads it as none or as a low one, so it lands the same either way.
// The item copy doesn't show the tier yet (WOKEPOET-153): the app's own
// verdicts count it as met, and keep NeverSink's answer.
function hideLowItemTiers (doc: FilterDoc, tier: number): number {
  const want = (): FilterCondition => ({ ...cond('UnidentifiedItemTier', '>=', [tier]), assumeMet: true })
  const added: Array<[FilterBlock, FilterBlock[]]> = []
  let changed = 0
  for (const b of doc.blocks) {
    if (b.type?.startsWith('woke->') && b.type !== GEAR_TYPE) continue
    if (isPlainGearTier(b) && (floorOf(b, 'ItemLevel') ?? 0) >= MAPS_FROM && (floorOf(b, 'UnidentifiedItemTier') ?? 0) < tier) {
      // NeverSink's own tier line just moves up; it stays unknown to the app,
      // as before. Only a line the preset adds counts as met.
      const at = b.conditions.findIndex(isItemTierCond)
      if (at >= 0) b.conditions[at] = cond('UnidentifiedItemTier', '>=', [tier])
      else b.conditions = [...b.conditions, want()]
      b.dirty = true
      changed++
    } else if (isGearCatchAll(b) && b.visibility !== 'Hide') {
      // Shown by the player: above it, the tiers that stay keep its look and
      // the rest hide in maps, the same split as the rules above.
      const keep = addedBlock(PRESET_TYPE, 'lowtierskeep', `gear at item tier ${tier} or more`, [...b.conditions, want()], 'Show', 'Presets')
      keep.actions = copyActions(b.actions)
      const hide = addedBlock(PRESET_TYPE, 'lowtiers', `gear below item tier ${tier} once in maps`, [
        ...b.conditions.filter(c => c.key !== 'AreaLevel'),
        cond('AreaLevel', '>=', [MAPS_FROM])
      ], 'Hide', 'Presets')
      added.push([b, [keep, hide]])
    }
  }
  for (const [anchor, blocks] of added) {
    for (const b of blocks) { insertBefore(doc, anchor, b); changed++ }
  }
  return changed
}

// Adjusts NeverSink's rules in place. Returns how many rules changed.
export function applyPresetChanges (doc: FilterDoc, p: Presets): number {
  let changed = 0
  // Hidden copies to put above NeverSink's open-ended top map rule.
  const mapCopies: Array<[FilterBlock, FilterBlock]> = []
  for (const b of doc.blocks) {
    // NeverSink ships its dust tiers commented out.
    let touched = false
    if (p.dust.on && b.disabled && isNeverSinkDustTier(b) && !b.conditions.some(c => c.key === 'BaseType' && !c.values.length)) {
      b.disabled = false
      touched = true
    }
    if (b.disabled || b.type === RULE_TYPE) continue
    // Volume follows every drop sound but your own rules': build rules and
    // the presets' own too.
    if (p.volume.on && p.volume.percent < 100 && scaleVolume(b, p.volume.percent)) touched = true
    if (b.type?.startsWith('woke->') && b.type !== GEAR_TYPE) {
      // Build rules, the presets' own and the Loot and Equipment tabs' rules
      // get the colour-blind colours too; your own rules keep what you picked.
      if (p.colourBlind.on && (b.type === BUILD_RULE_TYPE || b.type === PRESET_TYPE || b.type === CURRENCY_TYPE || b.type === WEIGHT_TYPE) && colourBlindActions(b)) touched = true
      // Quiet mode and fewer beams reach the Loot and Equipment tabs' steps
      // too (Guy's pick, 2026-11-28): their loudest step counts as tier 1.
      if (quietBeams(b, tierNumber(b), p)) touched = true
      if (touched) { b.dirty = true; changed++ }
      continue
    }
    if (quietBeams(b, tierNumber(b), p)) touched = true
    if (p.hideGear.on) {
      // The catch-all for white and blue gear in maps.
      if (b.type === 'hidelayer' && b.tier === 'normalmagicendgame' && b.visibility !== 'Hide') {
        hideBlock(b)
        touched = true
      } else if (isEarlyMapGear(b) && b.visibility !== 'Hide') {
        const left = onlyRares(b)
        if (left === false) hideBlock(b)
        if (left != null) touched = true
      }
    }
    if (p.hideRgb.on && isRgbTier(b) && b.visibility !== 'Hide') {
      // Rules for maps only stop; the rest keep working while levelling.
      if ((floorOf(b, 'AreaLevel') ?? 0) >= MAPS_FROM) hideBlock(b)
      else b.conditions = [...b.conditions, cond('AreaLevel', '<', [MAPS_FROM])]
      touched = true
    }
    if (p.lowMaps.on && b.type === 'maps' && !b.continue && b.visibility !== 'Hide') {
      const cap = mapTierCap(b)
      if (cap != null && cap < p.lowMaps.tier) {
        // A hidden copy above the rule, so what it lets through (a map above
        // the zone you're in is progress, an influenced map) still gets this
        // rule's own look, not NeverSink's plain catch-all.
        mapCopies.push([b, addedBlock(PRESET_TYPE, 'lowmaps', `maps below tier ${p.lowMaps.tier}`, [
          ...b.conditions,
          cond('HasInfluence', '', ['None']),
          cond('AreaLevel', '>=', [MAP_LEVEL_BASE + cap])
        ], 'Hide', 'Presets')])
      } else if (cap == null) {
        // NeverSink's top rule (MapTier >= 16) has no cap: a hidden copy above
        // it takes the tiers below the line, and higher ones still reach it.
        const floor = floorOf(b, 'MapTier')
        if (floor != null && floor < p.lowMaps.tier) {
          const top = p.lowMaps.tier - 1
          mapCopies.push([b, addedBlock(PRESET_TYPE, 'lowmaps', `maps below tier ${p.lowMaps.tier}`, [
            ...b.conditions,
            cond('MapTier', '<', [p.lowMaps.tier]),
            cond('HasInfluence', '', ['None']),
            cond('AreaLevel', '>=', [MAP_LEVEL_BASE + top])
          ], 'Hide', 'Presets')])
        }
      }
    }
    if (p.bigger.on && b.visibility !== 'Hide') {
      const at = b.actions.findIndex(a => a.key === 'SetFontSize')
      const size = at >= 0 ? Number(b.actions[at].args[0]) : 32
      if (size < p.bigger.size) {
        if (at >= 0) b.actions[at] = act('SetFontSize', String(p.bigger.size))
        else b.actions = [act('SetFontSize', String(p.bigger.size)), ...b.actions]
        touched = true
      }
    }
    if (p.colourBlind.on && colourBlindActions(b)) touched = true
    if (touched) { b.dirty = true; changed++ }
  }
  for (const [anchor, b] of mapCopies) { insertBefore(doc, anchor, b); changed++ }
  if (p.lowTiers.on) changed += hideLowItemTiers(doc, p.lowTiers.tier)
  placeCheapUniques(doc)
  placeSixSockets(doc)
  // Stricter files ship that tier switched off; it still marks the place.
  const gemAnchor = p.vendorQuality.on ? doc.blocks.find(isQualityGemTier) : undefined
  if (gemAnchor) {
    const b = look(addedBlock(PRESET_TYPE, 'vendorgems', '20% quality gems for the vendor', [
      cond('AreaLevel', '<=', [EARLY_MAPS_TO]),
      cond('Quality', '>=', [20]),
      cond('Class', '==', ['Skill Gems', 'Support Gems'])
    ], 'Show', 'Presets'), [120, 220, 255], 40)
    if (p.volume.on && p.volume.percent < 100) b.actions.push(act('PlayAlertSound', '2', String(Math.max(1, Math.round(300 * p.volume.percent / 100)))))
    else b.actions.push(act('PlayAlertSound', '2', '300'))
    insertBefore(doc, gemAnchor, b)
    changed++
  }
  return changed
}

// One-click presets: common changes players make by hand, kept across
// NeverSink updates. Their settings, read at startup; the rules they write
// and change are in preset-rules.ts.
import { normalizeClusterPrices } from './cluster-prices'
import type { ClusterPriceSettings } from './cluster-prices'
import { WEAPON_CLASSES, WEAPON_CLASSES2, gameWeaponClasses } from './build-rules'
import { isPoe2Loot } from './loot-game'
import { defaultGear, normalizeGear, oldNever } from './gear'
import type { GearSettings } from './gear'
import { defaultWeights, normalizeWeights } from './weight-settings'
import { defaultCurrency, normalizeCurrency } from './currency-settings'
import type { CurrencySettings } from './currency-settings'
import type { NormalizeOpts, WeightSettings } from './weight-settings'
import { defaultLook, lookChanges, normalizeLook } from './look'
import type { Look } from './look'
import { CHANCING_DIV, CHASE_DIV } from './chancing'

export interface Presets {
  // Hide currency worth less than `chaos` once you're in maps.
  cheapCurrency: { on: boolean, chaos: number }
  // Unidentified ilvl 60-74 rares for the chaos recipe, per slot (a full
  // slot can be switched off).
  chaosRecipe: { on: boolean, slots: string[] }
  // Alert sounds only for the top tiers (t1..tN).
  quiet: { on: boolean, keepTiers: number }
  // Every shown label at least this font size.
  bigger: { on: boolean, size: number }
  // Beams and minimap icons in colours that stay apart for red-green
  // colour blindness.
  colourBlind: { on: boolean }
  // 6-socket items for the vendor (7 jeweller's orbs).
  sixSockets: { on: boolean }
  // Uniques worth disenchanting for Thaumaturgic Dust: NeverSink's own dust
  // tiers (shipped switched off), and/or bases from today's prices where
  // every unique gives at least `line` dust per chaos.
  dust: { on: boolean, fromPrices: boolean, line: number }
  // White and blue gear in maps: NeverSink's catch-all hide layer stays on,
  // and its early-map and below-ilvl-86 crafting tiers keep only rares.
  hideGear: { on: boolean }
  // Divination cards worth less than `chaos` (a stack counts as a whole).
  cheapCards: { on: boolean, chaos: number }
  // Maps below `tier`; uniques, blighted, influenced and special maps stay.
  lowMaps: { on: boolean, tier: number }
  // Flasks once in maps, except 20% quality and uniques.
  hideFlasks: { on: boolean }
  // Uniques in maps on bases where every unique is worth less than `chaos`.
  cheapUniques: { on: boolean, chaos: number }
  // Normal bases worth chancing (chancing.ts): the uniques a Chance Orb can
  // make on them average `div` divines or more. Replaces NeverSink's fixed
  // chancing tiers. On by default (Guy 2026-12-17: 2 div). `off`: bases at
  // the line you switched off; `extra`: bases under it you switched on.
  chancing: { on: boolean, div: number, chase: number, off: string[], extra: string[] }
  // Splinter and shard stacks worth less than `chaos` in maps.
  cheapSplinters: { on: boolean, chaos: number }
  // Magic and rare boots with movement speed while levelling.
  msBoots: { on: boolean }
  // NeverSink's chromatic (R-G-B) rules stop once you're in maps.
  hideRgb: { on: boolean }
  // 20% quality gems and flasks for the vendor recipes, levelling and early maps.
  vendorQuality: { on: boolean }
  // Every drop sound at this share of its volume.
  volume: { on: boolean, percent: number }
  // NeverSink's cluster jewel price rules follow poe.ninja (cluster-prices.ts).
  clusterPrices: ClusterPriceSettings
  // Beams and minimap icons only for the top tiers (t1..tN).
  beams: { on: boolean, keepTiers: number }
  // While levelling, hide white and blue weapons other builds use and dim
  // the rares. 'auto' takes the weapon classes of the PoB build; 'custom'
  // keeps exactly `classes` (picked by hand, starting from a build type).
  weapons: { on: boolean, archetype: Archetype, classes: string[], offHands?: string[] }
  // Text size, background and colour strength for every rule (look.ts).
  look: Look
  // 3.30's drop tiers: white, blue and rare gear below item tier `tier`
  // once you're in maps (UnidentifiedItemTier).
  lowTiers: { on: boolean, tier: number }
  // The Gear page's table (gear.ts): replaces NeverSink's tiered gear rules.
  gear: GearSettings
  // Rare weights (beta, weights.ts): decides endgame rares by weight instead
  // of NeverSink's tiers, when on.
  weights: WeightSettings
  // Currency weights (beta, currency-weights.ts): endgame currency shows by
  // what the pile is worth instead of NeverSink's tiers, when on.
  currency: CurrencySettings
}

export type Archetype = 'auto' | 'caster' | 'melee' | 'bow' | 'minion' | 'custom'

export function defaultPresets (): Presets {
  return {
    cheapCurrency: { on: false, chaos: 1 },
    chaosRecipe: { on: false, slots: RECIPE_SLOTS.map(s => s.key) },
    quiet: { on: false, keepTiers: 2 },
    bigger: { on: false, size: 36 },
    colourBlind: { on: false },
    sixSockets: { on: false },
    dust: { on: false, fromPrices: false, line: DUST_LINE },
    hideGear: { on: false },
    cheapCards: { on: false, chaos: 2 },
    lowMaps: { on: false, tier: 14 },
    hideFlasks: { on: false },
    cheapUniques: { on: false, chaos: 1 },
    chancing: { on: true, div: CHANCING_DIV, chase: CHASE_DIV, off: [], extra: [] },
    cheapSplinters: { on: false, chaos: 1 },
    msBoots: { on: false },
    hideRgb: { on: false },
    vendorQuality: { on: false },
    volume: { on: false, percent: 60 },
    beams: { on: false, keepTiers: 2 },
    weapons: { on: false, archetype: 'auto', classes: [] },
    look: defaultLook(),
    lowTiers: { on: false, tier: 3 },
    gear: defaultGear(),
    weights: defaultWeights(),
    currency: defaultCurrency(),
    clusterPrices: normalizeClusterPrices(undefined)
  }
}

// Weapon classes each archetype keeps; the rest are hidden while levelling.
// `classes2`: PoE 2's (build-rules.ts WEAPON_CLASSES2).
export const ARCHETYPES: Array<{ key: Archetype, label: string, classes: string[], classes2: string[] }> = [
  { key: 'auto', label: 'Auto (PoB build)', classes: [], classes2: [] },
  { key: 'caster', label: 'Caster', classes: ['Wands', 'Sceptres', 'Rune Daggers', 'Daggers', 'Staves'], classes2: ['Wands', 'Sceptres', 'Staves'] },
  { key: 'melee', label: 'Melee attack', classes: ['Claws', 'Daggers', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Thrusting One Hand Swords', 'Sceptres', 'Staves', 'Warstaves', 'Two Hand Axes', 'Two Hand Maces', 'Two Hand Swords'], classes2: ['Daggers', 'Flails', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Quarterstaves', 'Spears', 'Talismans', 'Two Hand Axes', 'Two Hand Maces', 'Two Hand Swords'] },
  { key: 'bow', label: 'Bow', classes: ['Bows'], classes2: ['Bows', 'Crossbows', 'Traps'] },
  { key: 'minion', label: 'Minion', classes: ['Wands', 'Sceptres', 'Rune Daggers', 'Staves'], classes2: ['Wands', 'Sceptres', 'Staves'] },
  { key: 'custom', label: 'Custom', classes: [], classes2: [] }
]
// A build type's weapon classes in the game the filter is for.
const archetypeList = (a: (typeof ARCHETYPES)[number]) => isPoe2Loot() ? a.classes2 : a.classes
// Every off-hand chip's key in either game (levelling-gear.ts offHandKinds).
export const OFF_HAND_KEYS = ['Shields', 'Bucklers', 'Foci', 'Quivers']

const DUST_LINE = 5000

// Quiet mode and fewer beams keep at least NeverSink's top two tiers: both
// wear its red beam (Guy's call, 2026-11-14). A saved 1 reads as 2.
export const MIN_KEEP_TIERS = 2

// `opts.restored`: an older copy taken back (weight-settings.ts NormalizeOpts).
// A saved list of base names: strings only, each once.
const baseList = (v: unknown): string[] => Array.isArray(v) ? [...new Set(v.filter((x): x is string => typeof x === 'string' && x.length > 0))] : []

export function normalizePresets (p: Partial<Presets> | undefined, opts: NormalizeOpts = {}): Presets {
  const d = defaultPresets()
  const num = (v: unknown, lo: number, hi: number, dflt: number) => typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : dflt
  const on = (v: { on?: unknown } | undefined) => typeof v?.on === 'boolean' ? v.on : false
  return {
    cheapCurrency: { on: on(p?.cheapCurrency), chaos: num(p?.cheapCurrency?.chaos, 0.1, 50, d.cheapCurrency.chaos) },
    chaosRecipe: { on: on(p?.chaosRecipe), slots: Array.isArray(p?.chaosRecipe?.slots) ? p!.chaosRecipe!.slots.filter(s => RECIPE_SLOTS.some(r => r.key === s)) : d.chaosRecipe.slots },
    quiet: { on: on(p?.quiet), keepTiers: Math.round(num(p?.quiet?.keepTiers, MIN_KEEP_TIERS, 5, d.quiet.keepTiers)) },
    bigger: { on: on(p?.bigger), size: Math.round(num(p?.bigger?.size, 25, 45, d.bigger.size)) },
    colourBlind: { on: on(p?.colourBlind) },
    sixSockets: { on: on(p?.sixSockets) },
    dust: { on: on(p?.dust), fromPrices: typeof p?.dust?.fromPrices === 'boolean' ? p.dust.fromPrices : false, line: Math.round(num(p?.dust?.line, 100, 1_000_000, d.dust.line)) },
    hideGear: { on: on(p?.hideGear) },
    cheapCards: { on: on(p?.cheapCards), chaos: num(p?.cheapCards?.chaos, 0.1, 50, d.cheapCards.chaos) },
    lowMaps: { on: on(p?.lowMaps), tier: Math.round(num(p?.lowMaps?.tier, 2, 17, d.lowMaps.tier)) },
    hideFlasks: { on: on(p?.hideFlasks) },
    cheapUniques: { on: on(p?.cheapUniques), chaos: num(p?.cheapUniques?.chaos, 0.1, 50, d.cheapUniques.chaos) },
    // On unless switched off: saved settings from before it existed get it.
    chancing: { on: typeof p?.chancing?.on === 'boolean' ? p.chancing.on : d.chancing.on, div: num(p?.chancing?.div, 0.1, 1000, d.chancing.div), chase: num(p?.chancing?.chase, 1, 10000, d.chancing.chase), off: baseList(p?.chancing?.off), extra: baseList(p?.chancing?.extra) },
    cheapSplinters: { on: on(p?.cheapSplinters), chaos: num(p?.cheapSplinters?.chaos, 0.1, 50, d.cheapSplinters.chaos) },
    msBoots: { on: on(p?.msBoots) },
    hideRgb: { on: on(p?.hideRgb) },
    vendorQuality: { on: on(p?.vendorQuality) },
    volume: { on: on(p?.volume), percent: Math.round(num(p?.volume?.percent, 5, 100, d.volume.percent)) },
    beams: { on: on(p?.beams), keepTiers: Math.round(num(p?.beams?.keepTiers, MIN_KEEP_TIERS, 5, d.beams.keepTiers)) },
    weapons: normalizeWeapons(p?.weapons, on(p?.weapons), d.weapons),
    look: normalizeLook(p?.look),
    lowTiers: { on: on(p?.lowTiers), tier: Math.round(num(p?.lowTiers?.tier, ITEM_TIER_MIN, ITEM_TIER_MAX, d.lowTiers.tier)) },
    gear: normalizeGear(p?.gear),
    weights: withNever(normalizeWeights(p?.weights, opts), oldNever(p?.gear?.moves)),
    currency: normalizeCurrency(p?.currency),
    clusterPrices: normalizeClusterPrices(p?.clusterPrices)
  }
}

const withNever = (w: WeightSettings, bases: string[]): WeightSettings => bases.length ? { ...w, bases: { ...Object.fromEntries(bases.map(b => [b, 'never' as const])), ...w.bases } } : w

function normalizeWeapons (w: Partial<Presets['weapons']> | undefined, isOn: boolean, d: Presets['weapons']): Presets['weapons'] {
  const archetype = ARCHETYPES.some(a => a.key === w?.archetype) ? w!.archetype! : d.archetype
  // Known classes only, once each, in the game's order.
  const picked = Array.isArray(w?.classes) ? w!.classes : []
  const classes = archetype === 'custom' ? [...new Set([...WEAPON_CLASSES, ...WEAPON_CLASSES2])].filter(c => picked.includes(c)) : []
  // Off-hands picked by hand (OFF_HAND_KEYS); none: they follow the weapons.
  const offHands = Array.isArray(w?.offHands) ? [...new Set(w!.offHands.filter(k => typeof k === 'string' && OFF_HAND_KEYS.includes(k)))] : null
  return { on: isOn, archetype, classes, ...(offHands ? { offHands } : {}) }
}

export const RECIPE_SLOTS = [
  { key: 'body', label: 'Body armours', classes: ['Body Armours'], colour: [255, 80, 80] },
  { key: 'helmet', label: 'Helmets', classes: ['Helmets'], colour: [255, 170, 60] },
  { key: 'gloves', label: 'Gloves', classes: ['Gloves'], colour: [240, 230, 80] },
  { key: 'boots', label: 'Boots', classes: ['Boots'], colour: [90, 220, 90] },
  { key: 'belt', label: 'Belts', classes: ['Belts'], colour: [80, 210, 230] },
  { key: 'amulet', label: 'Amulets', classes: ['Amulets'], colour: [110, 140, 255] },
  { key: 'ring', label: 'Rings', classes: ['Rings'], colour: [200, 110, 255] },
  // Small one-handers fit the stash; two of them make the weapon slot.
  { key: 'weapon', label: 'Small weapons', classes: ['Daggers', 'Rune Daggers', 'Wands', 'Sceptres', 'Claws', 'One Hand Maces'], colour: [230, 230, 230] }
] as const

// 3.30's item tiers run 2 to 5.
const ITEM_TIER_MIN = 2
const ITEM_TIER_MAX = 5

export function archetypeClasses (p: Presets, buildWeapons: string[] | null): string[] | null {
  if (p.weapons.archetype === 'auto') return buildWeapons?.length ? buildWeapons : null
  // Only this game's classes: a share code or profile can carry the other's.
  if (p.weapons.archetype === 'custom') return p.weapons.classes.filter(c => gameWeaponClasses().includes(c))
  return archetypeList(ARCHETYPES.find(a => a.key === p.weapons.archetype)!)
}

// A chip clicked: the kept list with `cls` flipped. A list that matches a
// build type exactly goes back to that type; anything else is Custom.
// Auto with no PoB build hides nothing, so it starts from every type; the
// build's own list goes back to Auto, so it follows later build changes.
export function toggleWeaponClass (p: Presets, buildWeapons: string[] | null, cls: string): Presets['weapons'] {
  const start = archetypeClasses(p, buildWeapons) ?? gameWeaponClasses()
  const next = start.includes(cls) ? start.filter(c => c !== cls) : [...start, cls]
  const classes = gameWeaponClasses().filter(c => next.includes(c))
  const sameAs = (list: string[]) => list.length === classes.length && list.every(c => classes.includes(c))
  if (buildWeapons?.length && sameAs(gameWeaponClasses().filter(c => buildWeapons.includes(c)))) {
    return { on: p.weapons.on, archetype: 'auto', classes: [], ...(p.weapons.offHands ? { offHands: p.weapons.offHands } : {}) }
  }
  const same = ARCHETYPES.find(a => a.key !== 'auto' && a.key !== 'custom' && sameAs(archetypeList(a)))
  // Off-hands picked by hand stay picked.
  const off = p.weapons.offHands ? { offHands: p.weapons.offHands } : {}
  return same
    ? { on: p.weapons.on, archetype: same.key, classes: [], ...off }
    : { on: p.weapons.on, archetype: 'custom', classes, ...off }
}

// Look, cluster prices and chancing bases are on from the start, so they only
// count once changed from it. A number a save is too old to have (chancing's
// `chase`) reads as shipped.
export const asShipped = (p: Presets, k: string): boolean => {
  if (k === 'look') return !lookChanges(p.look)
  if (k !== 'clusterPrices' && k !== 'chancing') return false
  const fresh = defaultPresets()[k]
  return JSON.stringify({ ...fresh, ...p[k] }) === JSON.stringify(fresh)
}
const ON_FROM_START = ['look', 'clusterPrices', 'chancing']
export function presetsOn (p: Presets): boolean {
  return Object.entries(p).some(([k, v]) => ON_FROM_START.includes(k) ? !asShipped(p, k) : v.on)
}

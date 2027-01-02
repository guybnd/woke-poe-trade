// How the Loot tab's items look at each step: the class ladders, the section
// colours and icons, and the looks of their own (gold, tablets, chase uniques,
// 6-links).
import { CARD_LOOK } from './card-classes'
import type { CStep, CurrencySettings } from './currency-settings'
import { readStyle } from './edits'
import type { StylePatch } from './edits'
import { act } from './filter-parts'
import { FLASK_LOOK } from './flask-classes'
import { FRAGMENT_LOOK } from './fragment-classes'
import { GEM_LOOK, LINEAGE_CAT, LINEAGE_EDGE } from './gem-classes'
import { JEWEL_LOOK } from './jewel-classes'
import { LEAGUE_LOOK } from './league-classes'
import { kindOf, sectionMode } from './loot-sections'
import type { LootKind } from './loot-sections'
import { MAP_EDGE, MAP_LOOK, NORMAL_MAP_CAT, normalMapLook } from './map-classes'
import type { FilterAction, FilterCondition } from './parse'
import { SPECIAL_LOOK } from './special-gear'
import { topStepActions } from './top-step'
import { HIGH_VAR_CAT, HIGH_VAR_LOOK, SIXLINK_CAT, SIXLINK_LOOK, UNIQUE_LOOK, chaseLookOf } from './unique-classes'

// How each step looks. Currency keeps its own colour up to Big; Tink is the
// shared top step (top-step.ts): red on white, with the big sound and a beam.
export function currencyActions (step: CStep): FilterAction[] {
  switch (step) {
    case 0: return [act('SetFontSize', 18), act('DisableDropSound', 'True')]
    case 1: return [act('SetFontSize', 32), act('SetTextColor', 235, 210, 150, 255), act('SetBorderColor', 106, 95, 68, 255), act('SetBackgroundColor', 0, 0, 0, 215)]
    case 2: return [act('SetFontSize', 37), act('SetTextColor', 255, 219, 111, 255), act('SetBorderColor', 255, 219, 111, 255), act('SetBackgroundColor', 51, 44, 22, 255), act('PlayAlertSound', 2, 180), act('MinimapIcon', 2, 'Yellow', 'Circle')]
    case 3: return [act('SetFontSize', 41), act('SetTextColor', 0, 0, 0, 255), act('SetBorderColor', 235, 210, 150, 255), act('SetBackgroundColor', 255, 190, 0, 255), act('PlayAlertSound', 3, 250), act('PlayEffect', 'Yellow', 'Temp'), act('MinimapIcon', 1, 'Yellow', 'Circle')]
    // Big: sound 3, calmer than Tink's 6 (sound 1 was too close).
    case 4: return [act('SetFontSize', 45), act('SetTextColor', 0, 0, 0, 255), act('SetBorderColor', 235, 210, 150, 255), act('SetBackgroundColor', 255, 93, 27, 255), act('PlayAlertSound', 3, 300), act('PlayEffect', 'Yellow'), act('MinimapIcon', 0, 'Yellow', 'Circle')]
    case 5: return topStepActions('currency')
  }
}

// Each category's own colour ("the colouring all being the same for every
// item type feels lame"): text on Small to Big, and the map icon's colour
// and shape where the step has one (Decent, Big). Tink stays the shared red
// on white.
export const CAT_LOOK: Record<string, { text: [number, number, number], color: string, shape: string }> = {
  orbs: { text: [235, 210, 150], color: 'Yellow', shape: 'Circle' },
  influence: { text: [200, 160, 255], color: 'Purple', shape: 'Circle' },
  catalysts: { text: [120, 220, 230], color: 'Cyan', shape: 'Circle' },
  atlas: { text: [140, 185, 255], color: 'Blue', shape: 'Circle' },
  expedition: { text: [255, 170, 90], color: 'Orange', shape: 'Circle' },
  // Not red: red beams and map icons are kept for Tink (sure profit).
  tainted: { text: [235, 95, 95], color: 'Purple', shape: 'Circle' },
  essences: { text: [230, 140, 240], color: 'Pink', shape: 'Circle' },
  fossils: { text: [220, 205, 175], color: 'Brown', shape: 'Circle' },
  oils: { text: [255, 200, 90], color: 'Orange', shape: 'Circle' },
  delirium: { text: [215, 215, 230], color: 'White', shape: 'Circle' },
  omens: { text: [150, 200, 255], color: 'Blue', shape: 'Circle' },
  tattoos: { text: [140, 220, 140], color: 'Green', shape: 'Circle' },
  ducats: { text: [255, 215, 60], color: 'Yellow', shape: 'Circle' },
  threads: { text: [240, 160, 220], color: 'Purple', shape: 'Circle' },
  splinters: { text: [180, 220, 255], color: 'Cyan', shape: 'Circle' },
  harvest: { text: [130, 230, 110], color: 'Green', shape: 'Circle' },
  embers: { text: [255, 130, 60], color: 'Orange', shape: 'Circle' },
  runegrafts: { text: [255, 120, 160], color: 'Pink', shape: 'Circle' },
  gold: { text: [255, 211, 90], color: 'Yellow', shape: 'Cross' },
  other: { text: [210, 190, 140], color: 'Grey', shape: 'Circle' },
  // PoE 2's sections (each its own colour, as PoE 1's): the same colour as
  // PoE 1's section of the same kind, a new one where PoE 1 has none.
  // Before this they all fell back to Other's grey.
  orbs2: { text: [235, 210, 150], color: 'Yellow', shape: 'Circle' },
  essences2: { text: [230, 140, 240], color: 'Pink', shape: 'Circle' },
  omens2: { text: [150, 200, 255], color: 'Blue', shape: 'Circle' },
  runes2: { text: [120, 220, 200], color: 'Cyan', shape: 'Circle' },
  cores2: { text: [255, 170, 90], color: 'Orange', shape: 'Circle' },
  idols2: { text: [225, 200, 160], color: 'Brown', shape: 'Circle' },
  augments2: { text: [200, 170, 255], color: 'Purple', shape: 'Circle' },
  legacy2: { text: [175, 150, 215], color: 'Purple', shape: 'Circle' },
  catalysts2: { text: [120, 220, 230], color: 'Cyan', shape: 'Circle' },
  // Orchid, not Delirium's white ("white reads too common").
  emotions2: { text: [215, 120, 255], color: 'Purple', shape: 'Circle' },
  splinters2: { text: [180, 220, 255], color: 'Cyan', shape: 'Circle' },
  // PoE 1's Abyss jewel green, so Abyss is one colour in both games.
  abyss2: { text: [150, 215, 120], color: 'Green', shape: 'Circle' },
  wombgifts2: { text: [249, 150, 25], color: 'Orange', shape: 'Circle' },
  exped2: { text: [255, 170, 90], color: 'Orange', shape: 'Circle' },
  verisium2: { text: [170, 230, 255], color: 'Blue', shape: 'Circle' },
  forge2: { text: [235, 95, 95], color: 'Purple', shape: 'Circle' }, // red icons are Tink's
  alloys2: { text: [215, 215, 230], color: 'White', shape: 'Circle' },
  currother2: { text: [210, 190, 140], color: 'Grey', shape: 'Circle' }
}

// The ladder (O2C: the orange the game's players know). Small: the category colour on black. Normal: a vivid category
// colour on a dark box of it. Decent and Big: currency black on amber and on orange, edged in the category colour; other
// classes their own fills (CLASS_FILL). Tink: red on white with the category's border and map icon (beam red). A step sets
// loudness only (size, sound, beam, icon size): its edits apply to every category. A category sets its colour and map icon.
const mixTo = (c: number[], to: number, f: number) => c.map(v => Math.round(v + (to - v) * f))
// The colour pushed 80% further from grey (Normal: "as now but more saturated").
const vivid = (c: number[]) => { const g = (c[0] + c[1] + c[2]) / 3; return c.map(v => Math.max(0, Math.min(255, Math.round(v + (v - g) * 0.8)))) }
// Each class's own Decent and Big ("it all looks the same as currency"). Currency keeps the
// amber and orange boxes players know; every other class fills with its own colour, so a gem
// reads teal, a unique brown, a card blue, a special map its kind's tint and a fragment
// purple at a glance. Decent: dark text on the class colour. Big: light text on the class
// colour deepened, with a light edge. Loudness still comes from size, sound, beam and icon.
// Red stays Tink's.
type Rgb = [number, number, number]
const CLASS_FILL: Partial<Record<LootKind, { decent: { bg: Rgb, text: Rgb }, big: { bg: Rgb, text: Rgb, edge: Rgb } }>> = {
  gems: { decent: { bg: [27, 200, 190], text: [0, 0, 0] }, big: { bg: [0, 100, 95], text: [255, 255, 255], edge: [190, 255, 250] } },
  uniques: { decent: { bg: [185, 125, 75], text: [0, 0, 0] }, big: { bg: [125, 55, 15], text: [255, 255, 255], edge: [255, 225, 190] } },
  cards: { decent: { bg: [120, 200, 255], text: [0, 0, 0] }, big: { bg: [0, 75, 190], text: [255, 255, 255], edge: [205, 235, 255] } },
  fragments: { decent: { bg: [195, 145, 255], text: [0, 0, 0] }, big: { bg: [90, 30, 150], text: [255, 255, 255], edge: [235, 215, 255] } },
  // Maps: mapCard below always sets a special map's card (its kind's tint);
  // this entry only keeps fillOf defined. Tink is red text on white.
  maps: { decent: { bg: [255, 255, 255], text: [0, 0, 0] }, big: { bg: [255, 255, 255], text: [0, 0, 0], edge: [255, 255, 255] } },
  // Special gear: a green no other class uses.
  special: { decent: { bg: [110, 225, 160], text: [0, 0, 0] }, big: { bg: [10, 95, 55], text: [255, 255, 255], edge: [200, 255, 220] } }
}

// A category with a fill of its own, whatever its class (none now: gold has
// its own ladder, GOLD_LOOK).
const CAT_FILL: Record<string, NonNullable<typeof CLASS_FILL[LootKind]>> = {}
const fillOf = (cat: string) => CAT_FILL[cat] ?? CLASS_FILL[kindOf(cat)]

// Gold piles (14, T2: "never outlines", "always some sort of transparent",
// "always a gold tint", and "i dont want to mix in drops sounds with gold
// sounds"): one dark gold glass on every step, no edge, the text brighter
// each step; Small to Decent make no sound, Big and Tink play sound 14, which
// no drop step uses; Tink's beam and cross are orange, not red. Size, beam
// and cross make a step louder. Both palettes.
const GOLD_GLASS: Rgb = [45, 33, 0]
const GOLD_GLASS_ALPHA = 179
const GOLD_TEXT: Rgb[] = [[170, 140, 70], [215, 180, 90], [245, 205, 105], [255, 225, 140], [255, 245, 200]]
export const GOLD_SOUND = '14'
const GOLD_VOLUME: Array<number | null> = [null, null, null, 200, 300]
// Special maps from Normal to Big ("too similar to a normal T16"; picked A), one style for every
// map kind: Plain maps stay black on white with a grey edge (map-floor.ts), so a coloured card
// or edge says "special". Size, sound and beam make the step louder. tint, black on the kind's
// colour. 'dark' and 'edge' (black on white) come from settings saved when the section had a
// style menu.
type MapStyle = NonNullable<CurrencySettings['mapLook']>
const lum = (c: number[]) => (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255
// Black text, or white on a dark colour you picked for the section.
const ink = (bg: number[]) => lum(bg) < 0.4 ? [255, 255, 255] : [0, 0, 0]
const mapCard = (step: CStep, rgb: number[], style: MapStyle | undefined, edge?: number[]): { bg: number[], edge: number[], text: number[] } | undefined => {
  if (step < 2 || step > 4) return undefined
  if (style === 'edge') { const bg = step === 2 ? [205, 205, 205] : [255, 255, 255]; return { bg, edge: rgb, text: [0, 0, 0] } }
  if (style === 'dark') {
    const bg = mixTo(rgb, 0, step === 4 ? 0.62 : step === 3 ? 0.8 : 0.85)
    return { bg, edge: rgb, text: step === 4 ? [255, 255, 255] : lum(rgb) < 0.45 ? [255, 255, 255] : rgb }
  }
  // White here; map-floor.ts tintMaps colours it by rarity. Unique maps keep their own brown.
  if (edge) { const v = [168, 214, 255][step - 2]; return { bg: [v, v, v], edge, text: [0, 0, 0] } }
  const bg = step === 4 ? rgb : mixTo(rgb, 255, step === 3 ? 0.3 : 0.5)
  return { bg, edge: step === 4 ? [255, 255, 255] : mixTo(rgb, 0, step === 3 ? 0.45 : 0.35), text: ink(bg) }
}

// The palettes ("not loving the default currency looks compared to classic
// poe ones"; picked B, then one palette for every class). Classic, the
// default: each class one NeverSink-style ladder, Small its colour on a dark
// box, Normal to Big a lighter to deeper fill, the section's colour on the
// edge; one map icon shape and colour per class. Colourful: the look before,
// each section its own colours.
export const PALETTES = [
  { id: 'classic', name: 'Classic', desc: 'One ladder and one map icon per class, like the in-game filters players know; each section only colours the edge' },
  { id: 'vivid', name: 'Colourful', desc: 'Each section its own colours and map icon colour' }
] as const
export type Palette = typeof PALETTES[number]['id']
type Pair = readonly [Rgb, Rgb]
const DK: Rgb = [20, 20, 0]
const WH: Rgb = [255, 255, 255]
const BK: Rgb = [0, 0, 0]
// Small, Normal, Decent, Big: [text, ground]. Currency's is NeverSink's
// currency tiers (t8, t6, t5, t3); the others its class tiers. Jewels have no
// one colour there (rarity colours them): lemon, the rare jewel's.
const CUR_LADDER: Pair[] = [[[190, 178, 135], DK], [BK, [210, 178, 135]], [BK, [213, 159, 0]], [BK, [240, 90, 35]]]
const CLASSIC_LADDER: Partial<Record<LootKind, Pair[]>> = {
  currency: CUR_LADDER,
  // League items steel, flasks olive, jewels rose, uniques brown text on
  // every step (ideas 1, 2 and 11: each class its own hue, and an item with
  // a rarity keeps its rarity colour as the text; see rarityText). Dark
  // grounds so any rarity colour reads on them.
  league: [[[190, 200, 215], DK], [[190, 200, 215], [40, 50, 65]], [[210, 220, 235], [60, 75, 95]], [WH, [85, 100, 125]]],
  flasks: [[[136, 136, 255], DK], [[136, 136, 255], [40, 40, 10]], [[136, 136, 255], [70, 70, 15]], [[136, 136, 255], [100, 100, 20]]],
  // Big: light brown on a deep brown, not NeverSink's brown on white ("big
  // looks much like tink"); white stays Tink's.
  uniques: [[[175, 96, 37], DK], [[175, 96, 37], [53, 13, 13]], [[175, 96, 37], [95, 35, 10]], [[255, 215, 170], [125, 55, 15]]],
  cards: [[[39, 141, 192], DK], [BK, [39, 141, 192]], [BK, [0, 220, 240]], [WH, [0, 20, 180]]],
  fragments: [[[175, 120, 230], DK], [BK, [175, 120, 230]], [BK, [180, 0, 255]], [WH, [110, 0, 170]]],
  gems: [[[30, 190, 190], DK], [BK, [30, 190, 190]], [BK, [20, 240, 240]], [[20, 240, 240], [6, 0, 60]]],
  jewels: [[[255, 255, 119], DK], [[255, 255, 119], [55, 10, 40]], [[255, 255, 119], [90, 15, 65]], [[255, 255, 119], [125, 20, 90]]],
  special: [[[255, 255, 119], DK], [[255, 255, 119], [0, 55, 30]], [[255, 255, 119], [0, 85, 45]], [[255, 255, 119], [0, 115, 60]]]
}
// Each Classic step's league ground: the section colour scaled so its
// brightest channel is this (Small darkest, Big brightest).
const LEAGUE_GROUND = [64, 76, 88, 100]
// PoE 2's league-mechanic currency (Crimson Copper looked like any orb:
// "league currency should have special color").
export const LEAGUE_CURRENCY2: ReadonlySet<string> = new Set(['forge2', 'alloys2', 'verisium2', 'exped2', 'abyss2', 'emotions2', 'catalysts2', 'splinters2', 'wombgifts2'])
// Core crafting currency: the yellow currency circle on Classic. Every other
// currency section is a mechanic's ("like PoE 1"): in both games it keeps
// the currency ladder with its colour on the edge, and takes that colour for
// its map icon and beam too.
export const CORE_CURRENCY: ReadonlySet<string> = new Set(['orbs', 'other', 'orbs2', 'essences2', 'omens2', 'runes2', 'cores2', 'idols2', 'augments2', 'legacy2', 'currother2'])
const mechanicIcon = (cat: string) => kindOf(cat) === 'league' || cat === TABLET_CAT || (kindOf(cat) === 'currency' && !CORE_CURRENCY.has(cat))
const leagueLook = (cat: string) => kindOf(cat) === 'league'
// League items on Big: gold text on a deep tint of the mechanic, its colour
// on the edge, so Big reads as big in any colour.
const LEAGUE_BIG_TEXT: Rgb = [255, 214, 90]
const LEAGUE_BIG_GROUND = 70
const tintDark = (c: number[], top: number) => { const m = Math.max(1, ...c); return c.map(v => Math.round(v * top / m)) }
// One map icon per class on Classic (square maps, circle currency, cross
// gold, house fragments, moon cards, hexagon gear, raindrop flasks and
// tinctures). Maps keep each kind's colour (special maps), gold its cross;
// red stays Tink's.
export const CLASS_ICON: Partial<Record<LootKind, { color: string, shape: string }>> = {
  currency: { color: 'Yellow', shape: 'Circle' },
  uniques: { color: 'Brown', shape: 'Star' },
  cards: { color: 'Blue', shape: 'Moon' },
  fragments: { color: 'Purple', shape: 'UpsideDownHouse' },
  gems: { color: 'Cyan', shape: 'Triangle' },
  jewels: { color: 'Pink', shape: 'Diamond' },
  special: { color: 'White', shape: 'Hexagon' },
  league: { color: 'Grey', shape: 'Pentagon' },
  flasks: { color: 'Pink', shape: 'Raindrop' }
}
// Sections that keep their own look on Classic too.
const OWN_LOOK = new Set(['uniqchase', SIXLINK_CAT, 'gold'])
type Modes = Partial<Pick<CurrencySettings, 'catMode'>>
const highVar = (cat: string, c: Modes) => cat === HIGH_VAR_CAT && sectionMode({ catMode: c.catMode ?? {} }, cat) === 'always'
const classicOf = (cat: string, c: Pick<CurrencySettings, 'palette'> & Modes) => c.palette !== 'vivid' && !OWN_LOOK.has(cat) && !highVar(cat, c)

export function catColour (cat: string, c: Pick<CurrencySettings, 'cats' | 'chaseLook'> & Partial<Pick<CurrencySettings, 'palette' | 'catMode'>>): { rgb: [number, number, number], color: string, shape: string } {
  const d = highVar(cat, c) ? { ...UNIQUE_LOOK[cat], text: HIGH_VAR_LOOK.text, color: HIGH_VAR_LOOK.color } : cat === 'uniqchase' ? { ...UNIQUE_LOOK.uniqchase, text: chaseLookOf(c.chaseLook).text as [number, number, number], color: chaseLookOf(c.chaseLook).color } : CAT_LOOK[cat] ?? FRAGMENT_LOOK[cat] ?? CARD_LOOK[cat] ?? UNIQUE_LOOK[cat] ?? GEM_LOOK[cat] ?? MAP_LOOK[cat] ?? JEWEL_LOOK[cat] ?? LEAGUE_LOOK[cat] ?? SPECIAL_LOOK[cat] ?? FLASK_LOOK[cat] ?? CAT_LOOK.other
  const own = c.cats[cat]
  const strict = classicOf(cat, c) ? CLASS_ICON[kindOf(cat)] : undefined
  // League and mechanic currency sections keep their own icon colour on
  // Classic too ("why do sanctum relics not have a special color";
  // 2026-12-18 for PoE 1's mechanic currency): the shape says the class,
  // its colour which mechanic.
  if (strict && mechanicIcon(cat)) return { rgb: own?.text ? [own.text[0], own.text[1], own.text[2]] : d.text, color: own?.icon?.color ?? d.color, shape: own?.icon?.shape ?? strict.shape }
  return {
    rgb: own?.text ? [own.text[0], own.text[1], own.text[2]] : d.text,
    color: own?.icon?.color ?? strict?.color ?? d.color,
    // Lineage supports keep their star on Classic too.
    shape: own?.icon?.shape ?? (cat === LINEAGE_CAT ? d.shape : strict?.shape ?? d.shape)
  }
}

// PoE 2's Precursor tablets, in both palettes ("single color for the
// tablets, the outline is the mechanic, and the text should be according to
// rarity. the background hue indicate pricing"): one stone box that heats up
// with the price (TABLET_GROUND), the mechanic's colour on the outline, map
// icon and beam, and the item's rarity as the text (rarityTextOn). Never
// quieter than size 40 with a medium map icon and game sound 5 ("Big map").
// Tink stays red on white, with the mechanic's outline.
export const TABLET_LOOK: Record<string, { rgb: Rgb, color: string }> = {
  Breach: { rgb: [176, 92, 255], color: 'Purple' },
  Ritual: { rgb: [255, 92, 158], color: 'Pink' },
  Irradiated: { rgb: [240, 210, 60], color: 'Yellow' },
  Delirium: { rgb: [220, 220, 240], color: 'White' },
  Expedition: { rgb: [255, 153, 51], color: 'Orange' },
  Abyss: { rgb: [92, 230, 92], color: 'Green' },
  Overseer: { rgb: [100, 180, 255], color: 'Blue' },
  Temple: { rgb: [70, 200, 200], color: 'Cyan' }
}
export const TABLET_CAT = 'tablets2'
// Small charcoal, Normal umber, Decent bronze, Big ember.
export const TABLET_GROUND: Rgb[] = [[18, 17, 16], [50, 38, 20], [82, 56, 12], [120, 50, 10]]
const TABLET_FONT = 40
const TABLET_SOUND = { id: '5', volume: 250 }
const tabletMechanic = (name: string | undefined): { rgb: Rgb, color: string } | undefined =>
  name ? TABLET_LOOK[/^(\w+) Tablet$/.exec(name)?.[1] ?? ''] : undefined
function tabletLook (step: CStep, name: string | undefined, out: StylePatch, own: { sound?: unknown }, rgb: Rgb, text: readonly number[] | undefined): void {
  const m = tabletMechanic(name)
  const col = (a: readonly number[]) => [a[0], a[1], a[2], 255] as [number, number, number, number]
  out.border = col(m?.rgb ?? rgb)
  if (step > 4) return
  out.text = col(text ?? RARITY_RGB.Normal)
  out.background = col(TABLET_GROUND[step - 1])
  out.fontSize = Math.max(out.fontSize ?? readStyle(currencyActions(step)).fontSize ?? 0, TABLET_FONT)
  const icon = out.icon ?? readStyle(currencyActions(step)).icon
  out.icon = { size: Math.min(icon?.size ?? 1, 1), color: m?.color ?? out.icon?.color ?? 'Brown', shape: 'Kite' }
  if (own.sound === undefined && step <= 2) out.sound = { ...TABLET_SOUND }
  if (m && out.effect) out.effect = { ...out.effect, color: m.color }
}

export function currencyLook (step: CStep, cat: string, c: Pick<CurrencySettings, 'steps' | 'cats' | 'chaseLook' | 'mapLook'> & Partial<Pick<CurrencySettings, 'palette' | 'goldSound' | 'catMode'>>, name?: string): StylePatch {
  if (step === 0) return {}
  const { rgb, color, shape } = catColour(cat, c)
  const own = c.steps[String(step)] ?? {}
  const base = readStyle(currencyActions(step))
  const size = (own.icon !== undefined ? own.icon : base.icon)?.size
  const effect = own.effect !== undefined ? own.effect : base.effect
  const out: StylePatch = {}
  if (own.fontSize !== undefined) out.fontSize = own.fontSize
  if (own.sound !== undefined) out.sound = own.sound
  const col = (a: number[], alpha = 255) => [a[0], a[1], a[2], alpha] as [number, number, number, number]
  switch (step) {
    case 1: Object.assign(out, { text: col(rgb), border: col(mixTo(rgb, 0, 0.55)), background: col([0, 0, 0], 215) }); break
    case 2: { const k = vivid(rgb); Object.assign(out, { text: col(k), border: col(k), background: col(mixTo(k, 0, 0.8)) }); break }
    case 3: { const f = fillOf(cat); Object.assign(out, f ? { text: col(f.decent.text), border: col(mixTo(rgb, 0, 0.55)), background: col(f.decent.bg) } : { text: col([0, 0, 0]), border: col(rgb), background: col([255, 190, 0]) }); break }
    case 4: { const f = fillOf(cat); Object.assign(out, f ? { text: col(f.big.text), border: col(c.cats[cat]?.text ? rgb : f.big.edge), background: col(f.big.bg) } : { text: col([0, 0, 0]), border: col(rgb), background: col([255, 93, 27]) }); break }
    case 5: Object.assign(out, { border: col(rgb) }); break
  }
  // Classic: the class's ladder; Small takes your own colour for the section
  // as its text, the other steps show the section only on the edge (lighter
  // on a dark ground, darker on a light one).
  const lad = step >= 1 && step <= 4 && classicOf(cat, c) ? CLASSIC_LADDER[kindOf(cat)] : undefined
  if (lad) {
    const [t, b] = lad[step - 1]
    const league = leagueLook(cat)
    const text = step === 1 && c.cats[cat]?.text ? rgb : league && step === 4 ? LEAGUE_BIG_TEXT : t
    // League items: a ground tinted by their section's colour (relics teal,
    // Expedition orange...), deeper on quiet steps; the text stays the
    // item's rarity colour, so the ground stays dark whatever the colour
    // (a white section is grey, never light).
    // (A dark colour of your own as Small's text: its ground goes darker still.)
    const ground = league ? tintDark(rgb, step === 1 && c.cats[cat]?.text ? Math.min(LEAGUE_GROUND[0], Math.max(...rgb) * 0.4) : step === 4 ? LEAGUE_BIG_GROUND : LEAGUE_GROUND[step - 1]) : b
    // League items: the mechanic's colour itself on the edge (it was mixed
    // half way to white and read as white).
    const edge = step === 1 || league ? rgb : lum(ground) < 0.3 ? mixTo(rgb, 255, 0.5) : mixTo(rgb, 0, 0.35)
    Object.assign(out, { text: col(text), border: col(edge), background: col(ground) })
  }
  // Every map's sound is 30% quieter, unless you set the step's yourself.
  if (kindOf(cat) === 'maps' && own.sound === undefined && base.sound) out.sound = { ...base.sound, volume: Math.round(base.sound.volume * 0.7) }
  const card = kindOf(cat) === 'maps' ? mapCard(step, rgb, c.mapLook, MAP_EDGE[cat] && c.cats[cat]?.text ? mixTo(rgb, 0, 0.35) : MAP_EDGE[cat]) : undefined
  if (card) Object.assign(out, { text: col(card.text), border: col(card.edge), background: col(card.bg) })
  // Tink's icon is red, in the category's shape; gold's orange.
  const top = cat === 'gold' ? 'Orange' : 'Red'
  out.icon = size == null ? null : { size, color: step === 5 ? top : color, shape }
  // A red beam is Tink's alone.
  out.effect = effect ? { ...effect, color: step === 5 ? top : cat === 'mapcorr' && color === 'Red' ? 'Pink' : color } : null
  if (cat === TABLET_CAT) tabletLook(step, name, out, own, rgb, c.cats[cat]?.text)
  if (cat === 'gold') {
    const t = c.cats[cat]?.text
    Object.assign(out, { text: col(t ?? GOLD_TEXT[step - 1]), border: null, background: col(GOLD_GLASS, GOLD_GLASS_ALPHA) })
    // Gold's own sound only: a step's sound edit is a drop sound, so it never
    // reaches gold.
    const v = GOLD_VOLUME[step - 1]
    out.sound = v == null || c.goldSound === false ? null : { id: GOLD_SOUND, volume: v }
  }
  // Chase uniques ("the T0 unique container", "needs a special look for
  // itself"): one look below Tink whatever the price, picked from
  // CHASE_LOOKS, with its own sound. Your own colour and icon for the section
  // win. 6-linked uniques ("a unique look to not bait into tink"): one look
  // below Tink whatever the price, SIXLINK_LOOK (brown on maroon, green edge,
  // beam and star). Your own colour sets the edge.
  if (cat === SIXLINK_CAT && step < 5) {
    const t = c.cats[cat]?.text
    Object.assign(out, {
      fontSize: own.fontSize ?? 45,
      text: col(SIXLINK_LOOK.text),
      border: col(t ?? SIXLINK_LOOK.edge),
      background: col(SIXLINK_LOOK.bg)
    })
    out.icon = { size: 0, color, shape }
    out.effect = { color, temp: false }
  }
  if (highVar(cat, c) && step < 5) {
    const t = c.cats[cat]?.text
    Object.assign(out, {
      fontSize: own.fontSize ?? 45,
      text: col(t ?? HIGH_VAR_LOOK.text),
      border: col(t ?? HIGH_VAR_LOOK.edge),
      background: col(HIGH_VAR_LOOK.bg)
    })
    out.icon = { size: 1, color, shape }
    out.effect = { color, temp: true }
  }
  if (cat === 'uniqchase' && step < 5) {
    const l = chaseLookOf(c.chaseLook)
    const t = c.cats[cat]?.text
    Object.assign(out, {
      fontSize: own.fontSize ?? 45,
      text: col(t ?? l.text),
      border: col(t ?? l.edge),
      background: col(l.bg)
    })
    out.icon = { size: 1, color, shape }
    out.effect = { color, temp: true }
    if (own.sound === undefined) out.sound = { id: '3', volume: 250 }
  }
  // The section's own look (full section looks): its size, edge, ground,
  // sound and beam on every step from Small to Big; its text colour and map
  // icon tint the steps above. Tink stays Tink. An item's own look still
  // goes on top of this. Lineage supports: a gold edge on every step, Tink
  // too (Guy's note on pick B: "special color border like gold/unique").
  if (cat === LINEAGE_CAT) out.border = col(LINEAGE_EDGE)
  const sec = c.cats[cat]
  if (sec && step < 5) {
    if (sec.fontSize != null) out.fontSize = sec.fontSize
    if (sec.border !== undefined) out.border = sec.border
    if (sec.background) out.background = sec.background
    if (sec.sound !== undefined && !(cat === 'gold' && c.goldSound === false)) out.sound = sec.sound
    if (sec.effect !== undefined) out.effect = sec.effect
    if (sec.icon === null) out.icon = null
  }
  return out
}

// What the style editor shows for a section: its Normal look, with the
// section's own colour and map icon, which the Normal label may not show.
export function sectionLook (cat: string, c: Parameters<typeof currencyFullLook>[2], drawn: StylePatch): StylePatch {
  const own = catColour(cat, c)
  return {
    ...drawn,
    text: [...own.rgb, 255],
    icon: c.cats[cat]?.icon === null ? null : { size: 1, color: own.color, shape: own.shape }
  }
}

// Faint's look: the category colour at 40% opacity, small text, no box, no
// sound.
export function faintLook (rgb: readonly number[]): StylePatch {
  return {
    fontSize: 20,
    text: [rgb[0], rgb[1], rgb[2], 100],
    border: [0, 0, 0, 0],
    background: [0, 0, 0, 0],
    icon: null,
    effect: null
  }
}

// The text colour the game draws for a section's items when a rule sets none
// (rarityText): its usual rarity, for previews (Legend, header strips,
// cards, piles), so they show what the game shows (text says the rarity, in
// every section).
const GAME_RARE: Rgb = [255, 255, 119]
// League items are mostly normal items (Chronicles, Ultimatums, keys...),
// white; Heist and Expedition ones rare.
const GAME_TEXT: Record<string, Rgb> = { uniques: [175, 96, 37], jewels: GAME_RARE, special: GAME_RARE, flasks: [136, 136, 255], league: [200, 200, 200] }
const RARITY_RGB: Record<string, Rgb> = { Normal: [200, 200, 200], Magic: [136, 136, 255], Rare: GAME_RARE, Unique: [175, 96, 37] }
const RARE_LEAGUE = new Set(['lgheist', 'lgexped', 'lgheistgear'])
// A row that names one rarity (a white-only flask, a unique piece) shows that one.
function gameTextOf (cat: string, conds?: readonly FilterCondition[] | null): Rgb {
  const r = conds?.find(x => x.key === 'Rarity' && (x.op === '' || x.op === '=' || x.op === '=='))
  if (r?.values.length === 1 && RARITY_RGB[r.values[0]]) return RARITY_RGB[r.values[0]]
  return RARE_LEAGUE.has(cat) ? GAME_RARE : GAME_TEXT[kindOf(cat)] ?? [200, 200, 200]
}
// Text says the rarity, in every section (idea 11): on Classic, a shown rule
// for a section with rarities (uniques, jewels, special gear, flasks, league
// items; tablets on either palette) sets no text colour, so the game draws
// the item's own rarity colour (white, magic blue, rare yellow, unique
// brown; currency in a league section its own tan) with no extra rules.
// Your own text colour wins.
const RARITY_KINDS = new Set<LootKind>(['uniques', 'jewels', 'special', 'flasks', 'league'])
// Whether a section's rule at this step leaves the text to the item's rarity.
export const rarityTextOn = (step: CStep, cat: string, cfg: Pick<CurrencySettings, 'cats'> & Partial<Pick<CurrencySettings, 'palette' | 'catMode'>>): boolean =>
  step >= 1 && step <= 4 && !cfg.cats[cat]?.text && (cat === TABLET_CAT || (classicOf(cat, cfg) && RARITY_KINDS.has(kindOf(cat))))

// The whole look of a pile, for the tab's previews. `row`: the item's own
// conditions (its rarity); `hidden`: a hidden item's look under Alt keeps the
// section's text, as the filter does.
export function currencyFullLook (step: CStep, cat: string, c: Pick<CurrencySettings, 'steps' | 'cats' | 'chaseLook' | 'mapLook'> & Partial<Pick<CurrencySettings, 'palette' | 'goldSound' | 'catMode'>>, row?: { conds?: readonly FilterCondition[] | null, hidden?: boolean, name?: string }): StylePatch {
  // A normal map wears its tier's map look (map-floor.ts MAP_BANDS).
  if (cat === NORMAL_MAP_CAT) {
    const t = Number(row?.conds?.find(x => x.key === 'MapTier')?.values[0] ?? 16)
    return { ...readStyle(currencyActions(2)), ...normalMapLook(t), sound: null, effect: null }
  }
  const look = { ...readStyle(currencyActions(step)), ...currencyLook(step, cat, c, row?.name) }
  if (!row?.hidden && rarityTextOn(step, cat, { cats: c.cats, palette: c.palette, catMode: c.catMode })) look.text = [...gameTextOf(cat, row?.conds), 255]
  return look
}

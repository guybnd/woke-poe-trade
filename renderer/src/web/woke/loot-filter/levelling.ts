// Levelling (milestone M5 of retiring NeverSink; Guy's picks, 2026-11-28,
// page /mnt/project-files/levelling-filter/design.html).
//
// Gate (pick A): the Loot tab's rules apply everywhere by default, not only
// at area level 68+. Hideouts are area level 1 (Guy 2026-11-29; 60 was
// wrong), where the levelling layer doesn't apply. Below maps a
// levelling layer then keeps what a leveller needs visible even when the
// price line would hide it (floors): supplies (pick B, with a per-item
// switch), uniques at least Normal (pick A), gems at Normal early (pick A).
//
// Settings live in the Loot tab's catMode (numbers and `lv:` keys), so the
// settings that load at startup don't grow (startup JS is at its budget).
import type { FilterCondition } from './parse'
import type { CStep, CurrencySettings } from './currency-settings'
import { isPoe2Loot } from './loot-game'

// The last area level below maps (T1 is 68).
export const LV_LAST = 67
// Hideouts (Kingsmarch, the Menagerie, the Keepers' one...) are area level 1
// (Guy 2026-11-29): the levelling layer starts above it, so a hideout follows
// the Loot prices and the strictness.
export const LV_FIRST = 2
// Where gate 1 starts: area level 60 (the Act 8 town, the Harbour Bridge).
export const HIDEOUT_LEVEL = 60
// PoE 2: waystones from area level 65, so levelling ends at 64; it has no
// act 8 gate (LevellingTab offers Everywhere and Maps only there).
export const LV_LAST2 = 64
export const lvLast = (): number => isPoe2Loot() ? LV_LAST2 : LV_LAST
const mapsFrom = (): number => lvLast() + 1

// Where the Loot tab's rules apply: 0 maps only (68+), 1 from the hideout
// (60+: also the Act 8 town and the Harbour Bridge), 2 everywhere (default).
export type LvGate = 0 | 1 | 2
export const LV_GATES: ReadonlyArray<{ value: LvGate, label: string, note: string }> = [
  { value: 2, label: 'Everywhere', note: 'From Act 1 to the endgame, hideouts too (area level 1, no levelling floor there).' },
  { value: 1, label: 'From act 8', note: 'Area level 60 and up: the Act 8 town and the Harbour Bridge, then maps.' },
  { value: 0, label: 'Maps only', note: 'Area level 68 and up. Below that, and in the hideout, NeverSink decides.' }
]

type Mode = Pick<CurrencySettings, 'catMode'>
const mode = (c: Mode) => c.catMode as Record<string, unknown>
const cond = (key: string, op: string, values: Array<string | number>): FilterCondition => ({ key, op, count: null, values: values.map(String) })

export function lvGate (c: Mode): LvGate {
  const v = mode(c).lvgate
  if (v === 1 && isPoe2Loot()) return 2
  return v === 0 || v === 1 || v === 2 ? v : 2
}
export function setLvGate (c: Mode, g: LvGate) {
  c.catMode = { ...c.catMode, lvgate: g as unknown as 'auto' }
}
// The levelling layer (pick "switch" A: one filter, a switch for anyone who
// wants a smaller file). On unless turned off.
export function lvOn (c: Mode): boolean {
  return mode(c).lvon !== 0
}
export function setLvOn (c: Mode, on: boolean) {
  c.catMode = { ...c.catMode, lvon: (on ? 1 : 0) as unknown as 'auto' }
}

// The area condition every Loot tab rule carries.
export function gateConds (c: Mode): FilterCondition[] {
  const g = lvGate(c)
  return g === 0 ? [cond('AreaLevel', '>=', [mapsFrom()])] : g === 1 ? [cond('AreaLevel', '>=', [HIDEOUT_LEVEL])] : []
}

// Where a levelling floor applies: below maps, where the Loot rules apply,
// up to area level `to`. Null when that's nowhere (maps only, the layer off,
// or `to` under the hideout with the gate at the hideout).
export function lvConds (c: Mode, to = lvLast()): FilterCondition[] | null {
  const g = lvGate(c)
  if (g === 0 || !lvOn(c)) return null
  if (g === 1 && to < HIDEOUT_LEVEL) return null
  return [cond('AreaLevel', '>=', [g === 1 ? HIDEOUT_LEVEL : LV_FIRST]), cond('AreaLevel', '<=', [to])]
}

// Currency a leveller needs whatever it's worth (pick B). `stack`: from this
// many in a pile, one step louder.
export interface LvCurrency { name: string, step: CStep, stack?: number }
export const LV_CURRENCY: readonly LvCurrency[] = [
  { name: 'Scroll of Wisdom', step: 2 },
  { name: 'Portal Scroll', step: 2 },
  { name: 'Orb of Transmutation', step: 2, stack: 3 },
  { name: 'Orb of Augmentation', step: 2, stack: 3 },
  { name: 'Orb of Alteration', step: 2, stack: 3 },
  { name: 'Orb of Chance', step: 2, stack: 3 },
  { name: 'Orb of Alchemy', step: 2, stack: 3 },
  { name: 'Chromatic Orb', step: 2, stack: 3 },
  { name: "Jeweller's Orb", step: 2, stack: 3 },
  { name: 'Orb of Fusing', step: 2, stack: 3 },
  { name: "Armourer's Scrap", step: 2, stack: 5 },
  { name: "Blacksmith's Whetstone", step: 2, stack: 5 },
  { name: "Glassblower's Bauble", step: 2 },
  { name: "Gemcutter's Prism", step: 2 },
  // Guy's pick A on the strictness test page (2026-12-02): they hid at Soft and Semi-strict while levelling.
  { name: 'Regal Orb', step: 2 },
  { name: 'Blessed Orb', step: 2 }
]
// PoE 2's: the crafting orbs and quality currency a leveller uses. Not the
// Scroll of Wisdom: it is common and cheap, so it goes by its price (Small),
// as Guy asked when it showed at Normal (2026-12-12). They show at least
// Small, not Normal: an Orb of Transmutation in Normal's tan label looked
// worth a Chaos Orb (Guy 2026-12-14: "trans/aug and under ex stuff should be
// small"). Their price still makes them louder, so one worth an Exalted Orb
// or more keeps its own step.
export const LV_CURRENCY2: readonly LvCurrency[] = [
  { name: 'Orb of Transmutation', step: 1 },
  { name: 'Orb of Augmentation', step: 1 },
  { name: 'Orb of Alchemy', step: 1 },
  { name: 'Regal Orb', step: 1 },
  { name: "Artificer's Orb", step: 1 },
  { name: "Lesser Jeweller's Orb", step: 1 },
  { name: "Armourer's Scrap", step: 1 },
  { name: "Blacksmith's Whetstone", step: 1 },
  { name: "Arcanist's Etcher", step: 1 },
  { name: "Glassblower's Bauble", step: 1 },
  { name: "Gemcutter's Prism", step: 1 }
]
// The levelling floor's step: Normal in PoE 1, Small in PoE 2 (above).
export const lvStep = (): CStep => isPoe2Loot() ? 1 : 2
export const lvCurrencyList = (): readonly LvCurrency[] => isPoe2Loot() ? LV_CURRENCY2 : LV_CURRENCY
// The lowest essence tiers, by name (PoE 2's lowest is Lesser).
const LV_ESSENCE1 = /^(Whispering|Muttering|Weeping|Wailing) Essence of /
const LV_ESSENCE2 = /^Lesser Essence of /
export const lvEssenceTest = (name: string): boolean => (isPoe2Loot() ? LV_ESSENCE2 : LV_ESSENCE1).test(name)
// PoE 2's soul cores and runes: a leveller sockets them into gear, so they
// get the same levelling floor as the crafting orbs above (Guy 2026-12-12:
// a rune showed quieter than the orbs). Each can still be taken off with Alt+F.
const LV_SOCKET2 = /Soul Core|\bRune\b/
export const lvSocketTest = (name: string): boolean => isPoe2Loot() && LV_SOCKET2.test(name)
const BY_NAME1 = new Map(LV_CURRENCY.map(x => [x.name, x]))
const BY_NAME2 = new Map(LV_CURRENCY2.map(x => [x.name, x]))
const byName = () => isPoe2Loot() ? BY_NAME2 : BY_NAME1

// An item's own switch (Alt+F and the Levelling page): `lv:<name>` 1 adds
// it at Normal, 0 takes it off; unset follows the list.
export function lvCurrencyOf (c: Mode, name: string): LvCurrency | null {
  const own = mode(c)[`lv:${name}`]
  if (own === 0) return null
  const listed = byName().get(name) ?? ((lvEssenceTest(name) && lvEssences(c)) || (lvSocketTest(name) && lvSockets(c)) ? { name, step: lvStep() } : null)
  if (listed) return listed
  return own === 1 ? { name, step: lvStep() } : null
}
// The low essences as one switch (`lvess` 0 turns them off).
export function lvEssences (c: Mode): boolean {
  return mode(c).lvess !== 0
}
export function setLvEssences (c: Mode, on: boolean) {
  const next = { ...mode(c) }
  if (on) delete next.lvess
  else next.lvess = 0
  c.catMode = next as CurrencySettings['catMode']
}
// PoE 2's soul cores and runes as one switch (`lvsock` 0 turns them off;
// bug hunt 13 Dec, pick A). The Levelling page had no row for them, so one
// taken off on its Alt+F card could only come back from that card. Flipping
// the switch drops every soul core's and rune's own `lv:` key, so the switch
// alone decides them all again.
export function lvSockets (c: Mode): boolean {
  return mode(c).lvsock !== 0
}
export function setLvSockets (c: Mode, on: boolean) {
  const next = Object.fromEntries(Object.entries(mode(c)).filter(([k]) => !(k.startsWith('lv:') && lvSocketTest(k.slice(3)))))
  if (on) delete next.lvsock
  else next.lvsock = 0
  c.catMode = next as CurrencySettings['catMode']
}
// Whether the list has an item on with no `lv:` key of its own. The low
// essences, soul cores and runes only while their switch is on: with it off,
// adding one by hand must write `lv:<name>` 1 (lvCurrencyOf reads the same).
export function isLvDefault (name: string, c: Mode): boolean {
  return byName().has(name) || (lvEssenceTest(name) && lvEssences(c)) || (lvSocketTest(name) && lvSockets(c))
}
export function setLvCurrency (c: Mode, name: string, on: boolean) {
  const key = `lv:${name}`
  const next = Object.fromEntries(Object.entries(mode(c)).filter(([k]) => k !== key))
  if (on !== isLvDefault(name, c)) next[key] = on ? 1 : 0
  c.catMode = next as CurrencySettings['catMode']
}
// Items added by hand that the list doesn't name.
export function lvAdded (c: Mode): string[] {
  return Object.entries(mode(c)).filter(([k, v]) => k.startsWith('lv:') && v === 1).map(([k]) => k.slice(3)).sort()
}

// Gems (pick A): every gem at least Normal before Act 4 (the town vendors
// sell most gems from then on), and gems with quality at least Small until
// maps. Your build's gems are the Build tab's, louder, on top.
export const LV_GEMS_UNTIL = 33
// Uniques (pick A): at least Normal below maps; prices make them louder.
export const LV_UNIQUE_STEP: CStep = 2

// Gear while levelling (milestone M5, Guy's picks 2026-11-28 on the
// levelling design page): links, movement speed boots, weapons by base,
// rares, jewellery, and a build template that picks weapon types and armour
// defences ("templates for class archetypes for basetype filterings").
//
// Every rule carries the levelling layer's area conditions (lvConds), so it
// goes quiet at area 68 by itself. The filter can't read DPS or an item's
// age, only its base's drop level, so "recent" means a base that starts
// dropping within a few levels of the area, written per band of area levels.
import { tuning } from './tuning'
import type { FilterAction, FilterBlock, FilterCondition } from './parse'
import type { CStep, CurrencySettings } from './currency-settings'
import { CSTEP_NAMES } from './currency-settings'
import { archetypeClasses } from './presets'
import type { Presets } from './presets'
import { gameWeaponClasses } from './build-rules'
import { isPoe2Loot } from './loot-game'
import { allGearBases, baseInfo } from './gear-bases'
import { lvConds, lvGate, lvLast } from './levelling'
import { baseRankTable } from './base-ranks'
import { LEVEL_NAMES } from './strictness'

export const LV_GEAR_TYPE = 'woke->levelling'

type Mode = Pick<CurrencySettings, 'catMode'>
const mode = (c: Mode) => c.catMode as Record<string, unknown>
const cond = (key: string, op: string, values: Array<string | number>): FilterCondition => ({ key, op, count: null, values: values.map(String) })
const a = (key: string, ...args: Array<string | number>): FilterAction => ({ key, args: args.map(String) })

// ---- the template ----

// Armour defences as bits: armour, evasion, energy shield.
export const DEF_AR = 1
export const DEF_EV = 2
export const DEF_ES = 4
export const DEF_ALL = 7
export const DEFENCE_CHIPS: ReadonlyArray<{ bit: number, label: string, short: string }> = [
  { bit: DEF_AR, label: 'Armour', short: 'AR' },
  { bit: DEF_EV, label: 'Evasion', short: 'EV' },
  { bit: DEF_ES, label: 'Energy shield', short: 'ES' }
]
// Each build type's defences (what its main attribute wears).
const ARCHETYPE_DEF: Record<string, number> = { caster: DEF_ES, melee: DEF_AR, bow: DEF_EV, minion: DEF_ES }

const defBits = (d: string | null): number => d == null ? 0 : d === 'All' ? DEF_ALL : (d.includes('AR') ? DEF_AR : 0) | (d.includes('EV') ? DEF_EV : 0) | (d.includes('ES') ? DEF_ES : 0)

// The defences the build's own armour wears (PoB), or null without any.
function buildDefences (rareBases: readonly string[]): number | null {
  let bits = 0
  for (const b of rareBases) bits |= defBits(baseInfo(b).defence)
  return bits || null
}

// The defences kept: your pick (`lvdef`), else the build type's, else every one.
export function lvDefences (c: Mode, weapons: Presets['weapons'], rareBases: readonly string[] = []): number {
  const own = mode(c).lvdef
  if (typeof own === 'number' && own >= 1 && own <= DEF_ALL) return own
  if (weapons.archetype === 'auto') return buildDefences(rareBases) ?? DEF_ALL
  return ARCHETYPE_DEF[weapons.archetype] ?? DEF_ALL
}
export function setLvDefences (c: Mode, bits: number) {
  c.catMode = { ...c.catMode, lvdef: Math.max(1, Math.min(DEF_ALL, bits)) as unknown as 'auto' }
}
// A new build type starts from its own defences.
export function clearLvDefences (c: Mode) {
  c.catMode = Object.fromEntries(Object.entries(mode(c)).filter(([k]) => k !== 'lvdef')) as CurrencySettings['catMode']
}

const ONE_HANDED = ['Claws', 'Daggers', 'Rune Daggers', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Thrusting One Hand Swords', 'Sceptres', 'Wands']
const ONE_HANDED2 = ['Daggers', 'Flails', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Sceptres', 'Spears', 'Wands']
// This game's one-handed weapon classes (a shield goes with them).
export const oneHandedClasses = (): string[] => isPoe2Loot() ? ONE_HANDED2 : ONE_HANDED
// Off-hands while levelling (Guy 2026-12-12: "we should also be able to set
// offhands"): one chip per kind, kept by your weapons unless picked by hand.
// PoE 1: shields with a one-hander, quivers with a bow. PoE 2: shields and
// bucklers with a one-handed melee weapon or sceptre, a focus with a wand or
// sceptre, quivers with a bow (crossbows take none).
export interface OffHandKind { key: string, label: string, classes: string[], with: string[] }
const OFF_HANDS1: OffHandKind[] = [
  { key: 'Shields', label: 'Shields', classes: ['Shields'], with: ONE_HANDED },
  { key: 'Quivers', label: 'Quivers', classes: ['Quivers'], with: ['Bows'] }
]
const MELEE_ONE_HAND2 = ['Daggers', 'Flails', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Sceptres', 'Spears']
const OFF_HANDS2: OffHandKind[] = [
  { key: 'Shields', label: 'Shields', classes: ['Tower Shields', 'Crest Shields', 'Targes'], with: MELEE_ONE_HAND2 },
  { key: 'Bucklers', label: 'Bucklers', classes: ['Bucklers'], with: MELEE_ONE_HAND2 },
  { key: 'Foci', label: 'Foci', classes: ['Foci'], with: ['Wands', 'Sceptres'] },
  { key: 'Quivers', label: 'Quivers', classes: ['Quivers'], with: ['Bows'] }
]
export const offHandKinds = (): OffHandKind[] => isPoe2Loot() ? OFF_HANDS2 : OFF_HANDS1

export interface LvTemplate {
  // Weapon classes kept; null keeps every one (Auto with no PoB weapons).
  weapons: string[] | null
  defences: number
  // Off-hand kinds kept (offHandKinds keys).
  offHands: string[]
  // Whether they were picked by hand rather than by the weapons.
  offHandsPicked: boolean
}
export function lvTemplate (c: Mode, weapons: Presets['weapons'], build: { weaponClasses: string[], rareBases: string[] } | null): LvTemplate {
  const kept = archetypeClasses({ weapons } as Presets, build?.weaponClasses ?? null)
  const list = kept ?? gameWeaponClasses()
  const kinds = offHandKinds()
  const picked = weapons.offHands?.filter(k => kinds.some(x => x.key === k))
  return {
    weapons: kept,
    defences: lvDefences(c, weapons, build?.rareBases ?? []),
    offHands: picked ?? kinds.filter(k => list.some(w => k.with.includes(w))).map(k => k.key),
    offHandsPicked: picked != null
  }
}
// An off-hand chip clicked: the kept kinds with `key` flipped, picked by hand.
export function toggleOffHand (c: Mode, weapons: Presets['weapons'], build: { weaponClasses: string[], rareBases: string[] } | null, key: string): Presets['weapons'] {
  const now = lvTemplate(c, weapons, build).offHands
  const next = now.includes(key) ? now.filter(k => k !== key) : [...now, key]
  return { ...weapons, offHands: offHandKinds().map(k => k.key).filter(k => next.includes(k)) }
}
// Back to following the weapons.
export function followOffHands (weapons: Presets['weapons']): Presets['weapons'] {
  const rest = { ...weapons }
  delete rest.offHands
  return rest
}

// ---- looks ----

const RARITY_RGB: Record<string, [number, number, number]> = { Normal: [200, 200, 200], Magic: [136, 136, 255], Rare: [255, 255, 119] }
const BOOTS_RGB: [number, number, number] = [0, 255, 200]

// Gear keeps its rarity's text colour; the step sets size, edge and sound.
export function gearActions (step: CStep, rgb: readonly number[]): FilterAction[] {
  const t = [rgb[0], rgb[1], rgb[2], 255]
  const dim = [Math.round(rgb[0] * 0.45), Math.round(rgb[1] * 0.45), Math.round(rgb[2] * 0.45), 255]
  switch (step) {
    case 0: return []
    case 1: return [a('SetFontSize', 30), a('SetTextColor', ...t), a('SetBorderColor', ...dim), a('SetBackgroundColor', 0, 0, 0, 190)]
    case 2: return [a('SetFontSize', 35), a('SetTextColor', ...t), a('SetBorderColor', ...t), a('SetBackgroundColor', 20, 20, 20, 230)]
    case 3: return [a('SetFontSize', 40), a('SetTextColor', ...t), a('SetBorderColor', ...t), a('SetBackgroundColor', 40, 40, 40, 245), a('PlayAlertSound', 2, 200), a('MinimapIcon', 2, 'White', 'Hexagon')]
    default: return [a('SetFontSize', 44), a('SetTextColor', 0, 0, 0, 255), a('SetBorderColor', ...t), a('SetBackgroundColor', 255, 255, 255, 255), a('PlayAlertSound', 1, 300), a('PlayEffect', 'White', 'Temp'), a('MinimapIcon', 1, 'White', 'Hexagon')]
  }
}

function gearBlock (step: CStep, conds: FilterCondition[], note: string, rgb: readonly number[], actions?: FilterAction[]): FilterBlock {
  return {
    kind: 'block',
    index: -1,
    line: 1,
    visibility: step === 0 ? 'Hide' : 'Show',
    disabled: false,
    comment: `$type->${LV_GEAR_TYPE} $tier->s${step} woke: levelling, ${CSTEP_NAMES[step].toLowerCase()}: ${note}`,
    type: LV_GEAR_TYPE,
    tier: `s${step}`,
    conditions: conds,
    actions: actions ?? gearActions(step, rgb),
    continue: false,
    section: '[[0050]] Levelling (woke)',
    subsection: '',
    raw: [],
    dirty: true,
    added: true
  } as FilterBlock
}

// ---- the rules ----

// The last area level of each act (an act's own areas end there).
export const ACT_END = { 1: 13, 2: 23, 3: 33, 4: 40, 5: 45, 6: 55 } as const
// PoE 2 (data/poe2/areas.json): acts 1 to 4, then the interludes to 64.
export const ACT_END2 = { 1: 15, 2: 32, 3: 45, 4: 53, 5: 60, 6: 64 } as const
const actEnd = () => isPoe2Loot() ? ACT_END2 : ACT_END
// A white or blue weapon is new when its base starts dropping within this
// many levels of the area; a rare when within RARE_RECENT.
export const WEAPON_RECENT = 5
export const RARE_RECENT = 10
const BAND = 5
export const MS_EARLY = ["Runner's", "Sprinter's"]
export const MS_LATE = ["Stallion's", "Gazelle's", "Cheetah's", "Hellion's"]
const ARMOUR = ['Helmets', 'Body Armours', 'Gloves', 'Boots', 'Shields']
// PoE 2's shields are four classes (filter-names.json), and a focus is a
// caster's off-hand: all follow the off-hand chips (offHandKinds).
const ARMOUR2 = ['Helmets', 'Body Armours', 'Gloves', 'Boots', 'Bucklers', 'Crest Shields', 'Targes', 'Tower Shields', 'Foci']
const JEWELLERY = ['Amulets', 'Rings', 'Belts']
export const LV_JEWELLERY_BASES = [
  'Ruby Ring', 'Sapphire Ring', 'Topaz Ring', 'Two-Stone Ring',
  'Leather Belt', 'Heavy Belt',
  'Amber Amulet', 'Jade Amulet', 'Lapis Amulet', 'Onyx Amulet'
]
// PoE 2's: the resistance rings, attribute and life or mana amulets, Solar's
// spirit, and the life or armour belts. Act 6 in PoE 2 is the interlude end
// (ACT_END2), so this runs to the last campaign area.
export const LV_JEWELLERY_BASES2 = [
  'Ruby Ring', 'Sapphire Ring', 'Topaz Ring', 'Amethyst Ring', 'Prismatic Ring',
  'Heavy Belt', 'Plate Belt',
  'Amber Amulet', 'Jade Amulet', 'Lapis Amulet', 'Crimson Amulet', 'Azure Amulet', 'Stellar Amulet', 'Solar Amulet'
]

// Area bands from `from` to `to`, BAND levels each: [lo, hi].
function bands (from: number, to: number): Array<[number, number]> {
  const out: Array<[number, number]> = []
  for (let lo = from; lo <= to; lo += BAND) out.push([lo, Math.min(to, lo + BAND - 1)])
  return out
}

// Armour bases that wear none of the kept defences.
function offDefenceBases (bits: number, armour: readonly string[]): string[] {
  if ((bits & DEF_ALL) === DEF_ALL) return []
  return allGearBases().filter(n => {
    const i = baseInfo(n)
    if (!i.cls || !armour.includes(i.cls)) return false
    if (i.defence == null) return false
    return (defBits(i.defence) & bits) === 0
  })
}

// Flask sizes in drop order, with the level they start dropping (RePoE).
const LIFE_SIZES: ReadonlyArray<readonly [string, number]> = [['Small', 1], ['Medium', 3], ['Large', 6], ['Greater', 12], ['Grand', 18], ['Giant', 24], ['Colossal', 30], ['Sacred', 36], ['Hallowed', 42], ['Sanctified', 50], ['Divine', 60], ['Eternal', 65]]
const HYBRID_SIZES: ReadonlyArray<readonly [string, number]> = [['Small', 10], ['Medium', 20], ['Large', 30], ['Colossal', 40], ['Sacred', 50], ['Hallowed', 60]]
const sized = (list: ReadonlyArray<readonly [string, number]>, kind: string) => list.map(([z, d]) => [`${z} ${kind} Flask`, d] as const)
export const LV_FLASK_SIZES: ReadonlyArray<{ cls: string, sizes: ReadonlyArray<readonly [string, number]> }> = [
  { cls: 'Life Flasks', sizes: sized(LIFE_SIZES, 'Life') },
  { cls: 'Mana Flasks', sizes: sized(LIFE_SIZES, 'Mana') },
  { cls: 'Hybrid Flasks', sizes: sized(HYBRID_SIZES, 'Hybrid') }
]
// PoE 2's sizes and drop levels (the game's BaseItemTypes, base-drops.json;
// a test checks them against it). No hybrid flasks.
const LIFE_SIZES2: ReadonlyArray<readonly [string, number]> = [['Lesser', 1], ['Medium', 4], ['Greater', 10], ['Grand', 16], ['Giant', 23], ['Colossal', 30], ['Gargantuan', 40], ['Transcendent', 50], ['Ultimate', 60]]
export const LV_FLASK_SIZES2: ReadonlyArray<{ cls: string, sizes: ReadonlyArray<readonly [string, number]> }> = [
  { cls: 'Life Flasks', sizes: sized(LIFE_SIZES2, 'Life') },
  { cls: 'Mana Flasks', sizes: sized(LIFE_SIZES2, 'Mana') }
]

// Flasks (pick B): a life, mana or hybrid size shows while it is one of the
// two newest that drop in the area, the newest louder with a sound in the
// levels it is new; older sizes without quality hide. Every utility flask
// until maps, Quicksilver louder.
// A levelling flask's map icon is a small grey raindrop, the flasks' shape
// kept quiet, and no drop sound (Guy's picks B and B, 2026-12-14: the gear's
// white hexagon was loud and read as gear).
export const LV_FLASK_ICON = ['2', 'Grey', 'Raindrop']
export function flaskLvActions (step: CStep, rgb: readonly number[]): FilterAction[] {
  return gearActions(step, rgb).filter(x => x.key !== 'PlayAlertSound').map(x => x.key === 'MinimapIcon' ? { ...x, args: [...LV_FLASK_ICON] } : x)
}

function flaskBlocks (cfg: CurrencySettings, push: (conds: FilterCondition[] | null, step: CStep, note: string, rgb: readonly number[], actions?: FilterAction[]) => void, from: (lo: number, hi?: number) => FilterCondition[] | null) {
  const plain = cond('Rarity', '', ['Normal', 'Magic'])
  const rgbOf = (r: string) => RARITY_RGB[r]
  // The last levelling area: 67 in PoE 1, 64 in PoE 2 (waystones from 65).
  const last = lvLast()
  const poe2 = isPoe2Loot()
  for (const { cls, sizes } of poe2 ? LV_FLASK_SIZES2 : LV_FLASK_SIZES) {
    sizes.forEach(([base, drop], i) => {
      const next = sizes[i + 1]?.[1] ?? last + 1
      const after = sizes[i + 2]?.[1] ?? last + 1
      for (const r of ['Normal', 'Magic']) {
        const one = [cond('Rarity', '', [r]), cond('Class', '==', [cls]), cond('BaseType', '==', [base])]
        const isNew = from(drop, Math.min(last, next - 1))
        push(isNew && [...isNew, ...one], 3, `${base}, the newest size`, rgbOf(r), flaskLvActions(3, rgbOf(r)))
        const second = next <= last ? from(next, Math.min(last, after - 1)) : null
        push(second && [...second, ...one], 2, `${base}, one of the two newest sizes`, rgbOf(r))
      }
      const old = after <= last ? from(after) : null
      push(old && [...old, plain, cond('Class', '==', [cls]), cond('BaseType', '==', [base]), cond('Quality', '<', [1])], 0, `${base} once two newer sizes drop`, RARITY_RGB.Normal)
    })
  }
  // PoE 2 has no utility flasks or tinctures (charms have their own section).
  const lv = poe2 ? null : lvConds(cfg)
  for (const r of ['Normal', 'Magic']) {
    push(lv && [...lv, cond('Rarity', '', [r]), cond('Class', '==', ['Utility Flasks']), cond('BaseType', '==', ['Quicksilver Flask'])], 3, 'Quicksilver Flasks', rgbOf(r), flaskLvActions(3, rgbOf(r)))
    push(lv && [...lv, cond('Rarity', '', [r]), cond('Class', '==', ['Utility Flasks'])], 2, 'utility flasks', rgbOf(r))
    push(lv && [...lv, cond('Rarity', '', [r]), cond('Class', '==', ['Tinctures'])], 2, 'tinctures', rgbOf(r))
  }
}

// Rules for gear below maps, highest first; empty when the layer is off.
// The strictest level each levelling gear step still shows at (Guy's chart
// comments on the strictness test, 2026-12-02: "what does a player who wants
// to see less junk do during the campaign"): Small (old and big rares,
// off-build pieces, small R-G-B) through Regular, Normal (recent rares,
// weapons and armour on a new base, jewellery, 3-links) through Semi-strict,
// Decent (4-links, movement speed boots) through Strict, 5- and 6-links always.
export const LV_STEP_UNTIL: Readonly<Record<number, number>> = { 1: 1, 2: 2, 3: 3, 4: 6, 5: 6 }

export function levellingGearBlocks (cfg: CurrencySettings, weapons: Presets['weapons'], build: { weaponClasses: string[], rareBases: string[] } | null, level: number | null = null): FilterBlock[] {
  const lv = lvConds(cfg)
  if (!lv) return []
  // What differs by game: where levelling ends, the acts, weapon and armour
  // classes, flask sizes, base ranks and useful jewellery. PoE 2 has no links
  // or socket colours, so those rules are PoE 1's only. Movement speed mods
  // have the same names in both games (mod-tiers.json).
  const poe1 = !isPoe2Loot()
  const L = lvLast()
  const A = actEnd()
  const g = { weapons: gameWeaponClasses(), armour: poe1 ? ARMOUR : ARMOUR2 }
  const until = (to: number) => lvConds(cfg, to)
  // From area `lo` to `hi`, inside the layer's own area.
  const from = (lo: number, hi = L): FilterCondition[] | null => {
    const c = until(hi)
    if (!c) return null
    const ge = c.find(x => x.key === 'AreaLevel' && x.op === '>=')
    const start = Math.max(lo, ge ? Number(ge.values[0]) : 1)
    if (start > hi) return null
    const rest = c.filter(x => x !== ge)
    return start > 1 ? [cond('AreaLevel', '>=', [start]), ...rest] : rest
  }
  const t = lvTemplate(cfg, weapons, build)
  const out: FilterBlock[] = []
  const put = (conds: FilterCondition[] | null, step: CStep, note: string, rgb: readonly number[], actions?: FilterAction[]) => {
    // A tuning whose Soft shows everything: what levelling hides shows Small.
    if (conds && step === 0 && level === 0 && tuning().softShowsAll) out.push(gearBlock(1, conds, `${note} (shown at Soft)`, rgb))
    else if (conds) out.push(gearBlock(step, conds, note, rgb, actions))
  }
  // Gear past its step's level hides (flasks keep their steps), but not
  // exotic or enshrouded bases or influenced items: the rules below judge those.
  // Worked out only when something hides: before the item data loads,
  // reading every base would leave baseInfo remembering them as unknown.
  let spared: string[] | null = null
  const spareConds = (conds: FilterCondition[]): FilterCondition[] => {
    if (!spared) {
      const special = baseRankTable()
      // Enshrouded bases (special-gear.ts's list), PoE 1's.
      const all = [...special.x1, ...special.x2, ...(poe1 ? ['Enshrouded Body Armour', 'Enshrouded Boots', 'Enshrouded Gloves', 'Enshrouded Helmet', 'Enshrouded Quiver', 'Enshrouded Shield'] : [])]
      // `BaseType !=` is a substring test: a name inside other bases' names
      // ("Ring") would spare every ring, so it's left out.
      const plainBases = allGearBases()
      spared = all.filter(n => !plainBases.some(b => b !== n && b.includes(n)))
    }
    // Only the names this block could take (its classes, bases that drop by
    // its last area level): the list goes on every hidden block.
    const classes = conds.find(x => x.key === 'Class')?.values
    const upTo = Number(conds.find(x => x.key === 'AreaLevel' && x.op === '<=')?.values[0] ?? L)
    const names = spared.filter(n => {
      const i = baseInfo(n)
      return (!classes || (i.cls != null && classes.includes(i.cls))) && (i.dropLevel ?? 0) <= upTo
    })
    // Fractured, synthesised and mirrored items and influenced ones: the
    // rules below judge them. PoE 2 has only mirrored of those.
    const kept = names.length ? [cond('BaseType', '!=', names)] : []
    if (!poe1) return [...kept, cond('Mirrored', '', ['False'])]
    return [...kept, cond('HasInfluence', '', ['None']), cond('FracturedItem', '', ['False']), cond('SynthesisedItem', '', ['False']), cond('Mirrored', '', ['False'])]
  }
  // `myRare`: a rare of your build, kept at least through the tuning's lvMyRaresUntil.
  const push = (conds: FilterCondition[] | null, step: CStep, note: string, rgb: readonly number[], actions?: FilterAction[], myRare = false) => {
    const until = Math.max(tuning().lvStepUntil[step] ?? 6, myRare ? tuning().lvMyRaresUntil : -1)
    if (step > 0 && level != null && level > until) put(conds && [...conds, ...spareConds(conds)], 0, `${note} (hidden past ${LEVEL_NAMES[Math.min(6, until)]})`, rgb)
    else put(conds, step, note, rgb, actions)
  }
  const byRarity = (conds: FilterCondition[] | null, rarities: string[], step: CStep, note: string, extra: FilterCondition[]) => {
    for (const r of rarities) push(conds && [...conds, cond('Rarity', '', [r]), ...extra], step, note, RARITY_RGB[r])
  }
  const gear = ['Normal', 'Magic', 'Rare']
  const plain = ['Normal', 'Magic']

  flaskBlocks(cfg, put, from)

  // Links: 5- and 6-links always, 4-links until maps, 3-links until Act 3.
  // Your build's colours are louder on the Build tab.
  if (poe1) byRarity(lv, gear, 4, '5-links and 6-links', [cond('LinkedSockets', '>=', [5])])
  {
    // Movement speed boots (pick A): 10 to 15% until Act 5, 20%+ until maps.
    const boots = (to: number, mods: string[], note: string) => {
      const c = until(to)
      for (const r of ['Magic', 'Rare']) {
        push(c && [...c, cond('Rarity', '', [r]), cond('Class', '==', ['Boots']), cond('HasExplicitMod', '', mods)], 3, note, BOOTS_RGB,
          [...gearActions(3, RARITY_RGB[r]).filter(x => x.key !== 'SetBorderColor' && x.key !== 'MinimapIcon'), a('SetBorderColor', ...BOOTS_RGB, 255), a('PlayEffect', 'Cyan', 'Temp'), a('MinimapIcon', 1, 'Cyan', 'Hexagon')])
      }
    }
    boots(A[5], MS_EARLY, 'boots with 10 to 15% movement speed')
    boots(L, MS_LATE, 'boots with 20% movement speed or more')
  }
  if (poe1) {
    byRarity(lv, gear, 3, '4-links', [cond('LinkedSockets', '>=', [4])])
    byRarity(until(A[3]), gear, 2, '3-links', [cond('LinkedSockets', '>=', [3])])
    // R-G-B for a Chromatic Orb at the vendor, small items only, until Act 3;
    // later the Loot tab's Recipes decide.
    for (const size of [[cond('Width', '<=', [2]), cond('Height', '<=', [2])], [cond('Width', '<=', [1]), cond('Height', '<=', [3])]]) {
      byRarity(until(A[3]), plain, 1, 'small R-G-B items for a Chromatic Orb', [cond('SocketGroup', '', ['RGB']), ...size])
    }
  }

  const weaponsOf = t.weapons
  const others = weaponsOf ? g.weapons.filter(w => !weaponsOf.includes(w)) : []
  const mine = weaponsOf ?? g.weapons
  // Off-hands you don't use (other builds'), and whether quivers are yours.
  const offHands = offHandKinds().filter(k => !t.offHands.includes(k.key)).flatMap(k => k.classes)
  const quivers = t.offHands.includes('Quivers')
  // The game's base table (gear-bases.ts) says each base's defences.
  const offBases = offDefenceBases(t.defences, g.armour)

  // Rares: jewellery and boots always, other gear of your template.
  push(lv && [...lv, cond('Rarity', '', ['Rare']), cond('Class', '==', [...JEWELLERY, 'Boots', ...(quivers ? ['Quivers'] : [])])], 2, 'rare boots and jewellery', RARITY_RGB.Rare, undefined, true)
  // Other builds' weapons and off-hands, dimmed.
  const notMine = [...others, ...offHands]
  if (notMine.length) push(lv && [...lv, cond('Rarity', '', ['Rare']), cond('Class', '==', notMine)], 1, 'rares for other builds', RARITY_RGB.Rare)
  // Armour in other defences, dimmed after Act 3.
  if (offBases.length) push(from(A[3] + 1) && [...from(A[3] + 1)!, cond('Rarity', '', ['Rare']), cond('BaseType', '==', offBases)], 1, 'rare armour in other defences', RARITY_RGB.Rare)
  const rareGear = [...g.armour.filter(c => c !== 'Boots' && !offHands.includes(c)), ...mine]
  const big = [cond('Width', '>=', [2]), cond('Height', '>=', [3])]
  // Big rares (2x3 and up) one step quieter than small ones.
  push(lv && [...lv, cond('Rarity', '', ['Rare']), cond('Class', '==', rareGear), ...big], 1, 'big rares', RARITY_RGB.Rare, undefined, true)
  push(until(A[3]) && [...until(A[3])!, cond('Rarity', '', ['Rare']), cond('Class', '==', rareGear)], 2, 'every rare until Act 3', RARITY_RGB.Rare, undefined, true)
  for (const [lo, hi] of bands(A[3] + 1, L)) {
    const c = from(lo, hi)
    push(c && [...c, cond('Rarity', '', ['Rare']), cond('Class', '==', rareGear), cond('DropLevel', '>=', [lo - RARE_RECENT])], 2, `rares on a recent base (area ${lo} to ${hi})`, RARITY_RGB.Rare, undefined, true)
  }
  push(lv && [...lv, cond('Rarity', '', ['Rare']), cond('Class', '==', rareGear)], 1, 'rares on an older base', RARITY_RGB.Rare, undefined, true)

  // White and blue weapons of your type on a new base; other types hidden.
  for (const [lo, hi] of bands(1, L)) {
    const c = from(lo, hi)
    byRarity(c, plain, 2, `your weapons on a new base (area ${lo} to ${hi})`, [cond('Class', '==', mine), cond('DropLevel', '>=', [Math.max(1, lo - WEAPON_RECENT)])])
  }
  // Exotic bases (base ranks x1, x2) never hide here: the rules below
  // (NeverSink's or our skeleton's) show them.
  const ranks = baseRankTable()
  const exotic = [...ranks.x1, ...ranks.x2]
  const notExotic = exotic.length ? [cond('BaseType', '!=', exotic)] : []
  const offPlain = offBases.filter(b => !exotic.includes(b))
  if (notMine.length) push(lv && [...lv, cond('Rarity', '', plain), cond('Class', '==', notMine), ...notExotic], 0, 'white and blue gear for other builds', RARITY_RGB.Normal)
  if (offPlain.length) push(from(A[1] + 1) && [...from(A[1] + 1)!, cond('Rarity', '', plain), cond('BaseType', '==', offPlain)], 0, 'white and blue armour in other defences', RARITY_RGB.Normal)
  // Your armour (and quivers for bows): every white and blue piece in Act 1,
  // then on a new base. NeverSink's levelling rules are off (retireNeverSink),
  // so what nothing here shows is hidden by its last layer.
  const myArmour = [...g.armour.filter(c => !offHands.includes(c)), ...(quivers ? ['Quivers'] : [])]
  byRarity(until(A[1]), plain, 1, 'your armour in Act 1', [cond('Class', '==', myArmour)])
  for (const [lo, hi] of bands(A[1] + 1, L)) {
    byRarity(from(lo, hi), plain, 1, `your armour on a new base (area ${lo} to ${hi})`, [cond('Class', '==', myArmour), cond('DropLevel', '>=', [lo - WEAPON_RECENT])])
  }

  // Jewellery (pick A): every white and blue piece until Act 2, the useful
  // bases until Act 6.
  byRarity(until(A[2]), plain, 2, 'jewellery until Act 2', [cond('Class', '==', JEWELLERY)])
  byRarity(until(A[6]), plain, 2, 'useful jewellery bases until Act 6', [cond('Class', '==', JEWELLERY), cond('BaseType', '==', poe1 ? LV_JEWELLERY_BASES : LV_JEWELLERY_BASES2)])
  return out
}

// Quest-like items (pick A): one green look everywhere, with the minimap's
// moon, which no other class uses. Quest items themselves are the game's.
export const QUESTLIKE_CLASSES = ['Heist Targets', 'Labyrinth Items', 'Labyrinth Trinkets', 'Incursion Items']
const QUEST_RGB = [74, 230, 58]
export function questlikeBlocks (): FilterBlock[] {
  return [gearBlock(4, [cond('Class', '==', QUESTLIKE_CLASSES)], 'quest-like items', QUEST_RGB, [
    a('SetFontSize', 45), a('SetTextColor', ...QUEST_RGB, 255), a('SetBorderColor', ...QUEST_RGB, 255), a('SetBackgroundColor', 20, 20, 0, 255),
    a('PlayAlertSound', 3, 300), a('PlayEffect', 'Green'), a('MinimapIcon', 0, 'Green', 'Moon')
  ])]
}

// NeverSink's own levelling sections, which the rules above replace (M5,
// milestone 707). Its last layers (hide every known item, show the unknown)
// stay. With the Loot rules from the hideout, they keep acts 1 to 8.
const NS_LEVELLING = new Set(['Hide outdated leveling flasks', 'Leveling - Utility Flasks and Tinctures', 'Leveling - Life, Mana, Hybrid', 'Leveling - Rules', 'Leveling - Useful magic and normal items'])
const NS_LAST_LAYERS = /^(Hide All known|Show All unknown)/i
export function retireNeverSinkLevelling (doc: { blocks: FilterBlock[] }, cfg: CurrencySettings): number {
  if (!lvConds(cfg)) return 0
  const fromHideout = lvGate(cfg) === 1
  let n = 0
  for (const b of doc.blocks) {
    if (b.added || b.disabled || !NS_LEVELLING.has(b.section.replace(/^\[\[\d+\]\]\s*/, '')) || NS_LAST_LAYERS.test(b.subsection)) continue
    if (fromHideout) b.conditions = [...b.conditions, cond('AreaLevel', '<', [60])]
    else b.disabled = true
    b.dirty = true
    n++
  }
  return n
}

// PoE 2's item tooltip text, from the PoE 2 wiki pack (assets/data/poe2/wiki.ts):
// a unique's base, mods and flavour text, a gem's tags and description, a
// stackable's text and what it adds. public/data/tips is PoE 1's (a PoE 2
// Mageblood would show PoE 1's flask mods), so PoE 2 never reads it. An item
// the wiki pack doesn't have still gets a tooltip: its name and the price.
// A gear base gets its own tooltip (poe2BaseTip): defences, what it needs,
// its implicits, the item level its top tiers need, and the uniques on it.
// Loaded only in PoE 2 (item-tip.ts imports it on the first hover there).
import { defenceLines } from '../../../search/poe2/defences'
import { ITEM_BY_REF } from '@/assets/data'
import { loadPoe2BaseDrops, loadPoe2BaseReqs, loadPoe2ItemText, loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2BaseNeeds, Poe2BaseWeapon, Poe2Flask, Poe2ItemText, Poe2Stackable, Poe2UniqueInfo, Poe2Uniques } from '@/assets/data/poe2/wiki'
import { loadPoe2ModTiers, type Poe2ModTierFile, type Poe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import { attributeNeeds, dropSource, randomDropsFirst } from '../tip-content'
import type { TipKind, TipLine, TipModel, TipTone } from '../tip-content'
import type { Poe2GemLevels } from '../../../search/poe2/cards'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import type { TipBaseUnique } from '../tooltip'
import { topTierLinesOf } from '../base-tip-extras'
import { uniquesOnBase } from '../../../shared/uniques-on-base'
import { poe2GemTip } from './gem-tip'
import { poe2SlotLine, poe2SlotLines } from '../gear-groups'
import { variesParts } from './varies'
// The gem tooltip lives in gem-tip.ts, light enough for Ctrl+Space's cards.
export { poe2GemTip }

const line = (text: string, tone: TipTone): TipLine => [{ text, tone }]
// Text with no copy behind it: the word for a number only a copy has, dim, else as `lines` makes it.
function orVaries (text: string, tone: TipTone, lines: TipLine[]): TipLine[] {
  const v = variesParts(text)
  return v ? [[{ text: v[0], tone }, { text: v[1], tone: 'dim' }]] : lines
}
const present = (sections: TipLine[][]) => sections.filter(s => s.length)
// The wiki keeps a random mod's placeholder in angle brackets: "<Random ... modifier>".
const modText = (m: string) => m.replace(/^<(.+)>$/, '$1')

// Where it comes from when that isn't a random drop, as Ctrl+Space's card says
// (search/poe2/cards.ts): gone from the game, never dropped (a vendor or quest
// item), or only from somewhere.
function dropLines (u: Poe2UniqueInfo): TipLine[] {
  if (u.removed) return [line('Not in the game now', 'corrupted')]
  if (u.noDrop) return [line("Doesn't drop", 'corrupted'), ...(u.drop ? [line(u.drop, 'dim')] : [])]
  if (u.restricted && u.drop) return [line('Not a random drop', 'corrupted'), line(u.drop, 'dim')]
  return []
}

/** A unique's Requires line: its own level, and its base's attributes as its
 *  mods change them ("Has no Attribute Requirements", "+10 Strength
 *  Requirement", "50% increased Attribute Requirements"). */
export function uniqueNeedsLine (u: Poe2UniqueInfo, base: Poe2BaseNeeds | undefined): TipLine | null {
  const mods = [...(u.implicit ?? []), ...(u.explicit ?? [])].map(modText)
  const attrs = base ? attributeNeeds({ s: base.str || undefined, d: base.dex || undefined, i: base.int || undefined }, mods) : []
  const level = u.level ?? base?.level ?? 0
  const parts = [...(level > 1 ? [`Level ${level}`] : []), ...attrs]
  return parts.length ? [{ text: 'Requires: ', tone: 'label' }, { text: parts.join(', '), tone: 'value' }] : null
}

export function poe2UniqueTip (name: string, u: Poe2UniqueInfo, base?: Poe2BaseNeeds): TipModel {
  const need = uniqueNeedsLine(u, base)
  return {
    name,
    base: u.base || undefined,
    frame: 'unique',
    sections: present([
      classLines(u.base),
      need ? [need] : [],
      (u.implicit ?? []).flatMap(m => orVaries(m, 'mod', [line(modText(m), 'mod')])),
      (u.explicit ?? []).map(m => line(modText(m), 'mod')),
      (u.flavour ?? []).map(f => line(f, 'flavour')),
      dropLines(u)
    ])
  }
}

const pair = (label: string, value: string): TipLine => [{ text: `${label}: `, tone: 'label' }, { text: value, tone: 'value' }]

export function poe2StackableTip (name: string, s: Poe2Stackable): TipModel {
  const augment = s.augment
  return {
    name,
    frame: 'currency',
    sections: present([
      // A gear group before a line ("Daggers: ...") as a tag (gear-groups.ts, Guy's pick 5C).
      (s.stats ?? []).flatMap(t => orVaries(t, 'mod', [poe2SlotLine(t, 'mod')])),
      augment ? augment.stats.map(t => poe2SlotLine(t, 'mod')) : [],
      augment?.bonded?.length ? [line('Bonded:', 'label'), ...augment.bonded.map(t => poe2SlotLine(t, 'mod'))] : [],
      // An essence's groups run into one paragraph: one line per group.
      s.text ? orVaries(s.text, 'text', poe2SlotLines(s.text, 'text')) : [],
      s.help ? [line(s.help, 'help')] : []
    ])
  }
}

// The tooltip for a name: the wiki's text when it has the item, else null so
// the caller's own fallback (a sale's gem with level and quality) or the name
// with its price shows instead.
export function poe2Tip (name: string, kind: TipKind, uniques: Poe2Uniques | null, text: Poe2ItemText | null, gem?: { levels?: (name: string) => Poe2GemLevels | undefined, variant?: string }, needs?: (base: string) => Poe2BaseNeeds | undefined): TipModel | null {
  if (kind === 'unique') {
    const u = uniques?.get(name)
    if (u) return poe2UniqueTip(name, u, u.base ? needs?.(u.base) : undefined)
  }
  const gemText = text?.gem(name)
  if (gemText) return poe2GemTip(name, gemText, { levels: gem?.levels?.(name), variant: gem?.variant })
  const stack = text?.stackable(name)
  if (stack) return poe2StackableTip(name, stack)
  return null
}

// PoE 2 gems' numbers by level (scripts/game-data/poe2-gems.mjs), loaded on
// the first gem tooltip; tried again a minute after a failed load.
type GemLevelsFile = { gems: Record<string, Poe2GemLevels>, requires?: number[] }
let gemFile: Promise<GemLevelsFile | null> | null = null
let gemAskedAt = 0
onSharedDataChange(() => { gemFile = null; gemAskedAt = 0 })
function loadGemLevels (): Promise<GemLevelsFile | null> {
  if (gemFile) return gemFile
  if (Date.now() - gemAskedAt < 60_000) return Promise.resolve(null)
  gemAskedAt = Date.now()
  const asked = fetch(dataFileUrl('poe2/gem-levels.json'))
    .then(r => { if (!r.ok) throw new Error(`gem-levels.json: HTTP ${r.status}`); return r.json() as Promise<GemLevelsFile> })
    .catch((e) => { console.warn('[tip] PoE 2 gem levels', e); if (gemFile === asked) gemFile = null; return null })
  gemFile = asked
  return asked
}

// Loads the pack (once) and builds the tooltip. A file that fails to load
// gives null, like a name the pack lacks. `held`: adds "You have N" (stash
// sync's public tabs, pick "youhave") to an item or card.
export async function loadPoe2Tip<M> (name: string, kind: TipKind, variant?: string, held?: (m: TipModel, name: string, market: M) => Promise<TipModel>, market?: M): Promise<TipModel | null> {
  const [uniques, text, reqs] = await Promise.all([
    kind === 'unique' ? loadPoe2Uniques().catch(() => null) : Promise.resolve(null),
    kind === 'unique' ? Promise.resolve(null) : loadPoe2ItemText().catch(() => null),
    // A unique's attributes are its base's.
    kind === 'unique' ? loadPoe2BaseReqs().catch(() => null) : Promise.resolve(null)
  ])
  // Only a gem needs its levels.
  const levels = text?.gem(name) ? await loadGemLevels() : null
  const gems = levels?.gems
  const own = (n: string) => gems && Object.prototype.hasOwnProperty.call(gems, n) ? gems[n] : undefined
  // A gem the file lists without its own level requirements uses the shared table.
  const withRequires = (n: string) => { const g = own(n); return g && levels?.requires && !g.requires ? { ...g, requires: levels.requires } : g }
  let model = poe2Tip(name, kind, uniques, text, { levels: withRequires, variant }, reqs?.needs)
  // An essence's rows say whether each mod is a prefix or a suffix, from the game's mod table.
  if (model && /\bEssence\b/.test(name) && model.sections.some(sec => sec.some(l => l[0]?.tags))) {
    const tiers = await loadPoe2ModTiers().catch(() => null)
    if (tiers) model = withEssenceAffixes(model, name, tiers.file)
  }
  return model && held && (kind === 'item' || kind === 'card') ? await held(model, name, market!) : model
}

/** Marks each gear-group line of an essence with its mod's prefix or suffix
 *  (mod-tiers.json's essence rows: [gen 1 prefix / 2 suffix, family, level, text, essence]). */
export function withEssenceAffixes (model: TipModel, essence: string, file: Pick<Poe2ModTierFile, 'texts' | 'words' | 'classes'>, onGuess?: (line: string) => void): TipModel {
  const norm = (t: string) => t.replace(/\s+/g, ' ').trim()
  // The item text's numbers can trail the mod table's (another patch): the
  // wording alone, numbers as #, is the second try.
  const shape = (t: string) => norm(t).replace(/[+-]?\(?[+-]?\d+(?:\.\d+)?(?:-[+-]?\d+(?:\.\d+)?)?\)?/g, '#')
  const gen = new Map<string, 'P' | 'S' | 'PS' | null>()
  // One essence giving one text on both sides adds either (Essence of the
  // Abyss: a prefix or a suffix, 50/50 in the game's EssenceMods).
  const put = (t: string, g: 'P' | 'S' | null) => { gen.set(t, gen.has(t) && gen.get(t) !== g ? (g && gen.get(t) ? 'PS' : null) : g) }
  for (const c of Object.values(file.classes)) {
    for (const e of c.essence ?? []) {
      if (file.words[e[4]] !== essence) continue
      const g = e[0] === 1 ? 'P' : e[0] === 2 ? 'S' : null
      put(norm(file.texts[e[3]]), g)
      put('~' + shape(file.texts[e[3]]), g)
    }
  }
  if (!gen.size) return model
  // A line worded unlike the table (Sorcery's "increased" vs the game's "more")
  // still gets the mark when every one of the essence's mods is the same kind.
  const kinds = new Set(gen.values())
  const only = kinds.size === 1 ? [...kinds][0] : null
  return {
    ...model,
    sections: model.sections.map(sec => sec.map(l => {
      if (!l[0]?.tags || !l[1]) return l
      const t = l.slice(1).map(p => p.text).join('')
      const g = gen.has(norm(t)) ? gen.get(norm(t)) : gen.has('~' + shape(t)) ? gen.get('~' + shape(t)) : only
      if (!gen.has(norm(t)) && !gen.has('~' + shape(t)) && only) onGuess?.(t)
      return g ? [{ ...l[0], affix: g }, ...l.slice(1)] : l
    }))
  }
}

// ---- gear bases ----

// The item classes (items.ndjson's craftable.category) that are gear: what a
// base tooltip is for. Currency, runes, gems and the rest keep their text.
export const POE2_GEAR = new Set([
  'Helmet', 'Body Armour', 'Gloves', 'Boots', 'Shield', 'Buckler', 'Focus', 'Quiver',
  'Amulet', 'Ring', 'Belt', 'Jewel', 'Flask', 'Charm',
  'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword',
  'Bow', 'Crossbow', 'Dagger', 'Flail', 'Spear', 'Staff', 'Warstaff', 'Sceptre', 'Talisman', 'Wand', 'TrapTool'
])

// One copy of a base in items.ndjson (a base can have several, with other defences).
export interface Poe2BaseRow {
  name: string
  tags?: readonly string[]
  craftable?: { category: string }
  armour?: { ar?: readonly number[], ev?: readonly number[], es?: readonly number[] }
}

// PoE 2's mod families players look at, by a short name; the three
// resistances count as one (base-tip-extras.ts has PoE 1's).
const POE2_FAMILIES: Record<string, string> = {
  IncreasedLife: 'Life',
  IncreasedEnergyShield: 'Energy Shield',
  DefencesPercent: 'Defences %',
  FireResistance: 'Resistances',
  ColdResistance: 'Resistances',
  LightningResistance: 'Resistances',
  ChaosResistance: 'Chaos Res',
  AllResistances: 'All Res',
  MovementVelocity: 'Movement Speed',
  IncreasedAttackSpeed: 'Attack Speed',
  IncreasedCastSpeed: 'Cast Speed',
  LocalPhysicalDamagePercent: 'Physical %',
  CriticalStrikeMultiplier: 'Crit Damage',
  CriticalStrikeChanceIncrease: 'Crit Chance',
  IncreaseSocketedGemLevel: 'Skill Levels',
  BaseSpirit: 'Spirit',
  IncreasedWeaponElementalDamagePercent: 'Elemental Damage',
  WeaponCasterDamagePrefix: 'Spell Damage',
  SpellDamage: 'Spell Damage',
  AllAttributes: 'All Attributes',
  ItemFoundRarityIncrease: 'Rarity'
}

export function isPoe2Gear (rows: readonly Poe2BaseRow[] | undefined): boolean {
  return !!rows?.some(r => r.craftable && POE2_GEAR.has(r.craftable.category))
}

export interface Poe2BaseFacts {
  // The item level it starts dropping at (base-drops.json).
  drop?: number
  // What it needs and its implicit lines (base-drops.json).
  needs?: Poe2BaseNeeds
  implicits?: readonly string[]
  // A weapon's damage, crit and speed (base-drops.json weapons).
  weapon?: Poe2BaseWeapon
  // "Top tier needs" and its lines (poe2TopTierLines), or null.
  tiers?: TipLine[] | null
  // A trap's granted skill and what it does (item-text.json).
  text?: Poe2Stackable
  // A flask or charm's recovery, duration, charges and buff (item-text.json).
  flask?: Poe2Flask
}

/** "One Hand Mace", "Body Armour": the item class the game names first, from its base. */
export function classLines (base: string | undefined): TipLine[] {
  const cls = base ? ITEM_BY_REF('ITEM', base)?.find(r => r.craftable?.category)?.craftable?.category : undefined
  return cls ? [line(cls, 'label')] : []
}

/** A gear base's tooltip, in the game's order: its defences, what it needs,
 *  its implicits, a trap's skill, then the item level its top tiers need.
 *  Its uniques go in the tooltip's list (poe2BaseUniques). */
export function poe2BaseTip (name: string, rows: readonly Poe2BaseRow[], facts: Poe2BaseFacts): TipModel {
  // As its Ctrl+Space card: a line per set of defences the copies have.
  const need = needsLine(facts.needs)
  const defences = defenceLines(rows.map(r => r.armour), { ar: 'Armour', ev: 'Evasion Rating', es: 'Energy Shield' })
    .map(d => pair(d.label, d.value))
  return {
    name,
    frame: 'normal',
    sections: present([
      [...classLines(name), ...defences, ...weaponLines(facts.weapon)],
      // A flask or charm says these in its own lines (flaskSections).
      need && !facts.flask ? [need] : [],
      !facts.flask ? (facts.implicits ?? []).map(t => line(t, 'mod')) : [],
      [...(facts.text?.stats ?? []).map(t => line(t, 'mod')), ...(facts.text?.text ? [line(facts.text.text, 'text')] : [])],
      ...(facts.flask ? flaskSections(facts.flask) : []),
      // A base needs the level it drops at: said once, as Requires.
      facts.drop != null && !facts.flask?.level && facts.needs?.level !== facts.drop ? [[{ text: 'Drops from item level ', tone: 'label' }, { text: String(facts.drop), tone: 'value' }]] : [],
      facts.tiers ?? []
    ])
  }
}

/** A weapon base's block as the game shows it: Physical, then the damage a
 *  hidden implicit makes another type (Molten Hammer's Fire), crit and speed. */
export function weaponLines (w: Poe2BaseWeapon | undefined): TipLine[] {
  if (!w) return []
  const cap = (t: string) => t[0].toUpperCase() + t.slice(1)
  return [
    ...(w.phys[1] ? [pair('Physical Damage', `${w.phys[0]}-${w.phys[1]}`)] : []),
    ...Object.entries(w.ele).map(([t, [lo, hi]]) => pair(`${cap(t)} Damage`, `${lo}-${hi}`)),
    pair('Critical Hit Chance', `${(w.crit / 100).toFixed(2)}%`),
    pair('Attacks per Second', (1000 / w.attackMs).toFixed(2))
  ]
}

/** "Requires: Level 70, 67 Str, 67 Int", as the game words it. */
export function needsLine (n: Poe2BaseNeeds | undefined): TipLine | null {
  if (!n) return null
  const parts = [...(n.level > 1 ? [`Level ${n.level}`] : []), ...(n.str ? [`${n.str} Str`] : []), ...(n.dex ? [`${n.dex} Dex`] : []), ...(n.int ? [`${n.int} Int`] : [])]
  return parts.length ? [{ text: 'Requires: ', tone: 'label' }, { text: parts.join(', '), tone: 'value' }] : null
}

const secs = (n: number) => `${n} Second${n === 1 ? '' : 's'}`

/** A flask or charm's lines as the game's copy has them: what a use
 *  recovers or how long it lasts, its charges and a charm's buff, then the
 *  level it needs, then its implicit in mod colour. */
export function flaskSections (f: Poe2Flask): TipLine[][] {
  const props: TipLine[] = []
  if (f.recovers && f.seconds) props.push([{ text: 'Recovers ', tone: 'label' }, { text: String(f.recovers), tone: 'value' }, { text: ` ${f.kind === 'mana' ? 'Mana' : 'Life'} over `, tone: 'label' }, { text: secs(f.seconds), tone: 'value' }])
  else if (f.seconds) props.push([{ text: 'Lasts ', tone: 'label' }, { text: secs(f.seconds), tone: 'value' }])
  if (f.charges) props.push([{ text: 'Consumes ', tone: 'label' }, { text: String(f.charges[0]), tone: 'value' }, { text: ' of ', tone: 'label' }, { text: String(f.charges[1]), tone: 'value' }, { text: ' Charges on use', tone: 'label' }])
  for (const b of f.buff ?? []) props.push(line(b, 'value'))
  return [
    props,
    f.level && f.level > 1 ? [[{ text: 'Requires: ', tone: 'label' }, { text: `Level ${f.level}`, tone: 'value' }]] : [],
    (f.lines ?? []).map(t => line(t, 'mod'))
  ]
}

/** "Top tier needs" and "Resistances: item level 82" lines, from the mods
 *  the base's kind of gear rolls; null when the data has no page for it. */
export function poe2TopTierLines (tiers: Poe2ModTiers, rows: readonly Poe2BaseRow[]): TipLine[] | null {
  const row = rows.find(r => r.craftable)
  if (!row?.craftable) return null
  const kind = tiers.kindOf({ name: row.name, category: row.craftable.category, tags: row.tags })
  return kind ? topTierLinesOf(tiers.mods(kind), POE2_FAMILIES) : null
}

/** The uniques on a base, priciest first, the ones that never drop at random
 *  marked with where they come from (from the PoE 2 wiki's uniques) and
 *  listed after the rest. */
export function poe2BaseUniques (names: readonly string[], uniques: Poe2Uniques | null, chaos: (name: string) => number | null): TipBaseUnique[] {
  const listed = names.map((name): TipBaseUnique => {
    const u = uniques?.get(name)
    const drop = u?.removed || u?.noDrop
      ? dropSource({ d: 1, t: u.removed ? 'It is not in the game now.' : u.drop })
      : u?.restricted ? dropSource({ r: 1, t: u.drop }) : null
    return { name, chaos: chaos(name), grade: 'unknown', label: '', thin: false, ...(drop ? { drop } : {}) }
  }).sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1))
  return randomDropsFirst(listed, u => !!u.drop)
}

// The tooltip for a gear base, or null for a name that isn't one (the caller
// then shows its text). Each data file that fails to load leaves its part out.
export async function loadPoe2BaseTip (name: string, chaos: (name: string) => number | null): Promise<{ model: TipModel, uniques?: TipBaseUnique[] } | null> {
  const rows = ITEM_BY_REF('ITEM', name) as Poe2BaseRow[] | undefined
  if (!rows || !isPoe2Gear(rows)) return null
  const [drops, reqs, tiers, text, uniques] = await Promise.all([
    loadPoe2BaseDrops().catch(() => null),
    loadPoe2BaseReqs().catch(() => null),
    loadPoe2ModTiers().catch(() => null),
    loadPoe2ItemText().catch(() => null),
    loadPoe2Uniques().catch(() => null)
  ])
  const model = poe2BaseTip(name, rows, {
    drop: drops?.(name),
    needs: reqs?.needs(name),
    implicits: reqs?.implicits(name),
    weapon: reqs?.weapon(name),
    tiers: tiers ? poe2TopTierLines(tiers, rows) : null,
    text: text?.stackable(name),
    flask: text?.flask(name)
  })
  const names = uniquesOnBase(name)
  return names.length ? { model, uniques: poe2BaseUniques(names, uniques, chaos) } : { model }
}

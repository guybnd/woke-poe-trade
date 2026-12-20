// The Rare jewels tab's mod tags: each mod line gets the tags its words name
// ("increased Fire Damage with Spells" is Fire and Caster). Every tag has an
// icon and a colour (Guy's pick: "more character", so a tag's mods are easy to
// spot). The icon is the matching passive skill's art from the loaded game's
// own tree (Guy's pick B, tag icons, 2026-12-20): `art` names a file in
// public/images/tag-icons/<poe1|poe2>/, drawn by ui/TagIcon.vue. Fire, cold, lightning and chaos use the price check's colours
// (price-insight/stat-header.ts COLORS). No app imports: the tests load it alone.

export interface RareTag {
  id: string
  // Art file name in images/tag-icons/<game>/ (null: a plain node).
  art: string | null
  colour: string
  // On the line with "energy shield" taken out (so "Shield" means a shield).
  test: RegExp
  // Megalomaniac build tags that light it when you open the tab.
  from: readonly string[]
}

const t = (id: string, art: string | null, colour: string, test: RegExp, from: readonly string[]): RareTag => ({ id, art, colour, test, from })

export const RARE_TAGS: readonly RareTag[] = [
  // Lines that change the jewel itself (its radius, its passives' effect, its
  // modifiers): every build wants them, so they always show, at the top.
  t('Meta', 'meta', '#7fd6c8', /$^/, []),
  t('Attack', 'attack', '#c9c4ba', /\battack|\bmelee|projectile|\bbows?\b|crossbow|spear|\bmaces?\b|\baxes?\b|\bswords?\b|\bclaws?\b|\bdaggers?\b|quarterstaff|\bflails?\b|accuracy|one hand|two hand|dual wield|\bshield\b|\bstrikes?\b|\bslams?\b|unarmed|\bweapons?\b/i,
    ['Attacks', 'Melee', 'Projectiles', 'Bows', 'Strikes', 'Slams', 'Two-handed', 'One-handed', 'Dual wield', 'Axes', 'Swords', 'Maces & sceptres', 'Claws & daggers', 'Unarmed', 'Accuracy', 'Attack speed', 'Shield']),
  t('Caster', 'caster', '#b48cff', /\bspells?\b|cast speed|\bwands?\b|\bstaff|\bstaves\b|\bfocus\b|archon|invocat|meta skills|\bbrands?\b|\bsceptres?\b/i,
    ['Spells', 'Cast speed', 'Brands', 'Triggered spells', 'Wands', 'Staves']),
  t('Minion', 'minion', '#9fd36a', /minion|companion|\bsummon|spectre|zombie|skeleton|golem|raging spirit|\bpersistent\b|\boffering/i,
    ['Minions', 'Spectres', 'Golems', 'Skeletons', 'Zombies', 'Raging Spirits', 'Offerings', 'Minion life', 'Minion damage']),
  t('Physical', 'physical', '#d8cfc0', /physical|bleed|impale|armour break|\bbreak\b.*armour/i, ['Physical', 'Bleed', 'Impale']),
  t('Fire', 'fire', '#e0613f', /\bfire\b|ignite|burning|flammab|elemental damage|elemental resist|all elemental/i, ['Fire', 'Ignite', 'Burning', 'Elemental']),
  t('Cold', 'cold', '#5f9fe0', /\bcold\b|freez|chill|frozen|elemental damage|elemental resist|all elemental/i, ['Cold', 'Freeze', 'Chill', 'Elemental']),
  t('Lightning', 'lightning', '#e8c94c', /lightning|shock|electrocut|elemental damage|elemental resist|all elemental/i, ['Lightning', 'Shock', 'Elemental']),
  t('Chaos', 'chaos', '#c06ad8', /\bchaos\b|poison|wither/i, ['Chaos', 'Poison']),
  t('Critical', 'critical', '#f0d27a', /critical/i, ['Crit']),
  t('Ailment', 'ailment', '#8fbf5a', /ailment|ignite|freez|chill|shock|bleed|poison|electrocut|damage over time|\bstun\b|\bdaze|\bblind|\bmaim|\bhinder/i,
    ['Damage over time', 'Bleed', 'Poison', 'Ignite', 'Freeze', 'Chill', 'Shock', 'Non-damaging ailments']),
  t('Life', 'life', '#d2483a', /\blife\b|leech|regenerat.*life/i, ['Life', 'Leech', 'Regeneration', 'Low life']),
  t('Mana', 'mana', '#4a7fe0', /\bmana\b/i, ['Mana', 'Mana cost']),
  t('Defence', 'defence', '#7fb0e8', /\barmour\b|evasion|energy shield|\bblock\b|resistances?\b|suppress|\bward\b|deflect|damage taken|recoup|\bavoid/i,
    ['Energy shield', 'Armour', 'Evasion', 'Ward', 'Block', 'Spell block', 'Spell suppression', 'Max resistances', 'Stun avoidance', 'Damage taken as', 'Recoup', 'Chaos Inoculation']),
  t('Speed', 'speed', '#6fbf73', /\bspeed\b|\bfaster\b|movement/i, ['Attack speed', 'Cast speed', 'Movement speed']),
  t('Area', 'area', '#d9a35f', /area of effect|\bradius\b/i, ['Area', 'Area of effect']),
  t('Curse & aura', 'curse', '#a58ad8', /\bcurse|\bhex|\baura|herald|\bmarks?\b|\bbanner|presence|reservation/i, ['Curses', 'Marks', 'Auras', 'Heralds', 'Banners', 'Reservation']),
  t('Charges', 'charges', '#e0a85a', /\bcharges?\b|\bflasks?\b|\bcharms?\b|\btinctures?\b/i, ['Endurance charges', 'Frenzy charges', 'Power charges', 'Flasks']),
  t('Attributes', 'attributes', '#c9a86a', /\bstrength\b|dexterity|intelligence|all attributes/i, ['Strength', 'Dexterity', 'Intelligence', 'Attribute stacking'])
]

// A mod that names none of the tags above.
export const OTHER_TAG: RareTag = t('Other', null, '#a0978a', /$^/, [])
export const TAG_BY_ID = new Map([...RARE_TAGS, OTHER_TAG].map(x => [x.id, x]))

// A Time-Lost jewel's lines are about passives in its radius: tag them by what
// they grant, not by "Radius" itself.
const RADIUS_WORDS = /^(?:Notable|Small) Passive Skills in Radius also grant /i

// A Meta line changes the jewel itself: the effect of the passives in its
// radius, its radius, the effect or number of its modifiers (Time-Lost rolls,
// Liquid Emotions). Every build wants it: it isn't Area, and it always shows.
const EVERY_BUILD = /Effect of (?:Small|Notable) Passive Skills in Radius|^Upgrades Radius to|increased Effect of (?:Prefixes|Suffixes)|(?:Prefix|Suffix) Modifiers? allowed/im
export const META_TAG = 'Meta'

/** A Meta line: it suits every build, so no tag hides it. */
export function everyBuild (text: string): boolean {
  return EVERY_BUILD.test(text)
}

/** The tags a mod's text names, in RARE_TAGS order; "Other" when none; a Meta line only Meta. */
export function tagsOf (text: string): string[] {
  if (everyBuild(text)) return [META_TAG]
  const line = text.split('\n').map(l => l.replace(RADIUS_WORDS, '')).join('\n').replace(/energy shield/gi, 'ENERGYSHIELD')
  const out = RARE_TAGS.filter(x => x.test.test(x.id === 'Defence' ? text.replace(/penetrat\w*[^.\n]*/gi, '') : line)).map(x => x.id)
  return out.length ? out : [OTHER_TAG.id]
}

/** The tags lit by a build's Megalomaniac tags ("Spells" lights Caster). */
export function tagsFromBuild (buildTags: readonly string[]): string[] {
  const have = new Set(buildTags)
  return RARE_TAGS.filter(x => x.from.some(f => have.has(f))).map(x => x.id)
}

// only: the art exists in that game's tree alone (PoE 2's Grenades, PoE 1's Traps).
export interface TagLook { id: string, art: string | null, colour: string, only?: 'poe1' | 'poe2' }

// Names that get their own icon though no Rare jewels tag is theirs: Pale
// Sovereign's defence and curse/aura tags, the Loot build type's Bow, and the
// Megalomaniac skill kinds that have a passive of their own.
// Before, Armour, Evasion and Resistance all drew Defence's icon and Curse and
// Aura one icon; each now has its own (Guy's pick, tag icons).
const OWN_LOOKS: ReadonlyArray<TagLook & { names: readonly string[] }> = [
  { id: 'Armour', art: 'armour', colour: '#c9c4ba', names: ['armour'] },
  { id: 'Evasion', art: 'evasion', colour: '#6fbf73', names: ['evasion'] },
  { id: 'Energy Shield', art: 'energy-shield', colour: '#7fb0e8', names: ['energy shield', 'energy shield recharge'] },
  { id: 'Resistance', art: 'resistance', colour: '#d9a35f', names: ['resistance', 'resistances', 'max resistances'] },
  { id: 'Curse', art: 'curse', colour: '#a58ad8', names: ['curse', 'curses', 'hex', 'hexes'] },
  { id: 'Aura', art: 'aura', colour: '#e3b8ff', names: ['aura', 'auras'] },
  { id: 'Bow', art: 'bow', colour: '#c9c4ba', names: ['bow', 'bows'] },
  { id: 'Channelling', art: 'channelling', colour: '#b48cff', names: ['channelling'] },
  { id: 'Totems', art: 'totem', colour: '#d9a35f', names: ['totems'] },
  { id: 'Warcries', art: 'warcry', colour: '#e0613f', names: ['warcries'] },
  { id: 'Skill duration', art: 'duration', colour: '#7fb0e8', names: ['skill duration'] },
  { id: 'Corpses', art: 'corpse', colour: '#9fd36a', names: ['corpses'] },
  { id: 'Rage', art: 'rage', colour: '#e0613f', names: ['rage'] },
  { id: 'Staves', art: 'staff', colour: '#c9c4ba', names: ['staves', 'quarterstaves'] },
  { id: 'Traps', art: 'trap', colour: '#d9a35f', names: ['traps'], only: 'poe1' },
  { id: 'Grenades', art: 'grenade', colour: '#e0a85a', names: ['grenades'], only: 'poe2' },
  { id: 'Remnants', art: 'remnant', colour: '#b48cff', names: ['remnants'], only: 'poe2' },
  { id: 'Shapeshift', art: 'shapeshift', colour: '#9fd36a', names: ['shapeshift'], only: 'poe2' },
  { id: 'Thorns', art: 'thorns', colour: '#d8cfc0', names: ['thorns'], only: 'poe2' }
]
const OWN_BY_NAME = new Map(OWN_LOOKS.flatMap(l => l.names.map(n => [n, l] as const)))

/** The icon and colour any screen draws a tag with: the Jewel searcher's
 *  chips, group heads and Rare jewels column, and the Loot build type. A
 *  name with its own look (Pale Sovereign's "Energy Shield") takes it; a
 *  Megalomaniac build tag ("Spells") the tag it lights; any other name the
 *  first tag its words name; else Other. Names match with case ignored. */
export function tagLook (name: string): TagLook {
  const low = name.toLowerCase()
  const own = OWN_BY_NAME.get(low)
  if (own) return { id: own.id, art: own.art, colour: own.colour, ...(own.only ? { only: own.only } : {}) }
  // Energy shield is read before the words test: Attack's "shield" (a shield
  // you hold) used to catch it, so it drew Attack's icon.
  const words = name.replace(/energy shield/gi, 'ENERGYSHIELD')
  const hit = RARE_TAGS.find(x => x.id.toLowerCase() === low) ??
    RARE_TAGS.find(x => x.from.some(f => f.toLowerCase() === low)) ??
    RARE_TAGS.find(x => x.test.test(x.id === 'Defence' ? name : words)) ??
    OTHER_TAG
  return { id: hit.id, art: hit.art, colour: hit.colour }
}

/** The tag's art file, for screens that need a plain image URL (a menu line). */
export function tagArtUrl (name: string, game: 'poe1' | 'poe2'): string | null {
  const { art, only } = tagLook(name)
  return art && (!only || only === game) ? `/images/tag-icons/${game}/${art}.webp` : null
}

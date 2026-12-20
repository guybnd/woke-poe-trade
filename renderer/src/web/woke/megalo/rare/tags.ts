// The Rare jewels tab's mod tags: each mod line gets the tags its words name
// ("increased Fire Damage with Spells" is Fire and Caster). Every tag has an
// icon and a colour (Guy's pick: "more character", so a tag's mods are easy to
// spot). Fire, cold, lightning and chaos use the price check's colours
// (price-insight/stat-header.ts COLORS). No app imports: the tests load it alone.

export interface RareTag {
  id: string
  // Font Awesome 6 icon class.
  icon: string
  colour: string
  // On the line with "energy shield" taken out (so "Shield" means a shield).
  test: RegExp
  // Megalomaniac build tags that light it when you open the tab.
  from: readonly string[]
}

const t = (id: string, icon: string, colour: string, test: RegExp, from: readonly string[]): RareTag => ({ id, icon, colour, test, from })

export const RARE_TAGS: readonly RareTag[] = [
  // Lines that change the jewel itself (its radius, its passives' effect, its
  // modifiers): every build wants them, so they always show, at the top.
  t('Meta', 'fa-gem', '#7fd6c8', /$^/, []),
  t('Attack', 'fa-khanda', '#c9c4ba', /\battack|\bmelee|projectile|\bbows?\b|crossbow|spear|\bmaces?\b|\baxes?\b|\bswords?\b|\bclaws?\b|\bdaggers?\b|quarterstaff|\bflails?\b|accuracy|one hand|two hand|dual wield|\bshield\b|\bstrikes?\b|\bslams?\b|unarmed|\bweapons?\b/i,
    ['Attacks', 'Melee', 'Projectiles', 'Bows', 'Strikes', 'Slams', 'Two-handed', 'One-handed', 'Dual wield', 'Axes', 'Swords', 'Maces & sceptres', 'Claws & daggers', 'Unarmed', 'Accuracy', 'Attack speed', 'Shield']),
  t('Caster', 'fa-hat-wizard', '#b48cff', /\bspells?\b|cast speed|\bwands?\b|\bstaff|\bstaves\b|\bfocus\b|archon|invocat|meta skills|\bbrands?\b|\bsceptres?\b/i,
    ['Spells', 'Cast speed', 'Brands', 'Triggered spells', 'Wands', 'Staves']),
  t('Minion', 'fa-skull', '#9fd36a', /minion|companion|\bsummon|spectre|zombie|skeleton|golem|raging spirit|\bpersistent\b|\boffering/i,
    ['Minions', 'Spectres', 'Golems', 'Skeletons', 'Zombies', 'Raging Spirits', 'Offerings', 'Minion life', 'Minion damage']),
  t('Physical', 'fa-hand-fist', '#d8cfc0', /physical|bleed|impale|armour break|\bbreak\b.*armour/i, ['Physical', 'Bleed', 'Impale']),
  t('Fire', 'fa-fire', '#e0613f', /\bfire\b|ignite|burning|flammab|elemental damage|elemental resist|all elemental/i, ['Fire', 'Ignite', 'Burning', 'Elemental']),
  t('Cold', 'fa-snowflake', '#5f9fe0', /\bcold\b|freez|chill|frozen|elemental damage|elemental resist|all elemental/i, ['Cold', 'Freeze', 'Chill', 'Elemental']),
  t('Lightning', 'fa-bolt', '#e8c94c', /lightning|shock|electrocut|elemental damage|elemental resist|all elemental/i, ['Lightning', 'Shock', 'Elemental']),
  t('Chaos', 'fa-skull-crossbones', '#c06ad8', /\bchaos\b|poison|wither/i, ['Chaos', 'Poison']),
  t('Critical', 'fa-crosshairs', '#f0d27a', /critical/i, ['Crit']),
  t('Ailment', 'fa-biohazard', '#8fbf5a', /ailment|ignite|freez|chill|shock|bleed|poison|electrocut|damage over time|\bstun\b|\bdaze|\bblind|\bmaim|\bhinder/i,
    ['Damage over time', 'Bleed', 'Poison', 'Ignite', 'Freeze', 'Chill', 'Shock', 'Non-damaging ailments']),
  t('Life', 'fa-heart', '#d2483a', /\blife\b|leech|regenerat.*life/i, ['Life', 'Leech', 'Regeneration', 'Low life']),
  t('Mana', 'fa-droplet', '#4a7fe0', /\bmana\b/i, ['Mana', 'Mana cost']),
  t('Defence', 'fa-shield-halved', '#7fb0e8', /\barmour\b|evasion|energy shield|\bblock\b|resistances?\b|suppress|\bward\b|deflect|damage taken|recoup|\bavoid/i,
    ['Energy shield', 'Armour', 'Evasion', 'Ward', 'Block', 'Spell block', 'Spell suppression', 'Max resistances', 'Stun avoidance', 'Damage taken as', 'Recoup', 'Chaos Inoculation']),
  t('Speed', 'fa-forward', '#6fbf73', /\bspeed\b|\bfaster\b|movement/i, ['Attack speed', 'Cast speed', 'Movement speed']),
  t('Area', 'fa-expand', '#d9a35f', /area of effect|\bradius\b/i, ['Area', 'Area of effect']),
  t('Curse & aura', 'fa-eye', '#a58ad8', /\bcurse|\bhex|\baura|herald|\bmarks?\b|\bbanner|presence|reservation/i, ['Curses', 'Marks', 'Auras', 'Heralds', 'Banners', 'Reservation']),
  t('Charges', 'fa-circle-dot', '#e0a85a', /\bcharges?\b|\bflasks?\b|\bcharms?\b|\btinctures?\b/i, ['Endurance charges', 'Frenzy charges', 'Power charges', 'Flasks']),
  t('Attributes', 'fa-dumbbell', '#c9a86a', /\bstrength\b|dexterity|intelligence|all attributes/i, ['Strength', 'Dexterity', 'Intelligence', 'Attribute stacking'])
]

// A mod that names none of the tags above.
export const OTHER_TAG: RareTag = t('Other', 'fa-circle', '#a0978a', /$^/, [])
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

/** The icon and colour any jewel tab draws a tag with (Guy's pick, jewel
 *  polish 4: Rare jewels' look on every tab). A Megalomaniac build tag
 *  ("Spells") takes the tag it lights; any other name (Pale Sovereign's
 *  "Energy Shield") the first tag its words name; else Other. */
export function tagLook (name: string): RareTag {
  return TAG_BY_ID.get(name) ??
    RARE_TAGS.find(x => x.from.includes(name)) ??
    RARE_TAGS.find(x => x.test.test(name)) ??
    OTHER_TAG
}

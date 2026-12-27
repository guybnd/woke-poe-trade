// What the filter's own rules are called on screen, and why they do what they
// do: their tags ("plaingear", "u-own6link", "s3") are names for the code.
// rule-names.test.ts walks every rule both games' filters write, at every
// Strictness, and fails on one without words here.
import { isPoe2Loot } from './loot-game'
import type { FilterBlock } from './parse'
import { STEP_SHORT } from './score-steps'

// The Loot tab's steps (currency-settings.ts CSTEP_NAMES, which would import
// this file back through parse.ts; the test keeps them the same).
const LOOT_STEPS = ['Hidden', 'Small', 'Normal', 'Decent', 'Big', 'Tink']

const FLASK_SETS: Record<string, string> = { flask: 'Utility flasks', flasktinc: 'Tinctures', flaskcharm: 'Charms', flasklm: 'Life and mana flasks' }

// own-base.ts UNIQUE_SPECIALS: uniques kept above the priced ones.
const KEPT_UNIQUES: Record<string, string> = {
  own6link: '6-link uniques',
  ownsynth: 'Synthesised uniques',
  ownjewels: 'Unique Cobalt, Crimson and Viridian Jewels',
  ownidols: 'Unique idols',
  ownheist: 'Unique contracts and blueprints',
  ownreplicas: 'Replica uniques',
  own2xcorrupted: 'Twice corrupted uniques',
  ownabyss: 'Uniques with two abyssal sockets',
  own5link: '5-link uniques',
  ownvestige: 'Vestigial uniques'
}

function keptUniques (tier: string): string | null {
  if (tier === 'u-ownoverqual') return `Uniques with ${isPoe2Loot() ? 21 : 27}% quality or more`
  return KEPT_UNIQUES[tier.slice(2)] ?? null
}

// own-base.ts and own-base2.ts, OWN_REST_TYPE's tiers.
const REST: Record<string, string> = {
  plaingear: 'White and magic gear',
  exoticgear: 'Exotic bases',
  rares: 'Rare gear',
  newestflasks: 'Biggest life and mana flasks',
  rarejewels: 'Rare jewels',
  magicabyss: 'Magic abyss jewels',
  plainjewels: 'White and magic jewels',
  uniques: 'Uniques',
  vaalmodunique: 'Uniques with a Vaal mod',
  vaaluniques: 'Vaal uniques',
  blightravaged: 'Blight-ravaged maps',
  blightedmaps: 'Blighted maps',
  mapsother: 'Maps with no tier',
  mapscorrupt7: 'Corrupted waystones, 7+ mods',
  mapsenchanted: 'Enchanted waystones',
  mapsbelow: 'Waystones under your lowest tier',
  mapsunder: 'Waystones well under this map',
  cheapstack: 'Cheapest shards, fragments and essences',
  gold: 'Gold',
  wombgifts: 'Wombgifts',
  currency: 'Currency',
  cards: 'Divination cards',
  gems: 'Gems',
  other: 'Other items',
  unknown: 'Items no rule covers',
  questitems: 'Quest items',
  questlike: 'Bronze, Silver and Gold Keys',
  campaigngear: 'White and magic gear outside maps',
  campaignflasks: 'Flasks outside maps'
}

function restName (tier: string): string | null {
  const p2 = isPoe2Loot()
  switch (tier) {
    case 'qualityflasks': return p2 ? 'Quality flasks and charms' : 'Flasks outside maps'
    case 'plainflasks': return p2 ? 'Plain flasks and charms' : 'Plain flasks'
    case 'idflasks': return p2 ? 'Identified magic flasks and charms' : 'Identified magic flasks'
    case 'magicflasks': return p2 ? 'Unidentified magic flasks and charms' : 'Unidentified magic flasks'
  }
  let m = /^oversocket(\d)$/.exec(tier)
  if (m) return `Gear with an extra socket (${m[1]}+)`
  m = /^mapsup(\d+)$/.exec(tier)
  if (m) return `Tier ${m[1]} waystones, above this map`
  m = /^maps(\d+)$/.exec(tier)
  if (m) return `${p2 ? 'Waystones' : 'Maps'}, ${bandText(Number(m[1]))}`
  return REST[tier] ?? null
}

// The tiers one map rule covers, by its first ("maps6").
function bandText (from: number): string {
  if (from >= 16) return `tier ${from} and up`
  const to = from < 6 ? 5 : from < 11 ? 10 : isPoe2Loot() ? 16 : 15
  return `tier ${from} to ${to}`
}

const PRESETS: Record<string, string> = {
  msboots: 'Boots with movement speed',
  dust: 'Uniques worth their dust',
  sixsockets: '6-socket items',
  vendorflasks: '20% quality flasks',
  otherweapons: 'Weapons for other builds',
  otherweaponsrare: 'Rare weapons for other builds',
  hideflasks: 'Flasks under 20% quality'
}

const BUILD: Record<string, string> = { gems: 'Gems', uniques: 'Unique bases', bases: 'Rare bases', otherweapons: 'Weapons it doesn\'t use' }

// A rule's own words, or null when it isn't one of ours (names.ts reads those).
export function ownTierLabel (type: string, tier: string): string | null {
  const step = /^s([0-5])$/.exec(tier)
  switch (type) {
    case 'woke->levelling': return step && LOOT_STEPS[Number(step[1])]
    case 'woke->currency': {
      if (step) return LOOT_STEPS[Number(step[1])]
      if (tier === 'faint') return 'Faint'
      if (tier === 'mapfloor') return 'Maps under your lowest tier'
      const map = /^map(\d+)$/.exec(tier)
      return map ? `Tier ${map[1]} maps` : tier.startsWith('u-') ? keptUniques(tier) : null
    }
    case 'woke->weights': {
      if (step) return STEP_SHORT[Number(step[1])] ?? null
      if (tier === 'faint') return 'Faint'
      if (tier === 'deco') return 'Border and background'
      const f = /^(flask[a-z]*)([0-4])$/.exec(tier)
      return f && FLASK_SETS[f[1]] ? `${FLASK_SETS[f[1]]}, ${STEP_SHORT[Number(f[2])]}` : null
    }
    case 'woke->rest': return restName(tier)
    case 'woke->preset': return PRESETS[tier] ?? (tier.startsWith('recipe') ? `Chaos recipe ${tier.slice(6)}` : null)
    case 'woke->chancing': return tier === 'bases' ? 'Your chancing list' : tier === 'chase' ? 'Chancing bases with a dear unique' : null
    case 'woke->build': return BUILD[tier] ?? (tier.startsWith('links') ? `${tier.slice(5)}-links in your colours` : null)
  }
  return null
}

export function keptUniqueWhy (tier: string): string {
  const what = keptUniques(tier)
  return what ? `${what} always show, whatever their price.` : 'This kind of unique always shows, whatever its price.'
}

// Where a rule applies, by its area level: "" (everywhere), " in maps".
function whereText (b: FilterBlock): string {
  const c = b.conditions.find(x => x.key === 'AreaLevel' && x.op === '>=')
  if (!c) return ''
  const from = Number(c.values[0])
  return from >= (isPoe2Loot() ? 65 : 68) ? ' in maps' : ` from area level ${from}`
}

const PLAIN_LOOK: Record<string, string> = { uniques: 'unique', gold: 'gold', wombgifts: 'Wombgift', currency: 'currency', cards: 'card', gems: 'gem', other: 'grey' }

// What a plain rule's reason depends on besides the rule: is the Loot tab on
// here ('later': its rules start in a later area), is Gear on, and do the
// newest flask sizes still show.
export interface PlainContext { visible: boolean, loot: 'on' | 'off' | 'later', gear: boolean, newestFlasks: boolean, inMaps: boolean }

// Why one of the filter's plain rules (OWN_REST_TYPE) shows or hides the item.
export function restWhy (b: FilterBlock, { visible, loot, gear, newestFlasks, inMaps }: PlainContext): string | null {
  const tier = b.tier ?? ''
  const p2 = isPoe2Loot()
  const does = visible ? 'show small' : `hide${whereText(b)}`
  const flasks = p2 ? 'flasks and charms' : 'life, mana and hybrid flasks'
  const quality = b.conditions.find(c => c.key === 'Quality')?.values[0]
  switch (tier) {
    case 'plaingear': return visible ? 'White and magic gear shows small at this Strictness.' : `White and magic gear hides${whereText(b)}, except bases worth picking up.`
    case 'exoticgear': return 'Exotic bases like this one show even when white or magic.'
    case 'campaigngear': return inMaps ? 'No rule hides this white or magic gear, so it shows plain.' : 'White and magic gear shows outside maps.'
    case 'rares': return gear ? 'Gear doesn\'t score this rare, so it shows in the plain rare look.' : 'Gear is off, so this rare shows in the plain rare look.'
    case 'qualityflasks': return p2 ? `White and magic flasks and charms with ${quality}% quality or more show.` : 'Life, mana and hybrid flasks no levelling rule takes show outside maps.'
    case 'campaignflasks': return inMaps ? 'No rule hides this flask, so it shows plain.' : 'Life and mana flasks no levelling rule takes show outside maps.'
    case 'newestflasks': return 'Divine and Eternal flasks still show in maps at this Strictness.'
    case 'plainflasks': return `${b.conditions.some(c => c.key === 'Rarity' && c.op === '<=') ? 'White and magic' : 'White'} ${flasks} under ${quality}% quality ${does}${newestFlasks ? ', except Divine and Eternal' : ''}.`
    case 'idflasks': return `An identified magic flask${p2 ? ' or charm' : ''} like this one shows small, for its mods.`
    case 'magicflasks': return `Unidentified magic ${flasks} under ${quality}% quality ${does}.`
    case 'plainjewels': return `${p2 ? 'White and magic jewels' : 'Unidentified white and magic Cobalt, Crimson and Viridian Jewels'} ${does}.`
    case 'rarejewels': return `Rare jewels ${visible ? 'show' : 'hide'} at this Strictness.`
    case 'cheapstack': return `Shards, Scroll Fragments and essences worth almost nothing ${does}.`
    case 'mapsbelow': return Number(b.conditions.find(c => c.key === 'WaystoneTier')?.values[0]) > 16 ? 'Every plain waystone hides (Loot › Waystones).' : 'It\'s under the lowest waystone tier you show (Loot › Waystones).'
    case 'mapsunder': return 'White and magic waystones well under the map you\'re in hide at this Strictness.'
    case 'questlike': return 'Bronze, Silver and Gold Keys always show.'
    case 'unknown': return 'No rule covers this item, so it shows in pink rather than go missing.'
  }
  if (PLAIN_LOOK[tier]) {
    const no = loot === 'off' ? 'Loot is off' : loot === 'later' ? 'Loot\'s rules don\'t run in this area yet' : 'No rule on the Loot tab takes it'
    return `${no}, so it shows in the plain ${PLAIN_LOOK[tier]} look.`
  }
  if (/^oversocket/.test(tier)) return `${restName(tier)} always shows while it isn't corrupted.`
  if (/^mapsup\d+$/.test(tier)) return 'Its tier is above the area you\'re in, so it stands out.'
  if (/^maps\d+$/.test(tier)) return `${restName(tier)}, show in the look of their tier.`
  const name = restName(tier)
  return name && `${name} always ${visible ? 'show' : 'hide'}.`
}

// Flasks, tinctures and charms Gear hides whatever their score
// (flask-weights.ts, "plain flasks from area 75").
export function plainFlaskWhy (note: string): string | null {
  const m = /, plain (.+) from area (\d+)$/.exec(note)
  return m && `From Strict up, white and magic ${m[1]} under 20% quality hide from area level ${m[2]}, whatever their score.`
}

// A base worth chancing: what its uniques are worth, or that you added it.
export function chancingWhy (note: string, added: boolean): string {
  const one = /a unique on them is worth (.+) or more$/.exec(note)?.[1]
  if (one) return `Worth chancing: one unique on this base is worth ${one} or more.`
  const worth = /average (.+) or more$/.exec(note)?.[1]
  return added || !worth ? 'You added this base to the ones worth chancing.' : `Worth chancing: the uniques on this base average ${worth} or more.`
}

// The note a rule carries ("boots with movement speed while levelling").
export const ruleNote = (comment: string): string => (/ woke: (.+)$/.exec(comment)?.[1] ?? '').replace(/ \(build: .*\)$/, '')

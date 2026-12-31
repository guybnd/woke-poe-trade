// Builds PoE 2's stats.ndjson (public/data/poe2/en) from two sources we can
// read on any day, with no other tool's release in between:
//
// - the game's stat descriptions (scripts/game-data/stat-descriptions.mjs)
// - the trade site's stat list (api/trade2/data/stats)
//
// A trade stat id's number is the game's hash of the stat ids it reads
// (statHash), which is how the two are joined. One line per trade text: its
// ids by kind, the game's wordings as matchers (with the negated and fixed
// value ones), the game's stat id and whether higher is better.
//
// The rules (which file wins, which stats are flipped, better-lower, option
// values, matcher order) follow Exiled Exchange 2's data parser
// (https://github.com/Kvan7/Exiled-Exchange-2, MIT), whose files we shipped
// before, so the reader sees the same lines (poe2-data-parity.test.ts).
//
// Pure functions only; refresh-poe2-data.mjs reads the sources and writes.

// ---- the game's stat hash ---------------------------------------------------

/** MurmurHash2, 32 bit. */
export function murmur2 (bytes, seed) {
  const m = 0x5bd1e995
  let len = bytes.length
  let h = (seed ^ len) >>> 0
  let i = 0
  while (len >= 4) {
    let k = bytes[i] | (bytes[i + 1] << 8) | (bytes[i + 2] << 16) | (bytes[i + 3] << 24)
    k = Math.imul(k, m)
    k ^= k >>> 24
    k = Math.imul(k, m)
    h = Math.imul(h, m) ^ k
    i += 4
    len -= 4
  }
  switch (len) {
    case 3: h ^= bytes[i + 2] << 16 // falls through
    case 2: h ^= bytes[i + 1] << 8 // falls through
    case 1: h ^= bytes[i]; h = Math.imul(h, m)
  }
  h ^= h >>> 13
  h = Math.imul(h, m)
  h ^= h >>> 15
  return h >>> 0
}

/** The number in a trade stat id ("explicit.stat_<n>") for a description's stat ids. */
export function statHash (ids) {
  const parts = ids.map(id => murmur2(Buffer.from(id, 'utf8'), 0xC58F1A7B))
  const buf = Buffer.alloc(parts.length * 4)
  parts.forEach((p, i) => buf.writeUInt32LE(p, i * 4))
  return murmur2(buf, 0x02312233)
}

// ---- stats that need a rule of their own (by hash) --------------------------

const H = {
  REDUCED_ATTRIBUTE_REQUIREMENTS: 3639275092,
  SANCTUM_REDUCED_GOLD_MERCHANT_COST: 3096446459,
  REDUCED_CHARGES_PER_USE: 388617051,
  FLASK_CHARGES_USED: 644456512,
  CHARM_CHARGES_USED: 1570770415,
  SLOWING_POTENCY_ON_YOU: 924253255,
  BLEED_WHEN_YOU_ARE_HIT: 3423694372,
  BLEED_WHEN_YOU_ARE_HIT_BY_ATTACK: 2155467472,
  DAMAGE_TAKEN_WHEN_NOT_HIT_RECENTLY: 67637087,
  IGNITE_EFFECT_ON_YOU: 1269971728,
  VIVISECTION_DAMAGE: 1274947822,
  LEGACY_OF: 264262054,
  RITUAL_TABLET_REROLL_COST: 2282052746,
  RECOVERY_APPLIED_INSTANTLY: 2503377690,
  FEWER_ENEMIES_SURROUNDED: 2267564181,
  SKILL_COOLDOWN_SECONDS: 396200591,
  MOVEMENT_SPEED_PENALTY: 2590797182,
  TAKE_PERCENT_BLOCKED_DAMAGE: 2905515354,
  INCREASED_DAMAGE_TAKEN: 3691641145,
  BLEED_DURATION_ON_YOU: 1692879867,
  CURSE_DURATION_ON_YOU: 2920970371,
  MONSTER_EFFECTIVENESS: 2065500219,
  LIFE_REGENERATION_PERCENT: 836936635,
  DAMAGE_AS_LIFE_RECOUP_DURING_EFFECT: 3598623697,
  DAMAGE_AS_MANA_RECOUP: 472520716,
  DAMAGE_AS_LIFE_RECOUP: 1444556985,
  ABYSSAL_WASTING_TO_COLD_RES: 3979226081,
  ABYSSAL_WASTING_TO_FIRE_RES: 2991563371,
  ABYSSAL_WASTING_TO_LIGHTNING_RES: 1726353460,
  CHILL_ON_YOU: 1478653032,
  SHOCK_ON_YOU: 3801067695,
  RITUAL_TABLET_DEFER_COST: 1345835998,
  FASTER_CURSE_ACTIVATION: 1104825894,
  POISON_DURATION_ON_YOU: 3301100256,
  CURSE_EFFECT_ON_YOU: 3407849389,
  CURSE_EFFECT_ON_MONSTERS: 3796523155,
  PLAYER_FLASK_CHARGES: 2549889921,
  PLAYER_RECOVERY_RATE: 4181072906,
  READIED_SPEED_PENALTY: 227374493,
  AILMENT_DURATION_ON_YOU: 548070846,
  SLOWING_POTENCY_ON_YOU_AFTER_CHARM: 3839676903,
  SLOWING_POTENCY_ON_YOU_RADIUS: 2580617872,
  CURSED_ENEMIES_CHAOS_RES: 1772929282,
  PHYS_TAKEN_FROM_ATTACK_HITS: 3441651621,
  PHYS_TAKEN_FROM_HITS: 321765853,
  PHYS_TAKEN_FROM_PROJECTILES: 3612407781,
  AILMENT_EFFECT_ON_YOU: 1519474779,
  CORRUPTED_BLOOD_LIFE_LOSS: 482932755,
  GEAR_AND_GEM_REQUIREMENTS: 752930724,
  CRIT_CHANCE_AGAINST_YOU: 4270096386,
  CRIT_CHANCE_AGAINST_YOU_RADIUS: 2135541924,
  CRIT_CHANCE_AGAINST_YOU_CHILLED: 3923947492,
  ENEMIES_IN_STORMS_RES: 1427421137,
  ENEMIES_IN_PRESENCE_FIRE_RES: 990363519,
  ENEMIES_IN_PRESENCE_SLOWED: 219621047,
  ARMOUR_BREAK_TAKEN: 2712223935,
  DAMAGE_TAKEN_PER_ADAPTATION: 130984807,
  UNDEAD_MINION_RESERVATION: 1176947534,
  SANCTUM_RESOLVE_MITIGATION: 142859883,
  // Stats the trade site splits into one id per value ("explicit.stat_<n>|2").
  JEWEL_RADIUS_CHANGE: 3891355829,
  JEWEL_RING_RADIUS: 3642528642,
  ALLOCATES_NOTABLE: 2954116742,
  UNIQUE_JEWEL_PLUS_LEVEL: 448592698,
  DISCONNECTED_PASSIVES_AROUND_KEYSTONE: 2422708892,
  TIME_LOST_HISTORIC_JEWEL: 3418580811
}
export const HASH = H

/** Lower is better (-1), or neither (0). Everything else: higher is better. */
// Stats a copy shows with a fixed number of decimal places (a bow's "+3.11% to
// Critical Hit Chance"): searched to that many, not rounded to one.
export const DP_PLACES = { '#% to Critical Hit Chance': 2 }

export const BETTER = new Map([
  [H.REDUCED_ATTRIBUTE_REQUIREMENTS, -1], [H.SANCTUM_REDUCED_GOLD_MERCHANT_COST, -1],
  [H.REDUCED_CHARGES_PER_USE, -1], [H.SLOWING_POTENCY_ON_YOU, -1], [H.BLEED_WHEN_YOU_ARE_HIT, -1],
  [H.BLEED_WHEN_YOU_ARE_HIT_BY_ATTACK, -1], [H.DAMAGE_TAKEN_WHEN_NOT_HIT_RECENTLY, -1],
  [H.FLASK_CHARGES_USED, -1], [H.CHARM_CHARGES_USED, -1], [H.IGNITE_EFFECT_ON_YOU, -1],
  [H.JEWEL_RING_RADIUS, 0], [H.ALLOCATES_NOTABLE, 0], [H.TIME_LOST_HISTORIC_JEWEL, 0],
  [H.RITUAL_TABLET_REROLL_COST, -1], [H.FEWER_ENEMIES_SURROUNDED, -1], [H.SKILL_COOLDOWN_SECONDS, -1],
  [H.MOVEMENT_SPEED_PENALTY, -1], [H.TAKE_PERCENT_BLOCKED_DAMAGE, -1], [H.INCREASED_DAMAGE_TAKEN, -1],
  [H.BLEED_DURATION_ON_YOU, -1], [H.CURSE_DURATION_ON_YOU, -1], [H.CHILL_ON_YOU, -1],
  [H.SHOCK_ON_YOU, -1], [H.RITUAL_TABLET_DEFER_COST, -1],
  // The way PoE 1 has the same stat: "reduced effect of Curses on you" is sought
  // high, and so is a waystone's "less Recovery Rate", as on a map.
  [H.CURSE_EFFECT_ON_YOU, -1], [H.POISON_DURATION_ON_YOU, -1], [H.CURSE_EFFECT_ON_MONSTERS, -1],
  [H.PLAYER_FLASK_CHARGES, -1], [H.PLAYER_RECOVERY_RATE, -1],
  // PoE 2 only, and every affix that rolls them rolls them below zero.
  [H.FASTER_CURSE_ACTIVATION, -1], [H.READIED_SPEED_PENALTY, -1], [H.AILMENT_DURATION_ON_YOU, -1],
  [H.SLOWING_POTENCY_ON_YOU_AFTER_CHARM, -1], [H.SLOWING_POTENCY_ON_YOU_RADIUS, -1],
  [H.ABYSSAL_WASTING_TO_COLD_RES, -1], [H.ABYSSAL_WASTING_TO_FIRE_RES, -1], [H.ABYSSAL_WASTING_TO_LIGHTNING_RES, -1],
  [H.CURSED_ENEMIES_CHAOS_RES, -1],
  // Less of it is better for the wearer: "-12 Physical Damage taken", "20% reduced Critical Hit Chance against you".
  [H.PHYS_TAKEN_FROM_ATTACK_HITS, -1], [H.PHYS_TAKEN_FROM_HITS, -1], [H.PHYS_TAKEN_FROM_PROJECTILES, -1],
  [H.AILMENT_EFFECT_ON_YOU, -1], [H.CORRUPTED_BLOOD_LIFE_LOSS, -1], [H.GEAR_AND_GEM_REQUIREMENTS, -1],
  [H.CRIT_CHANCE_AGAINST_YOU, -1], [H.CRIT_CHANCE_AGAINST_YOU_RADIUS, -1], [H.CRIT_CHANCE_AGAINST_YOU_CHILLED, -1],
  [H.ENEMIES_IN_STORMS_RES, -1], [H.ENEMIES_IN_PRESENCE_FIRE_RES, -1], [H.ENEMIES_IN_PRESENCE_SLOWED, -1],
  [H.ARMOUR_BREAK_TAKEN, -1], [H.DAMAGE_TAKEN_PER_ADAPTATION, -1], [H.UNDEAD_MINION_RESERVATION, -1],
  [H.SANCTUM_RESOLVE_MITIGATION, -1]
])
/**
 * Whether the trade site stores a stat the other way round from the game: it
 * keeps the number as its own wording shows it ("#% reduced Effect of Shock on
 * you" is 40, not -40), so when that wording is the game's negated one, the
 * sign flips. Checked on the live sites, 2026-12-23.
 */
export function storedInverted (matchers, tradeText) {
  const plain = t => t.replace(/\+#/g, '#').toLowerCase()
  if (!tradeText.includes('#')) return false
  return Boolean(matchers.find(m => plain(m.string) === plain(tradeText))?.negate)
}
const ALWAYS_POSITIVE = new Set([
  H.MONSTER_EFFECTIVENESS, H.LIFE_REGENERATION_PERCENT, H.DAMAGE_AS_LIFE_RECOUP_DURING_EFFECT,
  H.DAMAGE_AS_MANA_RECOUP, H.DAMAGE_AS_LIFE_RECOUP, H.ABYSSAL_WASTING_TO_COLD_RES,
  H.ABYSSAL_WASTING_TO_FIRE_RES, H.ABYSSAL_WASTING_TO_LIGHTNING_RES
])

export const OPTION_STATS = {
  [H.JEWEL_RADIUS_CHANGE]: { ref: 'Upgrades Radius to #', id: 'local_jewel_display_radius_change' },
  [H.JEWEL_RING_RADIUS]: { ref: 'Only affects Passives in # Ring', id: 'local_jewel_variable_ring_radius_value' },
  [H.ALLOCATES_NOTABLE]: { ref: 'Allocates #', id: 'mod_granted_passive_hash' },
  [H.UNIQUE_JEWEL_PLUS_LEVEL]: { ref: '# to Level of all # Skills', id: 'unique_jewel_specific_skill_level_+_level' },
  [H.DISCONNECTED_PASSIVES_AROUND_KEYSTONE]: { ref: 'Passives in Radius of # can be Allocated\nwithout being connected to your tree', id: 'local_unique_jewel_disconnected_passives_can_be_allocated_around_keystone_hash' },
  [H.TIME_LOST_HISTORIC_JEWEL]: { ref: 'Remembrancing # songworthy deeds by the line of #\nPassives in radius are Conquered by the Kalguur', id: 'local_unique_jewel_alternate_tree_seed' }
}

// Kinds of trade id our data keys stats by; the site's "augment" is our "rune".
export const MOD_TYPES = ['explicit', 'implicit', 'fractured', 'enchant', 'augment', 'desecrated', 'sanctum', 'skill', 'pseudo', 'crafted']
export const kindOf = id => id.slice(0, id.indexOf('.'))
const typeOf = id => kindOf(id) === 'rune' ? 'augment' : kindOf(id)

// ---- the game's wordings ------------------------------------------------------

/** "[Charges|Power Charge] Duration" -> "Power Charge Duration", "[Bleeding]" -> "Bleeding". */
export function plainText (s) {
  return s
    .replace(/\[([^|\]]*)\|([^\]]*)\]/g, '$2')
    .replace(/\[([^\]|]*)\]/g, '$1')
}

/** The game's value placeholder for one condition: "#", "1", "1|#", "#|-1", "!0", "10|19". */
export function placeholderOf (c) {
  if (!c) return '#'
  const lo = c.min ?? null
  const hi = c.max ?? null
  if (c.negated) return `!${lo ?? hi ?? 0}`
  if (lo === null && hi === null) return '#'
  if (lo !== null && lo === hi) return String(lo)
  return `${lo ?? '#'}|${hi ?? '#'}`
}

const VALUE_OF = { '!0': 0, '100|#': 100, '#|-100': -100, '2147483646|#': 2147483646, '101|#': 100, '#|1': 1, '99|100': 100, '10|19': 1, '10|#': 10, '15|24': 1, '99|#': 100, '5|#': 1 }

function valueOf (placeholders, hash) {
  if (!placeholders.length) return undefined
  const p = placeholders[hash === H.TIME_LOST_HISTORIC_JEWEL ? 1 : 0]
  if (p === undefined) return undefined
  if (/^-?\d+$/.test(p)) return Number(p)
  // bleed_on_hit_with_attacks_%: "# # !0" reads "Attacks cannot cause Bleeding".
  if (hash === 2055966527 && placeholders.join(' ') === '# # !0') return 0
  // current_energy_shield_%_as_elemental_damage_reduction, viper_strike_dual_wield_damage_+%_final
  if (hash === 2342939473 || hash === 4267306471) return undefined
  return VALUE_OF[p]
}

/** Handlers that write a name for the number, where the trade site has one id for all of them and is searched by the number. */
const NAMED_NUMBER = /headhunter_indexable_monster_mod_name/

/**
 * One stat description ({ ids, English: [{ condition, format,
 * index_handlers, string }] }) as our description: its hash, first stat id,
 * whether higher is better, matchers and decimal places.
 */
export function describe (entry) {
  const hash = statHash(entry.ids)
  const out = { id: entry.ids[0], hash, better: BETTER.get(hash) ?? 1 }
  let matchers = []
  let dp
  let indexed = false
  for (const v of entry.English ?? []) {
    // A gem_quality wording is a gem's quality line only, never an item's.
    if (!v.string || /table_only/.test(v.string) || v.gem_quality) continue
    const handlers = (v.index_handlers ?? []).flat().join(' ')
    if (/_index( |$)/.test(handlers)) indexed = true
    if (NAMED_NUMBER.test(handlers)) out.named = handlers.match(NAMED_NUMBER)[0]
    const placeholders = (v.condition ?? []).map(placeholderOf)
    let string = plainText(v.string)
      .replace(/\{(?:\d+)?(?::[^}]+)?\}/g, '#')
      .replace(/%\d+%/g, '#')
      .replace(/\\n/g, '\n')
      .replace(/ \n/g, '\n')
      // woke: some unique wordings break onto a new line with a space after the
      // break (Greentusk); the copy shows each part as its own line.
      .replace(/\n +/g, '\n')
      .trim()
    // A '+' before a number is part of the number when the reader reads a copy
    // ("have +30% Surpassing chance" reads as "have #% ..."), so a matcher with
    // it would never match.
    string = string.replace(/(^|\s)\+#/g, '$1#')
    const m = { string }
    const value = valueOf(placeholders, hash)
    if (value !== undefined) {
      // 100% "recovery applied instantly" is another trade stat (instant recovery).
      if (hash === H.RECOVERY_APPLIED_INSTANTLY && value === 100) continue
      m.value = value
    }
    const negate = /negate/.test(handlers) || undefined
    const p = placeholders[hash === H.TIME_LOST_HISTORIC_JEWEL ? 1 : 0]
    const override = placeholders.length && !ALWAYS_POSITIVE.has(hash) && p === '#|-1'
    if (negate || override) m.negate = hash !== H.MONSTER_EFFECTIVENESS
    if (dp === undefined && (/divide_by_one_hundred/.test(handlers) || (/per_minute_to_per_second/.test(handlers) && !string.includes('%')))) dp = true
    // Two wordings with the same text: the plain reading wins. A copy shows its
    // sign ("+5%"), so the negated twin would read a positive roll as negative
    // (1.0's "+#% to Block chance per 10% of maximum Mana you have" has a
    // negated twin for values below 0 that prints the same text).
    const same = matchers.find(x => x.string === string)
    if (same && !same.negate && m.negate && same.value === m.value) continue
    matchers = matchers.filter(x => x.string !== string)
    matchers.push(m)
  }
  out.matchers = matchers
  if (dp) out.dp = true
  if (indexed) out.indexed = true
  return out
}

/**
 * Every description, the way the join wants them: atlas and tablet first
 * (their wordings win for map and tablet stats), then every file with one
 * description per first stat id (the later file's).
 * @param files [[name, entries]] in name order
 */
export function descriptions (files) {
  const all = []
  for (const [, entries] of files) for (const e of entries) all.push(describe(e))
  const lastById = new Map()
  all.forEach((d, i) => lastById.set(d.id, i))
  const deduped = all.filter((d, i) => lastById.get(d.id) === i)
  const first = files.filter(([n]) => /^((atlas|tablet)_)?stat_descriptions$/.test(n))
    .flatMap(([, entries]) => entries.map(describe))
  return [...first, ...deduped]
}

// ---- the join -----------------------------------------------------------------

const refOf = text => text.replace(/ \(.*\)/s, '')
const tradeText = text => text.replace(/\+#%/g, '#%')
const matcherKey = m => JSON.stringify(Object.entries(m).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))
function uniqMatchers (list) {
  const out = new Map()
  for (const m of list) out.set(matcherKey(m), m)
  return [...out.values()]
}

/**
 * One fixed wording per name, worth its number, in place of the "#" no copy shows. A name two numbers share has
 * a wording for each. Neither higher nor lower is better: it's searched as exactly that number.
 */
function nameNumbers (row, head, { namedNumbers, prevStats = [] }) {
  const names = namedNumbers?.[head.named]
  const before = prevStats.find(s => s.ref === row.ref)
  if (names) row.matchers = Object.entries(names).map(([n, name]) => ({ string: row.ref.replace('#', () => plainText(name)), value: Number(n) }))
  else if (before) row.matchers = before.matchers
  row.better = 0
}

function sortMatchers (list) {
  const group = m => (!('negate' in m) && !('value' in m)) ? 0 : 'negate' in m ? 1 : 2
  return list.map((m, i) => [m, i]).sort(([a, i], [b, j]) => (group(a) - group(b)) || (a.string.length - b.string.length) || (i - j)).map(([m]) => m)
}

/** Python's sort order for refs (by code point). */
export const byRef = (a, b) => a.ref < b.ref ? -1 : a.ref > b.ref ? 1 : 0

/**
 * The stats.ndjson lines.
 * @param tradeStats [[id, text]] from the trade site, in its order
 * @param descs descriptions(files)
 * @param opts { areaStatIds: Set of game stat ids on map mods, factions: [name],
 *   advanced: { [statId]: matchers } (advanced_mod_stat_descriptions),
 *   namedNumbers: { [handler]: { [number]: name } }, prevStats: the lines being replaced }
 */
export function buildStats (tradeStats, descs, opts = {}) {
  // Last text per id wins, like a dict.
  const byId = new Map()
  for (const [id, text] of tradeStats) {
    byId.delete(id)
    byId.set(id, tradeText(text))
  }
  const rows = [...byId].map(([id, text]) => ({ id, text, ref: refOf(text), type: typeOf(id) }))
  const localLookup = new Map(rows.map(r => [r.ref, r.text]))

  // Stats without a value: grouped by ref.
  const byDesc = new Map()
  // The head (the line's game id, better and dp) is the description from the
  // file that wins (descriptions' order: stat_descriptions first), not a map
  // or skill file's, whatever the hashes' order.
  const rank = new Map()
  descs.forEach((d, i) => { if (!rank.has(d)) rank.set(d, i) })
  for (const d of descs) {
    if (!byDesc.has(d.hash)) byDesc.set(d.hash, [])
    byDesc.get(d.hash).push(d)
  }
  const groups = new Map()
  for (const r of rows) {
    if (r.id.includes('|')) continue
    let g = groups.get(r.ref)
    if (!g) groups.set(r.ref, g = { ref: r.ref, ids: {} })
    ;(g.ids[r.type] ??= []).push(r.id)
  }
  let stats = []
  for (const g of groups.values()) {
    const hashes = [...new Set(Object.values(g.ids).flat().map(id => id.split('_').pop()).filter(n => /^\d+$/.test(n)).map(Number))].sort((a, b) => a - b)
    const ids = {}
    for (const t of opts.modTypes ?? MOD_TYPES) if (g.ids[t]) ids[t === 'augment' ? 'rune' : t] = [...g.ids[t]].sort()
    const matched = hashes.flatMap(h => byDesc.get(h) ?? [])
    const local = d => d.id.startsWith('local_') ? 1 : 0
    const head = [...matched].sort((a, b) => (rank.get(a) - rank.get(b)) || (local(a) - local(b)))[0]
    const row = { ref: g.ref, hash: matched.length ? hashes : [], trade: { ids }, matchers: uniqMatchers(matched.flatMap(d => d.matchers)) }
    // A stat no description matched still reads as its trade text (below).
    row.hash = hashes
    if (head) {
      row.id = head.id
      row.better = head.better
      if (head.dp) row.dp = true
      if (head.named) nameNumbers(row, head, opts)
    } else {
      // The game's files describe no jewel radius line, but which way is better holds.
      row.better = hashes.map(h => BETTER.get(h)).find(b => b != null)
    }
    stats.push(row)
  }

  stats = dedupeMatchers(stats)

  // Timeless jewel lines ("Small Passive Skills in Radius also grant ...") read
  // by their trade wording, and by the base stat's other wordings with the
  // radius words in front: its "reduced" twin ("also grant 2% reduced Slowing
  // Potency of Debuffs on You" on a mod that only rolls negative) and its
  // plural ("also grant Charms gain 0.1 charges per Second"). The trade
  // wording stays the one matcher for its own text.
  const statByRef = new Map(stats.map(s => [s.ref, s]))
  for (const s of stats) {
    if (!(/^(Small|Notable)/.test(s.ref) && localLookup.has(s.ref))) continue
    const own = { string: localLookup.get(s.ref) }
    const radius = /^((?:Small|Notable) Passive Skills in Radius also grant )(.+)$/s.exec(s.ref)
    const base = radius && statByRef.get(radius[2])
    const more = base ? base.matchers.map(m => ({ ...m, string: radius[1] + m.string })).filter(m => m.string !== own.string) : []
    s.matchers = uniqMatchers([own, ...more])
  }

  stats.push(...optionStats(rows, opts), ...indexOptionStats(rows, byDesc))

  for (const s of stats) {
    if (opts.areaStatIds?.has(s.id)) s.fromAreaMods = true
    if (storedInverted(s.matchers, s.ref)) s.trade.inverted = true
    // Legacy of #: an option that counts (the data had it; nothing reads it yet).
    if (s.trade.option && s.hash?.[0] === H.LEGACY_OF) s.trade.count = true
  }

  // No description: the trade text is the wording (a pseudo's with a trailing space).
  const fill = new Map()
  for (const r of rows) fill.set(r.ref, [{ string: r.type === 'pseudo' ? r.text + ' ' : r.text.replace(/\n +/g, '\n') }])
  for (const s of stats) if (!s.matchers.length && fill.has(s.ref)) s.matchers = fill.get(s.ref)

  for (const { name, id } of opts.grantedSkills ?? []) {
    stats.push({ ref: `Grants Skill: ${name}`, better: 0, matchers: [{ string: `Grants Skill: ${name}` }], trade: { ids: {} }, id })
  }
  for (const name of opts.factions ?? []) {
    stats.push({ ref: `Has Logbook Faction: ${name}`, better: 0, matchers: [{ string: name }], trade: { ids: {} }, id: name.toLowerCase().replace(/ /g, '_') })
  }

  return stats.sort(byRef).map(s => {
    const out = { ref: s.ref }
    if (DP_PLACES[s.ref]) out.dp = DP_PLACES[s.ref]
    else if (s.dp) out.dp = s.dp
    out.better = s.better ?? 1
    out.matchers = sortMatchers(s.matchers)
    out.trade = s.trade
    if (s.fromAreaMods) out.fromAreaMods = true
    if (s.id !== undefined) out.id = s.id
    return out
  })
}

/** Stats sharing a wording become one stat (every id on it). */
function dedupeMatchers (stats) {
  // Union-find over refs that share any matcher.
  const parent = stats.map((_, i) => i)
  const find = i => parent[i] === i ? i : (parent[i] = find(parent[i]))
  const owner = new Map()
  stats.forEach((s, i) => {
    for (const m of s.matchers) {
      const k = matcherKey(m)
      if (owner.has(k)) parent[find(i)] = find(owner.get(k))
      else owner.set(k, i)
    }
  })
  const sets = new Map()
  stats.forEach((s, i) => {
    const r = find(i)
    if (!sets.has(r)) sets.set(r, [])
    sets.get(r).push(s)
  })
  const out = []
  for (const set of sets.values()) {
    if (set.length === 1) { out.push(set[0]); continue }
    // The first by game stat id names the merged stat, like the old data did.
    const sorted = [...set].sort((a, b) => (a.id ?? '￿') < (b.id ?? '￿') ? -1 : (a.id ?? '￿') > (b.id ?? '￿') ? 1 : 0)
    const head = sorted[0]
    const ids = {}
    for (const s of sorted) for (const [k, v] of Object.entries(s.trade.ids)) (ids[k] ??= []).push(...v)
    out.push({ ...head, hash: [...new Set(sorted.flatMap(s => s.hash))], matchers: uniqMatchers(sorted.flatMap(s => s.matchers)), trade: { ids } })
  }
  return out
}

/** The kinds the site has of a stat but not of one of its values: it refuses a search for those. */
function lacking (list) {
  const kind = r => r.type === 'augment' ? 'rune' : r.type
  const kinds = [...new Set(list.map(kind))].sort()
  const has = new Set(list.map(r => `${kind(r)}|${r.value}`))
  return value => {
    const lacks = kinds.filter(k => !has.has(`${k}|${value}`))
    return lacks.length ? { lacks } : {}
  }
}

/** Stats the trade site lists one id per value of. */
function optionStats (rows, opts) {
  const byHash = new Map()
  for (const r of rows) {
    if (!r.id.includes('|')) continue
    const [base, value] = r.id.split('|')
    const hash = Number(base.split('_').pop())
    if (!OPTION_STATS[hash]) continue
    if (!byHash.has(hash)) byHash.set(hash, [])
    byHash.get(hash).push({ ...r, base, value: Number(value) })
  }
  const out = []
  for (const [hash, list] of byHash) {
    const def = OPTION_STATS[hash]
    if (hash === H.TIME_LOST_HISTORIC_JEWEL) {
      const adv = opts.advanced?.local_unique_jewel_alternate_tree_version
      const max = Math.max(...list.map(r => r.value))
      if (adv && adv.length === max) {
        for (const r of list) {
          out.push({ ref: r.ref.split('\n')[0], id: def.id, hash: [hash], better: BETTER.get(hash), matchers: [{ string: adv[r.value - 1].string.replace(/\([^)]*\)/g, ''), advanced: adv[r.value - 1].string }], trade: { ids: { explicit: [`explicit.stat_${hash}|${r.value}`] } } })
        }
        continue
      }
    }
    const ids = {}
    const matchers = []
    const seen = new Set()
    // Notables the site lists as an explicit option (Megalomaniac's); 1.0 lists
    // some only as an anoint (enchant) option, which an explicit search never finds.
    const explicitValues = new Set(list.filter(r => r.type === 'explicit').map(r => r.value))
    const lacks = lacking(list)
    for (const r of list) {
      ;(ids[r.type === 'augment' ? 'rune' : r.type] ??= new Set()).add(r.base)
      const m = { string: r.text, value: r.value }
      if (hash === H.ALLOCATES_NOTABLE && opts.oils?.has(r.value)) m.oils = opts.oils.get(r.value)
      if (hash === H.ALLOCATES_NOTABLE && !explicitValues.has(r.value)) m.noExplicit = true
      else Object.assign(m, lacks(r.value))
      if (hash === H.UNIQUE_JEWEL_PLUS_LEVEL) m.string = m.string.replace(/\+/g, '')
      const k = JSON.stringify(m)
      if (!seen.has(k)) { seen.add(k); matchers.push(m) }
    }
    matchers.sort((a, b) => a.value - b.value)
    out.push({ ref: def.ref, id: def.id, hash: [hash], better: BETTER.get(hash) ?? 1, matchers, trade: { ids: Object.fromEntries(Object.entries(ids).map(([k, v]) => [k, [...v]])), option: true } })
  }
  return out
}

/**
 * Stats whose number picks a name from a list (a Megalomaniac-like jewel's
 * keystone, a Mage's Legacy): the trade site lists one id per name. Each name
 * reads as its own matcher; the game's advanced copy adds the list's range
 * ("Oasis(Ancestral Bond-Zealot's Oath)").
 */
const escapeRe = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

function indexOptionStats (rows, byDesc) {
  const byHash = new Map()
  for (const r of rows) {
    if (!r.id.includes('|')) continue
    const [base, value] = r.id.split('|')
    const hash = Number(base.split('_').pop())
    if (OPTION_STATS[hash]) continue
    const desc = byDesc.get(hash)?.find(d => d.indexed)
    if (!desc) continue
    if (!byHash.has(hash)) byHash.set(hash, { desc, list: [] })
    byHash.get(hash).list.push({ ...r, base, value: Number(value) })
  }
  const out = []
  for (const [hash, { desc, list }] of byHash) {
    const own = desc.matchers[0]?.string ?? '#'
    // The name each option puts in place of "#" ("Legacy of Gold" -> "Gold").
    const pattern = new RegExp('^' + own.split('#').map(escapeRe).join('(.+)') + '$')
    const nameOf = text => text.match(pattern)?.[1] ?? text
    const names = [...new Set(list.map(r => nameOf(r.text)))].sort()
    const range = `(${names[0]}-${names[names.length - 1]})`
    const ids = {}
    const matchers = []
    const seen = new Set()
    const lacks = lacking(list)
    for (const r of list) {
      ;(ids[r.type === 'augment' ? 'rune' : r.type] ??= new Set()).add(r.base)
      if (seen.has(r.value)) continue
      seen.add(r.value)
      matchers.push({ string: r.text, value: r.value, advanced: r.text + range, ...lacks(r.value) })
    }
    out.push({ ref: own === '#' ? '#' + range : own, id: desc.id, hash: [hash], better: desc.better, matchers, trade: { ids: Object.fromEntries(Object.entries(ids).map(([k, v]) => [k, [...v]])), option: true } })
  }
  return out
}

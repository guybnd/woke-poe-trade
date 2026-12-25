// Writes stats as the game's text: a skill's "Deals 6 to 32 Lightning
// Damage" from { spell_minimum_base_lightning_damage: 6, ...maximum: 32 }.
//
//   const text = await statText(game, 'skill_stat_descriptions')
//   text.lines({ number_of_chains: 4 }) -> ['Chains +4 Times']
//
// A file "include"s a more general one (skill -> active_skill_gem -> gem ->
// stat_descriptions). A stat takes the wording of the most specific file
// that describes it.
import { parseStatDescriptions } from './stat-descriptions.mjs'

// What the game does to a value before it shows it. A handler not listed here
// stops the build: add it once you know what it does.
const HANDLERS = {
  negate: v => -v,
  negate_and_double: v => -2 * v,
  double: v => 2 * v,
  invert_chance: v => 100 - v,
  multiplicative_damage_modifier: v => v + 100,
  plus_two_hundred: v => v + 200,
  times_twenty: v => v * 20,
  times_one_point_five: v => v * 1.5,
  multiply_by_four: v => v * 4,
  '30%_of_value': v => v * 0.3,
  '60%_of_value': v => v * 0.6,
  divide_by_two_0dp: v => Math.trunc(v / 2),
  divide_by_three: v => v / 3,
  divide_by_four: v => v / 4,
  divide_by_five: v => v / 5,
  divide_by_six: v => v / 6,
  divide_by_ten_0dp: v => Math.trunc(v / 10),
  divide_by_ten_1dp: v => fixed(v / 10, 1),
  divide_by_ten_1dp_if_required: v => v / 10,
  divide_by_twelve: v => v / 12,
  divide_by_fifteen_0dp: v => Math.trunc(v / 15),
  divide_by_twenty: v => v / 20,
  divide_by_twenty_then_double_0dp: v => Math.trunc(v / 20) * 2,
  divide_by_one_hundred: v => v / 100,
  // PoE 2's.
  divide_by_one_hundred_0dp: v => Math.trunc(v / 100),
  divide_by_ten_thousand_1dp: v => fixed(v / 10000, 1),
  divide_by_fifty: v => v / 50,
  one_hundred_divide_by_value: v => v ? 100 / v : 0,
  multiply_by_one_hundred: v => v * 100,
  add_one: v => v + 1,
  subtract_one: v => v - 1,
  divide_by_one_hundred_1dp: v => fixed(v / 100, 1),
  divide_by_one_hundred_2dp: v => fixed(v / 100, 2),
  divide_by_one_hundred_2dp_if_required: v => v / 100,
  divide_by_one_hundred_and_negate: v => -v / 100,
  divide_by_one_thousand: v => v / 1000,
  per_minute_to_per_second: v => roundTo(v / 60, 1),
  per_minute_to_per_second_0dp: v => Math.trunc(v / 60),
  per_minute_to_per_second_1dp: v => fixed(v / 60, 1),
  per_minute_to_per_second_2dp: v => fixed(v / 60, 2),
  per_minute_to_per_second_2dp_if_required: v => v / 60,
  'permyriad_per_minute_to_%_per_second': v => v / 6000,
  milliseconds_to_seconds: v => v / 1000,
  milliseconds_to_seconds_0dp: v => Math.trunc(v / 1000),
  milliseconds_to_seconds_1dp: v => fixed(v / 1000, 1),
  milliseconds_to_seconds_2dp: v => fixed(v / 1000, 2),
  milliseconds_to_seconds_2dp_if_required: v => v / 1000,
  deciseconds_to_seconds: v => v / 10,
  locations_to_metres: v => v / 10,
  old_leech_percent: v => v / 5,
  old_leech_permyriad: v => v / 50,
  // 1.0's: a turn rate shown as the seconds one full turn takes ("Blades orbit you every {0} seconds", 540 -> 0.67).
  degrees_per_second_to_degrees_2dp_if_required: v => v ? roundTo(360 / v, 2) : 0
}
// Handlers that turn a number into a name (a gem, a passive, an item class):
// the number is kept, as nothing the app shows uses them.
for (const h of ['canonical_stat', 'mod_value_to_item_class', 'display_indexable_support', 'display_indexable_skill', 'display_indexable_non_active_support',
  'passive_hash', 'tree_expansion_jewel_passive', 'passive_jewel_radius', 'alternate_tree_version_name', 'alternate_tree_version_keystone',
  'affliction_reward_type', 'weapon_tree_unique_base_type_name', 'shaper_apparition_ability', 'fishing_lure_type', 'fishing_hook_type',
  'pelagic_pearl_slot', 'atlas_exile_citadel_index', 'elder_guardian_index', 'minion_doubling_type',
  'ultimatum_wager_type_hash', 'mages_legacy_index', 'specific_skill', 'passive_keystone_index']) HANDLERS[h] = v => v

// Rounds as printf does: by the number's exact value, and a true half
// (1755.25) to the even digit (1755.2).
export function roundTo (v, dp) {
  // toFixed works on the exact value; only a value whose exact digits end
  // in a 5 right after the last place kept is a true half.
  const exact = Math.abs(v).toFixed(dp + 30)
  const cut = exact.indexOf('.') + 1 + dp
  if (/^50*$/.test(exact.slice(cut))) {
    const down = Number(exact.slice(0, cut).replace(/\.$/, ''))
    const last = Number(exact[cut - 1] === '.' ? exact[cut - 2] : exact[cut - 1])
    const r = last % 2 === 0 ? down : down + 10 ** -dp
    return Math.sign(v) * Number(r.toFixed(dp))
  }
  return Number(v.toFixed(dp))
}

// "4.00": a handler with a set number of places keeps them.
class Fixed { constructor (v, dp) { this.v = v; this.dp = dp } toString () { return roundTo(this.v, this.dp).toFixed(this.dp) } }
function fixed (v, dp) { return new Fixed(v, dp) }

function show (v, sign) {
  if (v instanceof Fixed) return (sign && v.v >= 0 ? '+' : '') + String(v)
  // Up to two places, without trailing zeros ("1.5", "0.33").
  return (sign && v >= 0 ? '+' : '') + String(roundTo(v, 2))
}

function fits (c, v) {
  if (c.negated) return v !== c.min
  if (c.min != null && v < c.min) return false
  if (c.max != null && v > c.max) return false
  return true
}

/**
 * The wordings of a chain of parsed files (parseStatDescriptions), most
 * general first: a stat takes the last (most specific) file's wording.
 */
export function wordings (files) {
  const byStat = new Map()
  const order = new Map()
  for (const [f, entries] of files.entries()) {
    for (const [k, e] of entries.entries()) {
      order.set(e, f * 1e6 + k)
      for (const id of e.ids) byStat.set(id, e)
    }
    // A more specific file's no_description hides the stat (a golem's
    // Character Size, a brand's base attach limit).
    for (const id of entries.hidden ?? []) if (!entries.some(e => e.ids.includes(id))) byStat.delete(id)
  }
  return {
    /** Is this stat described (shown) at all? */
    has: (id) => byStat.has(id),
    /**
     * The lines for these stats. Lines follow the order the stats are given
     * in (by each line's first stat), as the game lists a skill's stats.
     * Stats with no wording (most flags) give no line, nor does a line whose
     * stats are all 0, nor a value no wording fits.
     * @param {Record<string, number | [number, number]>} values a value, or a mod's [min, max] roll range
     * @param {{ quality?: boolean, numbers?: boolean, fileOrder?: boolean }} [opts] quality: a gem's quality line:
     *   its own wording when it has one, '#' for the value (numbers: the value itself). fileOrder: lines
     *   in the description files' order instead, as the game lists an item's
     *   mod lines (a Ruby Flask's maximum Fire Resistance before its Fire
     *   Resistance). withIds: [the line's stat ids, line] pairs. template:
     *   numbers left as "{<stat id>/<handler>...}".
     */
    lines (values, opts = {}) {
      const ids = Object.keys(values)
      const entries = new Set()
      for (const id of ids) if (byStat.has(id)) entries.add(byStat.get(id))
      const rank = (e) => opts.fileOrder ? 0 : Math.min(...e.ids.map(id => { const i = ids.indexOf(id); return i < 0 ? Infinity : i }))
      const out = []
      for (const e of [...entries].sort((a, b) => (rank(a) - rank(b)) || (order.get(a) - order.get(b)))) {
        // A stat the entry names but that isn't given counts as 0. A value
        // may be a [min, max] roll range (a mod), shown "(min-max)".
        const raw = e.ids.map(id => values[id] ?? 0)
        const lo = raw.map(v => Array.isArray(v) ? v[0] : v)
        const hi = raw.map(v => Array.isArray(v) ? v[1] : v)
        // Only the stats this entry still describes (a more specific file
        // may have taken some), and not when they are all 0.
        if (e.ids.every((id, i) => byStat.get(id) !== e || (lo[i] === 0 && hi[i] === 0))) continue
        // A quality line takes the quality wording ("{0:+d} seconds to Base
        // duration") when there is one; other lines never do. A range takes
        // the wording both its ends fit.
        // A range across a split ("1 additional Projectile" / "{0} additional
        // Projectiles", or 0 to 5% "increased") fits no wording whole: it
        // takes the one its high end fits (or else its low end: -5 to 0%
        // "reduced") rather than losing the line.
        // A table_only wording is a skill table's short label, never a tooltip line.
        const shown = e.English.filter(w => !w.table_only)
        const end = (/** @type {number[]} */ v) => shown.filter(w => w.condition.every((c, i) => fits(c, v[i])))
        const both = shown.filter(w => w.condition.every((c, i) => fits(c, lo[i]) && fits(c, hi[i])))
        const fit = both.length ? both : end(hi).length ? end(hi) : end(lo)
        const w = opts.quality ? fit.find(w => w.gem_quality) ?? fit.find(w => !w.gem_quality) : fit.find(w => !w.gem_quality)
        if (!w) continue
        const handle = (v, i) => {
          let x = v
          for (const h of w.index_handlers[i]) {
            const fn = HANDLERS[h]
            if (!fn) throw new Error(`stat text: unknown handler "${h}" on ${e.ids[i]}: add it to HANDLERS in stat-text.mjs`)
            x = fn(x instanceof Fixed ? x.v : x)
          }
          return x
        }
        const text = (i) => {
          const sign = w.format[i] === '+#'
          const a = handle(lo[i], i)
          const b = handle(hi[i], i)
          if (String(a) === String(b)) return show(a, sign)
          const [x, y] = (a instanceof Fixed ? a.v : a) <= (b instanceof Fixed ? b.v : b) ? [a, b] : [b, a]
          return `${sign && (x instanceof Fixed ? x.v : x) >= 0 ? '+' : ''}(${show(x, false)}-${show(y, false)})`
        }
        // template: each number as "{<stat id>/<handler>...}" (RePoE's quality
        // lines), the sign the wording shows kept in front unless the number is below 0.
        const plus = (i) => { const x = handle(lo[i], i); return (x instanceof Fixed ? x.v : x) >= 0 }
        const slot = (i) => `${w.format[i] === '+#' && plus(i) ? '+' : ''}{${[e.ids[i], ...w.index_handlers[i]].join('/')}}`
        const line = w.string.replace(/\{(\d+)\}/g, (_, i) => opts.template ? slot(Number(i)) : opts.quality && !opts.numbers ? '#' : text(Number(i)))
        if (line.trim()) out.push(opts.withIds ? [e.ids, line] : line)
      }
      return out
    }
  }
}

/** A stat description file of the game and the files it includes. */
export async function statText (game, name) {
  const files = []
  // PoE 2 keeps them in data/statdescriptions (its paths are lowercase).
  const path = n => game.game === 'poe2' ? `data/statdescriptions/${n}.csd`.toLowerCase() : `Metadata/StatDescriptions/${n}.csd`
  for (let n = name; n;) {
    const text = await game.text(path(n))
    files.unshift(parseStatDescriptions(text))
    n = /^include "[^"]*\/([^"/]+)\.csd"/m.exec(text)?.[1]
  }
  return wordings(files)
}

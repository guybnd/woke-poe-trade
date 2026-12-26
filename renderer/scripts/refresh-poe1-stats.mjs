// Refreshes PoE 1's stats.ndjson (public/data/en) from the game's own stat
// descriptions (scripts/game-data) and the trade site's stat list
// (pathofexile.com/api/trade/data/stats), as part of
// scripts/refresh-english-data.mjs.
//
// A refresh, not a rebuild: every line already in the file stays, with its
// ref (code, loot filters, fixtures and saved searches key on it) and the
// older wordings it reads, so last league's items still parse. On top:
// - a trade id the site lists that no line has goes onto the line its game
//   stat hash belongs to, or a new line (its game wordings as matchers, else
//   the trade text);
// - a game wording of a line's stat that no line reads yet is added;
// - an option id ("explicit.stat_3599615742|25970": a cluster jewel's
//   notable) adds its text and value to its stat's line.
// Nothing is removed or rewritten.
//
//   node scripts/refresh-poe1-stats.mjs [--trade <stats.json>] [--steam <PoE 1 install>]
//
// Lines are built with poe2-stat-build.mjs's rules (shared with PoE 2).
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { buildStats, descriptions, describe, statHash } from './poe2-stat-build.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/en/stats.ndjson')

// The PoE 1 trade site's id kinds, in the order lines list them.
export const POE1_KINDS = ['pseudo', 'explicit', 'implicit', 'imbued', 'fractured', 'enchant', 'scourge', 'crafted', 'mercenary', 'veiled', 'delve', 'ultimatum', 'sanctum', 'crucible']

// The stat description files item copies' lines come from.
export const POE1_STAT_FILES = ['active_skill_gem', 'advanced_mod', 'atlas', 'chest', 'deepwater', 'deepwater_explicit', 'deepwater_implicit', 'expedition_relic', 'gem', 'graft', 'harvest', 'heist_equipment', 'leaguestone', 'legion', 'map', 'mercenary_support', 'monster', 'necropolis', 'passive_skill', 'passive_skill_aura', 'primordial_altar', 'sanctum_relic', 'sentinel', 'stat', 'tincture', 'village']
  .map(n => n === 'stat' ? 'stat_descriptions' : `${n}_stat_descriptions`)

const hashOf = id => { const n = id.split('|')[0].split('_').pop(); return /^\d+$/.test(n) ? Number(n) : null }

// Descriptions that print one stat's number only: one stat, or others that
// every wording ignores (Perforate's "quality_display_perforate_is_gem").
// Not "Gain Unholy Might on Block for # seconds" (value 100): its "#" is the
// duration, the 100 the chance a sibling wording prints.
export function oneNumberHashes (files) {
  const out = new Set()
  for (const entries of Object.values(files)) {
    for (const e of entries) {
      const shown = new Set()
      for (const v of e.English ?? []) (v.format ?? []).forEach((f, i) => { if (f !== 'ignore') shown.add(i) })
      if (shown.size <= 1) out.add(statHash(e.ids))
    }
  }
  return out
}
const oneStat = (f, oneNumber) => Object.values(f.trade?.ids ?? {}).flat().some(id => oneNumber.has(hashOf(id)))

// The kinds the price check searches by (the rest, Crucible trees, Sanctum,
// Ultimatum, Delve and such, the file never had): ids of other kinds are left out.
export const KEPT_KINDS = new Set(['explicit', 'implicit', 'fractured', 'enchant', 'crafted', 'imbued', 'veiled'])
// Options that need no line, so the refresh doesn't ask for one:
// - what Breach grafts did ("Uses level # Falling Crystals"): since 3.30 their
//   item class is RemovedItem, and nobody has one listed;
// - "Area contains Alva": only on Valdo maps (26 Dec 2026: all 2,062 listed),
//   whose panel shows every mod by its text and doesn't search by it.
const NEEDS_NO_LINE = new Set(['implicit.pseudo_graft_skill_gem', 'explicit.stat_3187151138|3'])
const keptIds = (trade) => Object.entries(trade?.ids ?? {}).filter(([k]) => KEPT_KINDS.has(k))

// Map mods the game reworded: the old wording no longer rolls (the trade site
// still lists it for old maps), and Map mods moves a rating on it to the new
// one. Kept out so they stay gone. Same list as REWORDED in
// src/web/woke/map-mods/rules.ts (map-verdicts.test.ts fails otherwise).
const RETIRED = new Set(['Monsters reflect #% of Physical Damage', 'Monsters reflect #% of Elemental Damage'])

// A wording a new line could be read by: words, not a bare "#".
const readable = (m) => /[A-Za-z]{3}/.test(m.string)

// "#% chance to Avoid being Frozen" also reads "Avoid being Frozen" at 100%,
// a wording the game prints for the full chance (the file has always had these).
export function withFullChance (matchers) {
  const out = [...matchers]
  for (const m of matchers) {
    const r = /^#% chance to (.+)$/s.exec(m.string)
    if (!r || 'value' in m || m.negate) continue
    const string = r[1].charAt(0).toUpperCase() + r[1].slice(1)
    if (!out.some(x => x.string === string)) out.push({ string, value: 100 })
  }
  return out
}

/**
 * Fresh lines from the game and the trade site.
 * @param files { [name]: stat_translations entries } (scripts/game-data/stat-descriptions.mjs)
 * @param tradeStats [[id, text]] in the site's order
 */
// Stats only map-side mods use (areas, the atlas, the map device, charts),
// never an item's or jewel's: map mods. RePoE-shaped mods (game-sources.mjs).
export function areaOnlyStats (mods) {
  const AREA = new Set(['area', 'atlas', 'map_device', 'delve_area', 'heist_area', 'deepwater_chart', 'deepwater_border', 'map_relic'])
  const area = new Set(); const other = new Set()
  for (const m of Object.values(mods)) for (const st of m.stats ?? []) (AREA.has(m.domain) ? area : other).add(st.id)
  return new Set([...area].filter(id => !other.has(id)))
}

export function freshStats (files, tradeStats, areaStats = new Set()) {
  const list = Object.keys(files).sort().map(n => [n, files[n]])
  const advanced = {}
  for (const e of files.advanced_mod_stat_descriptions ?? []) advanced[e.ids[0]] = describe(e).matchers
  // Stats of the map stat file are map mods (fromAreaMods): refreshStats
  // leaves those to the hand-kept lines.
  const areaStatIds = new Set([...areaStats, ...(files.map_stat_descriptions ?? []).flatMap(e => e.ids)])
  return buildStats(tradeStats, descriptions(list), { advanced, modTypes: POE1_KINDS, areaStatIds, factions: [], grantedSkills: [] })
}

/**
 * @param prev the file's lines now
 * @param fresh freshStats()
 * @param tradeStats [[id, text]]: option ids are read from here
 * @param oneNumber oneNumberHashes(): stats whose every wording prints one number
 * @returns {{ lines, report }}
 */
export function refreshStats (prev, fresh, tradeStats, oneNumber = new Set()) {
  const lines = prev.map(l => structuredClone(l))
  const report = { newIds: 0, newLines: 0, newWordings: 0, newOptions: 0, sameWordsOtherStat: 0, mapModsLeft: 0, unplacedOptions: [] }
  const byId = new Map()
  const byHash = new Map()
  // Wordings by how the reader sees them: a "+" before a number is part of
  // the number, and case is folded, so "+#% Chance to Block" and "#% chance
  // to Block" are one wording and never two lines.
  // Numbers count as "#" too: the reader tries a copy's line with its numbers
  // first, so a new "Projectiles Pierce 2 additional Targets" would take
  // every quiver's "Pierce # additional Targets" with a 2.
  const wkey = (s) => s.replace(/[+-]?\d+(\.\d+)?/g, '#').replace(/[+-]#/g, '#').toLowerCase()
  const byWording = new Map()
  const byRef = new Set()
  // A wording's numbers; a line takes a new wording only with as many as its
  // own ("25% chance to gain Unholy Might on Block for 3 seconds" is another
  // stat's words, not "Gain Unholy Might on Block for # seconds").
  const holes = (s) => (s.match(/#/g) ?? []).length
  // A group line ({ resolve, stats: [...] }: one wording, two stats the
  // reader picks between) is indexed by its stats.
  const index = (line) => { for (const l of line.stats ?? [line]) indexStat(l) }
  const indexStat = (l) => {
    byRef.add(l.ref)
    for (const ids of Object.values(l.trade?.ids ?? {})) for (const id of ids) {
      byId.set(id, l)
      // An option's line ("Allocates Acrimony": stat_2954116742|25970) is one
      // value of its stat, never the stat's line.
      const h = id.includes('|') ? null : hashOf(id)
      if (h != null && !byHash.has(h)) byHash.set(h, l)
    }
    for (const m of l.matchers ?? []) {
      // The reader tries one line before two: a wording that is the first
      // line(s) of a longer one would read those lines and leave the rest
      // unread ("Denoted service of # dekhara in the akhara of Asenath" ahead
      // of its "Passives in radius are Conquered by the Maraketh"), so those
      // count as taken too.
      claim(m.string, l)
    }
  }
  const claim = (string, l) => {
    const rows = string.split('\n')
    for (let k = 1; k <= rows.length; k++) {
      const key = wkey(rows.slice(0, k).join('\n'))
      if (!byWording.has(key)) byWording.set(key, l)
    }
  }
  lines.forEach(index)

  for (const f of fresh) {
    const ids = keptIds(f.trade)
    // Option stats (one trade id per value) are the options pass's, below.
    if (!ids.length || f.trade.option) continue
    const freshMatchers = withFullChance(f.matchers ?? [])
    let target = null
    for (const [, list] of ids) for (const id of list) target ??= byId.get(id)
    for (const [, list] of ids) for (const id of list) { const h = hashOf(id); if (h != null) target ??= byHash.get(h) }
    if (!target) {
      // Map mods are hand-kept: Map mods' searches, ratings and the price
      // check's map search are built from those lines, and a new one changes
      // what an old map searches by (Valdo's maps). Map-side words count too:
      // a unique map's mods (Valdo's) are item mods in the game's tables.
      if (f.fromAreaMods || /^(Players|Monsters|Rare Monsters|Unique Monsters|Area|Map|Your Maps)\b/.test(f.ref)) { report.mapModsLeft++; continue }
      // A stat no line has yet: a new line, unless every wording is read elsewhere.
      // Not: wordings with another count of numbers than the stat's own
      // ("#% chance for Flasks to gain # Charges" is a second stat's words);
      // a copy's property lines ("Monster Level: #" would make the map's
      // header a mod); a percentage beside a plain number ("#% chance to
      // inflict Withered for # seconds"), until the trade site is checked for
      // which one it searches by (trigger-mod-rolls.test.ts).
      const matchers = freshMatchers.filter(m => !byWording.has(wkey(m.string)) && !RETIRED.has(m.string) &&
        ('value' in m ? holes(m.string) === 0 : holes(m.string) === holes(f.ref)) &&
        !/^[^:\n]+: [+-]?#/.test(m.string))
      const mixed = (s) => { const pct = s.split('#').slice(1).map(x => x[0] === '%'); return pct.length === 2 && pct[0] !== pct[1] }
      if (!matchers.length || !matchers.some(readable) || byRef.has(f.ref) || matchers.some(m => mixed(m.string))) continue
      // A flag ("Players cannot Regenerate Life") has no number to compare:
      // better 0, as the file's own flags (unique variants and Logbook area
      // mods are told apart by it).
      const better = holes(f.ref) ? (f.better ?? 1) : 0
      const line = { ref: f.ref, ...(f.dp ? { dp: f.dp } : {}), better, matchers, trade: { ids: Object.fromEntries(ids) } }
      lines.push(line)
      index(line)
      report.newLines++
      continue
    }
    // Map mod lines (fromAreaMods) stay as they are: Map mods builds its map
    // searches from their wordings, and the price check its map searches.
    if (target.fromAreaMods) continue
    // Only ids of a stat the line already searches by (a new kind: "fractured."
    // beside "explicit."). Another stat with the same words ("Monsters Poison
    // on Hit" is two stats on the trade site) would widen the line's search.
    const own = new Set(Object.values(target.trade?.ids ?? {}).flat().map(hashOf).filter(h => h != null))
    let otherStat = false
    for (const [kind, list] of ids) {
      for (const id of list) {
        if (byId.has(id)) continue
        const h = hashOf(id)
        if (h == null || !own.has(h)) { report.sameWordsOtherStat++; otherStat = true; continue }
        target.trade ??= { ids: {} }
        ;(target.trade.ids[kind] ??= []).push(id)
        byId.set(id, target)
        report.newIds++
      }
    }
    // Wordings only from a stat that is wholly this line's (a fresh line built
    // from two stats' words carries the other's wordings too), with the
    // line's count of numbers, or none with a set value.
    if (otherStat) continue
    const want = holes(target.ref)
    // A description that prints one stat's number has only that stat's words,
    // so its count of numbers can differ from the line's ref: the game prints
    // a value of 1 with its number ("Throw up to 1 additional Trap": a set
    // value of 1 on "#"; not a set 0, whose "#" is another number), and an
    // enchant line kept by its value-1 words ("Spark fires an additional
    // Projectile") also reads the plural ("Spark fires 2 additional
    // Projectiles"). Lab enchants roll several values, so their lines take
    // every wording of their one stat. The wording key above still counts
    // numbers as "#", so none of these takes another line's copies.
    const single = oneStat(f, oneNumber)
    const enchant = Object.keys(target.trade?.ids ?? {}).every(k => k === 'enchant')
    const fits = (m) => 'value' in m
      ? holes(m.string) === 0 || (single && holes(m.string) === 1 && !m.negate && m.value !== 0)
      : holes(m.string) === want || (single && enchant && holes(m.string) === 1)
    for (const m of freshMatchers) {
      if (byWording.has(wkey(m.string))) continue
      if (!fits(m)) continue
      target.matchers.push(m)
      claim(m.string, target)
      report.newWordings++
      // A flag line (better 0) that now reads a number compares it.
      if (target.better === 0 && holes(m.string) && !('value' in m)) target.better = f.better ?? 1
    }
  }

  // Options: one trade id per value of a stat (cluster notables and the like).
  // The file keeps some as a line per option (its full id, the option's text
  // as the line: "1 added passive skill is Acrimony"), others as value
  // matchers on one line: a new option follows how its stat's others are kept.
  const lineOptions = new Set()
  for (const id of byId.keys()) if (id.includes('|')) lineOptions.add(id.split('|')[0])
  for (const [id, text] of tradeStats) {
    if (!id.includes('|') || !KEPT_KINDS.has(id.split('.')[0])) continue
    const [base, raw] = id.split('|')
    if (NEEDS_NO_LINE.has(base) || NEEDS_NO_LINE.has(id)) continue
    const value = Number(raw)
    if (lineOptions.has(base)) {
      if (byId.has(id) || byWording.has(wkey(text))) continue
      const line = { ref: text, better: 1, matchers: [{ string: text }], trade: { ids: { [base.split('.')[0]]: [id] } } }
      lines.push(line)
      index(line)
      report.newOptions++
      continue
    }
    const target = byId.get(base) ?? [...byId.entries()].find(([k]) => k.split('.')[1] === base.split('.')[1])?.[1]
    if (!target) { if (report.unplacedOptions.length < 50) report.unplacedOptions.push(id); continue }
    const kind = base.split('.')[0]
    const ids = (target.trade.ids[kind] ??= [])
    if (!ids.includes(base)) { ids.push(base); byId.set(base, target); report.newIds++ }
    if ((target.matchers ?? []).some(m => m.value === value)) continue
    target.matchers.push({ string: text, value })
    report.newOptions++
  }
  return { lines, report }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const args = process.argv.slice(2)
  const opt = (k) => args.includes(k) ? args[args.indexOf(k) + 1] : undefined
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { parseStatDescriptions } = await import('../../scripts/game-data/stat-descriptions.mjs')
  const steam = opt('--steam')
  const game = await openGame('poe1', steam ? { steam } : {})
  const files = {}
  for (const n of POE1_STAT_FILES) files[n] = parseStatDescriptions(await game.text(`Metadata/StatDescriptions/${n}.csd`))
  const { gameSources } = await import('../../scripts/game-data/game-sources.mjs')
  const { mods } = await gameSources(game)
  const tradeFile = opt('--trade')
  const live = async (url) => {
    const res = await fetch(url, { headers: { 'User-Agent': 'woke-poe-trade data build' }, signal: AbortSignal.timeout(60_000) })
    if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
    return await res.json()
  }
  const trade = tradeFile ? JSON.parse(readFileSync(tradeFile, 'utf8')) : await live('https://www.pathofexile.com/api/trade/data/stats')
  const tradeStats = trade.result.flatMap(g => g.entries.map(e => [e.id, e.text]))
  if (!tradeFile && tradeStats.length < 5000) throw new Error(`The trade site's stat list looks short (${tradeStats.length}): not trusting it`)
  const prev = readFileSync(OUT, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
  const { lines, report } = refreshStats(prev, freshStats(files, tradeStats, areaOnlyStats(mods)), tradeStats, oneNumberHashes(files))
  writeFileSync(OUT, lines.map(l => JSON.stringify(l)).join('\n') + '\n')
  console.log(`patch ${game.version}: ${prev.length} -> ${lines.length} lines`, report)
  if (process.env.REFRESH_REPORT) appendFileSync(process.env.REFRESH_REPORT, report.unplacedOptions.map(id => JSON.stringify(`${id}: an option of a stat we have no line for`) + '\n').join(''))
}

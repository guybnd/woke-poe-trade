// Builds public/data/poe2/mod-tiers.json: every prefix and suffix that can
// roll on each kind of PoE 2 gear, with its tier, level, spawn weight and
// value ranges, plus the essence and desecrated mods that kind can take.
// PoE 2's price check uses it for tier labels ("T2 of 9") and craft hints
// (how likely a mod is, which essence gives it).
//
// From the game's own files (scripts/game-data/poe2-mods.mjs): which mods
// roll where (spawn tags), their levels, families, names and values (Mods),
// their wording (stat_descriptions.csd) and the essences (EssenceMods). Only
// the spawn weights come from poe2db.tw's item class pages: GGG ships PoE 2's
// weights as placeholders (1 = can roll, 0 = can't).
//
//   npm run poe2-mod-tiers            (game files from GGG's patch servers;
//                                      poe2db pages from the cache, fetching what's missing)
//   npm run poe2-mod-tiers -- --fresh (fetches every poe2db page again)
//
// Polite to poe2db: one page at a time, 2.5 s apart, each page cached in
// .poe2-mod-tiers-cache/ so a rerun reads nothing from the site. Each run
// prints what changed against the previous file and stops if tiers went
// missing (pass --accept to write anyway).
//
// Writes { v, source, built, texts, words, types, tags, aldur, classes }:
//   texts: mod lines with their ranges, "+(30-39) to maximum Life"; several
//     lines joined by a newline. words: mod names, essence names and families.
//     Rows point into both by index.
//   types: the mods each catalyst's quality raises (catalyst-types.mjs).
//   tags: [tag, texts], what each mod counts as ("fire", "critical"), as a copy lists it, and
//     elemental_damage: the ones "increased Explicit Elemental Damage Modifier magnitudes" raises.
//   aldur: [fire, cold, lightning, chaos]: a mod in each element, what an Aldur rune turns
//     the others into. Each [gen, family, level, text, name], or null. (Not `turns`: that is
//     craft-mods.json's, in another shape, and released apps read both files with one reader.)
//   classes[kind]: one kind of gear ("Helmets_str", poe2db's page name):
//     cls: the base's item class in PoE 2's data ("Helmet")
//     tag: the base tags that pick this kind among the class's ("str_armour");
//       items.ndjson lists them in the base's tags. Empty for one-kind classes.
//     mods: [gen, family, level, text, name, weight, tier, tiers, guessed?]
//       gen 1 prefix, 2 suffix. family: the mod's families joined by "+";
//       mods of one family and gen exclude each other. weight: spawn weight
//       on this kind of gear; 0 when poe2db has none (flasks, charms, jewels,
//       some weapons); guessed 1 when borrowed from the nearest tier of its
//       ladder. tier: 1 is the best (highest level) of its ladder here (gen,
//       family and mod id stem), as the game's advanced copy numbers it;
//       tiers: how many the ladder has.
//     not: [tags, rows]: a base with all these tags (comma separated) can't roll
//       these rows of mods (a fire wand: no cold spell mods); only where one does
//     essence: [gen, family, level, text, essence name]
//     alloy: [gen, family, level, text, alloy name]: the alloys' mods, the
//       same shape (only kinds an alloy goes on)
//     desecrated: [gen, family, level, text, name, tier, tiers]
//     otherworldly: the same: the desecrated mods only an Altered Collarbone
//       can bring (amulets, rings and belts)
//     pools: [gen, family, level, text, name, tier, tiers, pool]: the mods a
//       rune unlocks ("Can roll Soul modifiers"), and those the Genesis Tree
//       adds to the Rings and Belts it births ("Genesis Caster"); pool: its
//       name in words ("Soul"). The game gives them one spawn tag each, no weights.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { modText, sources } from './build-mod-tiers.mjs'
import { catalystTypes, modTags } from './catalyst-types.mjs'
import { fillWeights } from './poe2-weights.mjs'

// Mods.GenerationType: prefix and suffix.
const PREFIX = 1
const SUFFIX = 2

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/mod-tiers.json')
const CACHE = join(RENDERER, '.poe2-mod-tiers-cache')
const SITE = 'https://poe2db.tw/us/'
const UA = { 'User-Agent': 'Mozilla/5.0 (woke-poe-trade poe2-mod-tiers; cached, one page at a time)' }
const PAUSE_MS = 2500
const FRESH = process.argv.includes('--fresh')

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))

let fetched = 0
export async function page (slug) {
  const file = join(CACHE, `${slug}.html`)
  if (!FRESH && existsSync(file)) return readFileSync(file, 'utf8')
  if (fetched++) await sleep(PAUSE_MS)
  let res
  for (let attempt = 1; ; attempt++) {
    res = await fetch(SITE + slug, { headers: UA, signal: AbortSignal.timeout(120_000) })
    // Busy or rate-limited: back off and try again, a few times.
    if ((res.status === 429 || res.status >= 500) && attempt < 4) { await sleep(PAUSE_MS * 4 * attempt); continue }
    break
  }
  if (!res.ok) throw new Error(`${slug}: HTTP ${res.status}`)
  const html = await res.text()
  mkdirSync(CACHE, { recursive: true })
  writeFileSync(file, html)
  return html
}

// The first `new ModsView({...})` on the page: the item class's own mods.
export function modsView (html) {
  const at = html.indexOf('new ModsView(')
  if (at < 0) return null
  const start = at + 'new ModsView('.length
  let depth = 0
  let inStr = false
  let i = start
  for (; i < html.length; i++) {
    const c = html[i]
    if (inStr) {
      if (c === '\\') i++
      else if (c === '"') inStr = false
      continue
    }
    if (c === '"') inStr = true
    else if (c === '{') depth++
    else if (c === '}' && --depth === 0) { i++; break }
  }
  return JSON.parse(html.slice(start, i))
}

// "<span class='mod-value'>+(25<span class="ndash">—</span>39)</span> to maximum Life" -> "+(25-39) to maximum Life"
export function plain (html) {
  return String(html ?? '')
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<span class="ndash">[^<]*<\/span>/g, '-')
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&').replace(/&#39;/g, '\'').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/—/g, '-')
    .split('\n').map(l => l.trim()).filter(Boolean).join('\n')
}

// "?s=Data%5CMods%2FManaLeechLocal5" -> "ManaLeechLocal5"
export function modId (hover) {
  const s = decodeURIComponent(String(hover ?? ''))
  const at = s.lastIndexOf('/')
  return at >= 0 ? s.slice(at + 1) : ''
}

// A tier ladder's id: the mod id without its tier number ("ManaLeechLocal5",
// "LocalIncreasedPhysicalDamageReductionRatingPercent8_" -> ...Percent).
// Wording can change between tiers ("Loads an additional bolt", "Loads 2
// additional bolts"), the id stem doesn't.
export function ladderOf (id) {
  return id.replace(/[\d_]+$/, '')
}

// A mod line's wording with its numbers taken out ("(-10--5)" too).
export function template (text) {
  return text.replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

// Tier 1 is the highest level of its ladder on this kind of gear. A ladder is
// one gen and family, and within that the mods that share either their
// wording or their mod id stem: one family can hold several stats (bleed and
// poison duration are both ReducedAilmentDuration), the wording can change
// between tiers ("an additional bolt", "2 additional bolts"), and so can the
// id (rings' "of the Goliath" Strength). rows: [gen, family, level, ...];
// ladder(row) and wording(row) give the stem and the wording. The tier and
// the ladder's length are pushed onto each row; returns row -> its ladder.
export function addTiers (rows, ladder, wording) {
  const parent = rows.map((_, i) => i)
  const root = i => { while (parent[i] !== i) i = parent[i] = parent[parent[i]]; return i }
  const seen = new Map()
  rows.forEach((m, i) => {
    for (const key of [`s|${m[0]}|${m[1]}|${ladder(m)}`, `w|${m[0]}|${m[1]}|${wording(m)}`]) {
      if (seen.has(key)) parent[root(i)] = root(seen.get(key))
      else seen.set(key, i)
    }
  })
  const groups = new Map()
  rows.forEach((m, i) => {
    const r = root(i)
    if (!groups.has(r)) groups.set(r, [])
    groups.get(r).push(m)
  })
  const of = new Map()
  for (const group of groups.values()) {
    group.sort((a, b) => b[2] - a[2])
    group.forEach((m, i) => { m.push(i + 1, group.length); of.set(m, group) })
  }
  return of
}

// poe2db gives a weight as a string ("1000"). A number (1, sometimes 0) is
// its stand-in for a weight it couldn't work out for this page.
export function weightOf (dropChance) {
  return typeof dropChance === 'string' ? Number(dropChance) || 0 : null
}

// The kinds of gear, by poe2db's page names (the app's keys): the item class
// in PoE 2's data, and the base tags that pick this kind among the class's
// (armour by attribute). A jewel kind is one base. without: bases with this
// tag are another kind's. weightsFrom: a kind poe2db has no page for takes
// the weights of this one's, or of the first of these that has the mod's.
//
// The app (assets/data/poe2/mod-tiers.ts kindOf) tries a class's tagged kinds
// first, then its kind without a tag.
const ARMOUR = ['str', 'dex', 'int', 'str_dex', 'str_int', 'dex_int']
const SHIELD_CLASSES = ['Shield', 'TowerShield', 'Targe', 'CrestShield']
export const KINDS = {
  Amulets: { cls: 'Amulet' },
  Belts: { cls: 'Belt' },
  ...Object.fromEntries(ARMOUR.map(a => [`Body_Armours_${a}`, { cls: 'Body Armour', tag: `${a}_armour` }])),
  // Its page gives no weights.
  Body_Armours_str_dex_int: { cls: 'Body Armour', tag: 'str_dex_int_armour', weightsFrom: ARMOUR.map(a => `Body_Armours_${a}`) },
  ...Object.fromEntries(ARMOUR.map(a => [`Boots_${a}`, { cls: 'Boots', tag: `${a}_armour` }])),
  // The Grand pieces, named so that apps up to 2.0.6 still list the other kinds first.
  Boots_str_int_dex: { cls: 'Boots', tag: 'str_dex_int_armour', weightsFrom: ARMOUR.map(a => `Boots_${a}`) },
  Bows: { cls: 'Bow' },
  Bucklers: { cls: 'Buckler', without: 'str_dex_armour' },
  // Runemastered Venerable Defender: a str/dex buckler, which rolls str/dex armour mods.
  // Its mods are exactly the str/dex shields', so it takes their weights.
  // 1.0 has no str/dex buckler: the kind stays for 0.5's, optional.
  Bucklers_str_dex: { cls: 'Buckler', tag: 'str_dex_armour', weightsFrom: 'Shields_str_dex', optional: true },
  // Trarthan Cannon: a crossbow that rolls grenade mods.
  Cannons: { cls: 'Crossbow', tag: 'cannon', weightsFrom: 'Crossbows' },
  Charms: { cls: 'UtilityFlask' },
  Claws: { cls: 'Claw' },
  Crossbows: { cls: 'Crossbow', without: 'cannon' },
  Daggers: { cls: 'Dagger' },
  Flails: { cls: 'Flail' },
  Foci: { cls: 'Focus' },
  ...Object.fromEntries(ARMOUR.map(a => [`Gloves_${a}`, { cls: 'Gloves', tag: `${a}_armour` }])),
  Gloves_str_int_dex: { cls: 'Gloves', tag: 'str_dex_int_armour', weightsFrom: ARMOUR.map(a => `Gloves_${a}`) },
  ...Object.fromEntries(ARMOUR.map(a => [`Helmets_${a}`, { cls: 'Helmet', tag: `${a}_armour` }])),
  Helmets_str_int_dex: { cls: 'Helmet', tag: 'str_dex_int_armour', weightsFrom: ARMOUR.map(a => `Helmets_${a}`) },
  Life_Flasks: { cls: 'LifeFlask' },
  Mana_Flasks: { cls: 'ManaFlask' },
  One_Hand_Axes: { cls: 'One Hand Axe' },
  One_Hand_Maces: { cls: 'One Hand Mace' },
  One_Hand_Swords: { cls: 'One Hand Sword' },
  Quarterstaves: { cls: 'Warstaff' },
  Quivers: { cls: 'Quiver' },
  Rings: { cls: 'Ring' },
  Sceptres: { cls: 'Sceptre' },
  // 1.0 split Shield into the TowerShield, Targe and CrestShield classes (str, str/dex, str/int);
  // the app still files them all as Shield, by their tags. poe2db's pages took
  // the new class names in December 2026 (page: the slug when it isn't the kind's).
  ...Object.fromEntries([['str', 'Tower_Shields'], ['str_dex', 'Targes'], ['str_int', 'Crest_Shields']].map(([a, page]) => [`Shields_${a}`, { cls: 'Shield', classIds: SHIELD_CLASSES, tag: `${a}_armour,${a}_shield`, page }])),
  Spears: { cls: 'Spear' },
  Staves: { cls: 'Staff' },
  Talismans: { cls: 'Talisman' },
  Traps: { cls: 'TrapTool' },
  Two_Hand_Axes: { cls: 'Two Hand Axe' },
  Two_Hand_Maces: { cls: 'Two Hand Mace' },
  Two_Hand_Swords: { cls: 'Two Hand Sword' },
  Wands: { cls: 'Wand' },
  ...Object.fromEntries(['Diamond', 'Emerald', 'Ruby', 'Sapphire', 'Time-Lost Diamond', 'Time-Lost Emerald', 'Time-Lost Ruby', 'Time-Lost Sapphire']
    .map(name => [name.replace(/ /g, '_'), { cls: 'Jewel', base: name }])),
  // Prospero's Coins: prefixes without a name, and every mod of level 1.
  Coins: { cls: 'AssassinCoin', coin: true }
}

// The mod pools a rune unlocks, by spawn tag: the pool's name as the rune
// says it ("Can roll Soul modifiers") and the item classes that rune goes in.
export const POOLS = {
  soul: { name: 'Soul', classes: ['Body Armour'] },
  decay: { name: 'Decay', classes: ['Gloves'] },
  marksman: { name: 'Marksman', classes: ['Gloves'] },
  chronomancy: { name: 'Chronomancy', classes: ['Boots'] },
  berserking: { name: 'Berserking', classes: ['Helmet'] },
  destruction: { name: 'Destruction', classes: ['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff', 'TrapTool', 'Staff', 'Wand', 'Sceptre'] }
}
// The mod pools the Genesis Tree's nodes add to the Rings and Belts it births
// ("Birthed Items can roll additional Caster-related Modifiers"), by spawn
// tag. No base carries the tag: a mod is in a pool when the tag lets it roll
// on the kind and nothing else does.
export const GENESIS = {
  genesis_tree_caster: { name: 'Genesis Caster', classes: ['Ring', 'Belt'] },
  genesis_tree_minion: { name: 'Genesis Minion', classes: ['Ring', 'Belt'] }
}
// A pool's defence hybrids ("Armour and Evasion") name no spawn tag of the
// base: keep those whose defences are exactly this kind's ("str_dex_armour").
// Armour with all three (Sacrificial Regalia) takes every one: no hybrid is
// kept off it, and listings have them.
const DEFENCE = { Armour: 'str', Evasion: 'dex', EnergyShield: 'int' }
export function fitsDefences (id, tag) {
  const hybrid = /Hybrid((?:Armour|Evasion|EnergyShield)+)$/.exec(id)
  if (!hybrid || tag?.split(',').includes('str_dex_int_armour')) return true
  const want = hybrid[1].match(/Armour|Evasion|EnergyShield/g).map(d => DEFENCE[d]).join('_')
  return !!tag && tag.split(',').some(t => t === `${want}_armour`)
}

// The game's essence table holds the essences and the alloys (Runic Alloy:
// "Removes a random modifier and augments a Rare item with a new guaranteed
// modifier"), told apart by name.
const ESSENCE = /\bEssence\b/
const ALLOY = /\bAlloy$/

// Mods.Domain of the desecrated (Abyss) mods an item can reveal.
const DESECRATED_DOMAIN = 28
// The tag an Altered Collarbone gives the item for its otherworldly mods, and the
// classes it goes on. No base carries it.
const OTHERWORLDLY = { tag: 'breach_desecration', classes: ['Amulet', 'Ring', 'Belt'] }

// The weight a mod spawns with on a base with these tags: the first of its
// spawn tags the base has decides. In PoE 2 that's 1 (rolls) or 0.
const spawn = (m, tags) => { for (const w of m.spawn) if (tags.has(w.tag)) return w.weight; return 0 }

const pool = () => {
  const list = []
  const index = new Map()
  const id = (t) => {
    let i = index.get(t)
    if (i == null) { i = list.length; list.push(t); index.set(t, i) }
    return i
  }
  return { list, id }
}

/**
 * The tier file from the game's data (poe2Mods) and poe2db's weights.
 * @param {any} raw poe2Mods(game), or the same shape
 * @param {(kind: string) => Map<string, number | null> | null} [weights]
 *   mod id (or "name|level") -> weight, or null when poe2db can't say; the
 *   whole map null when there's no page. A mod not in the map has no weight.
 * @returns {{ texts: string[], words: string[], types: [string, number[]][], tags: [string, number[]][], aldur: (any[] | null)[][], classes: Record<string, any>, guessed: number, missing: string[], modIds: Record<string, string[]>, needs: Record<string, number[]> }}
 */
export function buildPoe2ModTiers (raw, weights = () => null) {
  // A gem's quality wording ("...Efficiency", not "...Efficiency of Skills") is never a mod's.
  const translations = raw.stat_translations.map(t => ({ ...t, English: t.English.filter(e => !e.gem_quality) }))
  const src = sources({ stat_translations: translations, gems: {} })
  // A Time-Lost jewel's mod grants its lines to the passives in its radius:
  // "Notable Passive Skills in Radius also grant (3-7)% increased ...".
  const lines = (m, display = m) => {
    const text = modText(src, display.stats, [], { lines: true })
    const around = m.radius && raw.radiusWording[m.radius]
    return around && text ? text.split('\n').map(l => around.replace('{0}', l)).join('\n') : text
  }
  const texts = pool()
  const words = pool()
  const types = catalystTypes('poe2')
  const tags = modTags(['elemental_damage'])
  const ladders = new Map()
  const ids = new Map()
  const all = Object.values(raw.mods)
  const affix = m => m.gen === PREFIX || m.gen === SUFFIX
  // [gen, family, level, text, name] for a prefix or suffix with wording.
  // text: a line the game shows instead of the mod's own (an essence's).
  const row = (m, name = m.name, text = lines(m), coin = false) => {
    if (!affix(m) || !(name || coin) || !text) return null
    const r = [m.gen, words.id(m.families.join('+')), m.level || 1, texts.id(text), words.id(name)]
    ladders.set(r, ladderOf(m.id))
    ids.set(r, m.id)
    types.add(r[3], m.tags)
    tags.add(r[3], m.tags)
    return r
  }
  const wording = r => template(texts.list[r[3]])
  const ladder = r => ladders.get(r)

  const classes = {}
  // Every mod id each kind can take, from any of the lists below (the explicit
  // pools build, build-poe2-explicit-pools.mjs, reads them).
  const modIds = {}
  let guessed = 0
  const missing = []
  const needs = {}
  for (const [kind, def] of Object.entries(KINDS)) {
    const want = def.tag ? def.tag.split(',') : []
    const kindBases = raw.bases.filter(b => (def.classIds ? def.classIds.includes(b.cls) : b.cls === def.cls) && (!def.base || b.name === def.base) && want.every(t => b.tags.includes(t)) && !(def.without && b.tags.includes(def.without)))
    if (!kindBases.length) { if (!def.optional) missing.push(kind); continue }
    // The kind's share of Str, Dex and Int, over all its bases.
    const sum = [0, 1, 2].map(i => kindBases.reduce((n, b) => n + (b.needs?.[i] ?? 0), 0))
    const total = sum[0] + sum[1] + sum[2]
    if (total) needs[kind] = sum.map(n => n / total)
    const tagSets = []
    for (const b of kindBases) {
      const k = `${b.domain}|${[...b.tags].sort().join(',')}`
      if (!tagSets.some(t => t.k === k)) tagSets.push({ k, domain: b.domain, tags: new Set([...b.tags, 'default']) })
    }
    const rolls = m => tagSets.some(t => spawn(m, t.tags) > 0)
    const domains = new Set(tagSets.map(t => t.domain))
    const mods = all.filter(m => domains.has(m.domain) && affix(m) && !m.essenceOnly && rolls(m)).map(m => row(m, m.name, lines(m), def.coin)).filter(Boolean)
    // A coin's are numbered from the worst, all of one level. Listed from the best.
    const ladderOfRow = def.coin ? addTiers([...mods].reverse(), wording, wording) : addTiers(mods, ladder, wording)
    if (def.coin) mods.splice(0, mods.length, ...new Set(mods.flatMap(m => ladderOfRow.get(m))))
    // Weights: poe2db's, by mod id. A mod it can't weigh borrows the nearest
    // known weight of its ladder (flagged) where the page has weights; on a
    // page without any (flasks, charms, jewels, some weapons) it's 0, unknown.
    const w = weights(kind) ?? firstWeights([def.weightsFrom ?? []].flat().map(weights))
    // The game files decide where a mod rolls: a weight poe2db gives as 0 (or
    // can't give) counts as unknown, not as "doesn't roll".
    for (const m of mods) {
      const alt = `${words.list[m[4]]}|${m[2]}`
      const known = w?.get(ids.get(m)) ?? w?.get(`${alt}|${words.list[m[1]]}`) ?? w?.get(alt)
      m.splice(5, 0, known > 0 ? known : -1)
    }
    const weighted = mods.some(m => m[5] > 0)
    for (const m of mods) {
      if (m[5] > 0) continue
      // Only poe2db's own weights: never one a row of the ladder borrowed itself.
      const kin = ladderOfRow.get(m).filter(k => k[5] > 0 && !k[8])
        .sort((a, b) => Math.abs(a[2] - m[2]) - Math.abs(b[2] - m[2]))
      if (weighted && kin.length) { m[5] = kin[0][5]; m.push(1); guessed++ } else m[5] = 0
    }
    // The bases with tags of their own that keep some of these mods off them: a
    // Volatile Wand (fire) has no_cold_spell_mods. Which rows, by those tags.
    const shared = [...tagSets[0].tags].filter(t => tagSets.every(s => s.tags.has(t)))
    const not = tagSets.map(t => [
      [...t.tags].filter(x => !shared.includes(x)).sort().join(','),
      mods.flatMap((m, i) => t.domain !== raw.mods[ids.get(m)].domain || spawn(raw.mods[ids.get(m)], t.tags) > 0 ? [] : [i])
    ]).filter(([own, off]) => own && off.length)
    // One row per essence (or alloy) and wording. Essences and alloys share
    // the game's table; each gets its own list.
    const fromTable = (named) => {
      const seen = new Set()
      // An essence worded by another mod (display) is searched by that mod's line.
      for (const e of raw.essences) if (e.display && raw.mods[e.display] && named.test(e.essence) && (def.classIds ?? [def.cls]).some(c => e.classes.includes(c))) displayIds.push(e.display)
      return raw.essences
        .filter(e => (def.classIds ?? [def.cls]).some(c => e.classes.includes(c)) && raw.mods[e.mod] && named.test(e.essence))
        // An essence whose outcomes sit on both sides (Essence of the Abyss:
        // a prefix or a suffix) gets a row for each side.
        .flatMap(e => [e.mod, ...(e.outcomes ?? [])].filter(id => raw.mods[id])
          .filter((id, i, ids) => ids.findIndex(x => raw.mods[x].gen === raw.mods[id].gen) === i)
          .map(id => row(raw.mods[id], e.essence, e.text ?? lines(raw.mods[id], raw.mods[e.display] ?? raw.mods[id]))))
        .filter(r => r && !seen.has(`${r[0]}|${r[4]}|${r[3]}`) && seen.add(`${r[0]}|${r[4]}|${r[3]}`))
    }
    const displayIds = []
    const essence = fromTable(ESSENCE)
    const alloy = fromTable(ALLOY)
    const desecrated = all.filter(m => m.domain === DESECRATED_DOMAIN && affix(m) && rolls(m)).map(m => row(m)).filter(Boolean)
    addTiers(desecrated, ladder, wording)
    const otherworldly = !OTHERWORLDLY.classes.includes(def.cls) ? [] : all
      .filter(m => m.domain === DESECRATED_DOMAIN && affix(m) && !rolls(m) && tagSets.some(t => spawn(m, new Set([...t.tags, OTHERWORLDLY.tag])) > 0))
      .map(m => row(m)).filter(Boolean)
    addTiers(otherworldly, ladder, wording)
    const pools = []
    const poolIds = [...displayIds]
    for (const [tag, p] of Object.entries(POOLS)) {
      if (!p.classes.includes(def.cls)) continue
      const own = all.filter(m => domains.has(m.domain) && affix(m) && m.spawn.some(w => w.tag === tag && w.weight > 0) && fitsDefences(m.id, def.tag)).map(m => row(m)).filter(Boolean)
      addTiers(own, ladder, wording)
      for (const r of own) { pools.push([...r, words.id(p.name)]); poolIds.push(ids.get(r)) }
    }
    for (const [tag, p] of Object.entries(GENESIS)) {
      if (!p.classes.includes(def.cls)) continue
      const own = all.filter(m => domains.has(m.domain) && affix(m) && !m.essenceOnly && !rolls(m) && tagSets.some(t => spawn(m, new Set([...t.tags, tag])) > 0)).map(m => row(m)).filter(Boolean)
      addTiers(own, ladder, wording)
      for (const r of own) { pools.push([...r, words.id(p.name)]); poolIds.push(ids.get(r)) }
    }
    modIds[kind] = [...new Set([...[...mods, ...essence, ...alloy, ...desecrated, ...otherworldly].map(r => ids.get(r)), ...poolIds])]
    classes[kind] = { cls: def.cls, tag: def.tag ?? '', mods, ...(not.length ? { not } : {}), essence, desecrated, ...(otherworldly.length ? { otherworldly } : {}), ...(pools.length ? { pools } : {}), ...(alloy.length ? { alloy } : {}) }
  }
  // Last, so the rows before keep their places.
  const aldur = (raw.turns ?? []).map(t => t.map(id => id && raw.mods[id] ? row(raw.mods[id]) : null)).filter(t => t.filter(Boolean).length > 1)
  return { texts: texts.list, words: words.list, types: types.list(), tags: tags.list(), aldur, classes, guessed, missing, modIds, needs }
}

// poe2db's weights for one kind: its page's mods by id (where the link still
// says it: since December 2026 it doesn't), by "name|level|family", and by
// "name|level" for a mod poe2db files under another id. null: no page.
export function pageWeights (html) {
  const view = html && modsView(html)
  if (!view || !Array.isArray(view.normal)) return null
  const out = new Map()
  for (const m of view.normal) {
    const w = weightOf(m.DropChance)
    const alt = `${plain(m.Name)}|${Number(m.Level) || 1}`
    const keys = [modId(m.hover), ...(m.ModFamilyList ?? []).map(f => `${alt}|${f}`), alt].filter(Boolean)
    // A mod listed twice keeps a real weight over an unknown one.
    for (const key of keys) if (!(out.get(key) > 0)) out.set(key, w)
  }
  return out
}

// The first of these kinds' weights that has the mod's; null: none has a page.
export function firstWeights (maps) {
  const all = maps.filter(Boolean)
  return all.length ? { get: key => all.map(m => m.get(key)).find(w => w > 0) } : null
}

// poe2db's weights for one kind, falling back on the previous file's own
// (not borrowed) weight of the same mod (name, level and family) where the
// page now has none: poe2db sometimes swaps a page's weights for its
// placeholders (December 2026: Shields, every sword, axe, flail and trap
// page, some weapons' Critical Hit Chance), and a rebuild shouldn't lose
// weights it had. A weight the page does give always wins.
export function keepWeights (pageMap, previous, kind) {
  const old = new Map()
  for (const r of previous?.classes?.[kind]?.mods ?? []) {
    if (!(r[5] > 0) || r[8]) continue
    const alt = `${previous.words[r[4]]}|${r[2]}`
    old.set(`${alt}|${previous.words[r[1]]}`, r[5])
    if (!old.has(alt)) old.set(alt, r[5])
  }
  if (!old.size) return pageMap
  return { get: key => pageMap?.get(key) > 0 ? pageMap.get(key) : old.get(key) }
}

// What changed between two files, per kind, by tier (gen, family, level and
// name): rows gone, rows new, and rows whose wording, tier or weight moved.
export function compare (before, after) {
  const report = { gone: [], added: [], text: [], tier: [], weight: [], essenceGone: [], essenceAdded: [], desecratedGone: [], desecratedAdded: [] }
  const rowsOf = (file, kind, part) => (file.classes[kind]?.[part] ?? []).map(r => ({ r, key: `${r[0] === 1 ? 'P' : 'S'}|${file.words[r[1]]}|${r[2]}|${file.words[r[4]]}`, text: file.texts[r[3]] }))
  for (const kind of new Set([...Object.keys(before.classes), ...Object.keys(after.classes)])) {
    const group = list => { const m = new Map(); for (const x of list) { if (!m.has(x.key)) m.set(x.key, []); m.get(x.key).push(x) } return m }
    const a = group(rowsOf(before, kind, 'mods'))
    const b = group(rowsOf(after, kind, 'mods'))
    for (const [k, xs] of a) {
      const ys = b.get(k) ?? []
      for (const x of xs) {
        // Rows sharing a key (two mods of one name and level) pair by text.
        const y = ys.find(y => y.text === x.text) ?? (xs.length === 1 && ys.length === 1 ? ys[0] : null)
        if (!y) { report.gone.push(`${kind} ${k} ${JSON.stringify(x.text)}`); continue }
        if (x.text !== y.text) report.text.push(`${kind} ${k}: ${JSON.stringify(x.text)} -> ${JSON.stringify(y.text)}`)
        if (x.r[6] !== y.r[6] || x.r[7] !== y.r[7]) report.tier.push(`${kind} ${k}: T${x.r[6]}/${x.r[7]} -> T${y.r[6]}/${y.r[7]}`)
        if (x.r[5] !== y.r[5] || Boolean(x.r[8]) !== Boolean(y.r[8])) report.weight.push(`${kind} ${k}: ${x.r[5]}${x.r[8] ? '~' : ''} -> ${y.r[5]}${y.r[8] ? '~' : ''}`)
      }
      for (const y of ys) if (!xs.some(x => x.text === y.text) && !(xs.length === 1 && ys.length === 1)) report.added.push(`${kind} ${k} ${JSON.stringify(y.text)}`)
    }
    for (const [k, ys] of b) if (!a.has(k)) for (const y of ys) report.added.push(`${kind} ${k} ${JSON.stringify(y.text)}`)
    for (const part of ['essence', 'desecrated']) {
      const ka = new Set(rowsOf(before, kind, part).map(x => `${x.key}|${x.text}`))
      const kb = new Set(rowsOf(after, kind, part).map(x => `${x.key}|${x.text}`))
      for (const k of ka) if (!kb.has(k)) report[`${part}Gone`].push(`${kind} ${k}`)
      for (const k of kb) if (!ka.has(k)) report[`${part}Added`].push(`${kind} ${k}`)
    }
  }
  return report
}

// How many tiers have a spawn weight of poe2db's own (not borrowed).
export const weighted = file => Object.values(file.classes).reduce((n, c) => n + c.mods.filter(m => m[5] > 0 && !m[8]).length, 0)

async function main () {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Mods } = await import('../../scripts/game-data/poe2-mods.mjs')
  const game = await openGame('poe2')
  const raw = await poe2Mods(game)
  const pages = new Map()
  for (const [kind, def] of Object.entries(KINDS)) {
    if (def.weightsFrom || def.coin) continue
    // A failed fetch stops the build: a kind without its page would ship with every weight unknown.
    pages.set(kind, pageWeights(await page(def.page ?? kind)))
  }
  const previous = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  const pageOf = kind => pages.get(kind) ?? firstWeights([KINDS[kind]?.weightsFrom ?? []].flat().map(k => pages.get(k)))
  const built = buildPoe2ModTiers(raw, kind => keepWeights(pageOf(kind), previous, kind))
  if (built.missing.length) throw new Error(`no bases for ${built.missing.join(', ')}: has an item class or tag changed?`)
  const file = {
    v: 1,
    source: `game files ${game.version} (scripts/game-data); spawn weights from poe2db.tw`,
    built: new Date().toISOString().slice(0, 10),
    texts: built.texts,
    words: built.words,
    types: built.types,
    tags: built.tags,
    aldur: built.aldur,
    classes: built.classes
  }

  const filled = fillWeights(file, built.needs, template, kind => !!KINDS[kind].weightsFrom)
  // Not gear: apart from it, as Craft and the search take every one of the classes for gear (apps up to 2.0.9 too).
  file.coins = file.classes.Coins
  delete file.classes.Coins

  if (previous) {
    const report = compare(previous, file)
    if (process.argv.includes('--report')) writeFileSync(process.argv[process.argv.indexOf('--report') + 1], JSON.stringify(report, null, 1))
    for (const [k, list] of Object.entries(report)) {
      console.log(`${k}: ${list.length}`)
      for (const x of list.slice(0, 6)) console.log(`  ${x}`)
    }
    if (report.gone.length > 20 && !process.argv.includes('--accept')) {
      console.error(`${report.gone.length} tiers would go missing: check the list above, or pass --accept`)
      process.exit(1)
    }
  }
  // poe2db changing its pages reads as every weight unknown, not as an error.
  if (previous && weighted(file) < weighted(previous) / 2) throw new Error(`only ${weighted(file)} tiers have a weight, ${weighted(previous)} before: have poe2db's pages changed?`)
  const rows = Object.values(file.classes).reduce((n, c) => n + c.mods.length, 0)
  if (rows < 5000) throw new Error(`only ${rows} tiers: has the game data changed shape?`)
  const out = JSON.stringify(file)
  mkdirSync(dirname(OUT), { recursive: true })
  writeFileSync(OUT, out + '\n')
  console.log(`${Object.keys(file.classes).length} kinds, ${rows} tiers, ${built.guessed} weights borrowed, ${filled} worked out, ${file.texts.length} texts, ${out.length} bytes -> ${OUT} (${fetched} poe2db pages fetched)`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) await main()

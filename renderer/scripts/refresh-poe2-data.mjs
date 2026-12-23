// Builds PoE 2's item and stat data (public/data/poe2/en) ourselves, from the
// game's own exports and the trade site, so a game patch (1.0 on Dec 11,
// WOKEPOET-736) is just a rerun and waits on no other tool (WOKEPOET-885):
//
//   node scripts/refresh-poe2-data.mjs [--check] [--offline] [--repoe [<dir>]] [--stats-only] [--no-trade-sync]
//
// 1. Reads the game's stat descriptions, base items, item classes and runes
//    from the game's own files (scripts/game-data/poe2-sources.mjs: GGG's patch
//    servers, or the Steam install with GAME_DATA_SOURCE=steam). --repoe reads
//    RePoE's copy instead (https://repoe-fork.github.io/poe2/, or a folder of
//    its files with --repoe <dir>): a cross-check for launch day, when the
//    our column layouts may not read a changed table yet.
// 2. Reads the trade site's stat, item and exchange lists (api/trade2/data),
//    or with --offline the saved ones (testing/fixtures/poe2-trade2). If the
//    live lists fail or look partial it stops: the saved ones are the old
//    game's. A run on the live lists saves them there, for the tests.
// 3. Builds stats.ndjson (poe2-stat-build.mjs) and items.ndjson
//    (poe2-item-build.mjs). A few things no export carries are kept from the
//    files being replaced: item art, a unique's fixed stats, a notable's
//    anointing emotions, which stats are waystone mods, Logbook factions and
//    the shield skills a base grants. Every shipped item line the build can't
//    make (gems a patch removed, quest items and keys the trade site doesn't
//    list, renamed bases) is kept as it was (rebuiltItems).
// 4. Rebuilds client_strings.js (build-poe2-client-strings.mjs, PoE 1's sheet
//    plus our PoE 2 lines).
// 5. Prints what changed (items and stats added, dropped and changed) to review,
//    and items with no art yet, and stops before writing if a list lost more
//    than a tenth of its lines or of the stats with the game's wording, or
//    lost an item or stat the trade site lists. The comparison includes the
//    trade sync's additions (6), so --check shows what a run writes.
// 6. Applies scripts/poe2-trade-sync.mjs (skip with --no-trade-sync): ids,
//    stats and items only the trade site lists yet; and writes the exchange
//    group file.
//
// --check builds and compares without writing anything.
//
// Before a patch's trade site opens (it serves the old game's lists until then):
// --launch-notes adds the items in GGG's published list for the patch (with
// --offline, onto the saved lines; live, onto the trade site's launch-day lists)
// (scripts/poe2-1.0-filter-notes.json: new items and the new names of renamed
// ones) to the saved item list, so new bases and gems get their lines at once;
// --items-only writes items.ndjson alone (stats stay as they are until the
// trade site's 1.0 stats are out).
//
// Every build ends with finishItems (poe2-item-build.mjs): placeholder and
// repeated lines out, a renamed item's old art, the wiki's uniques the trade
// site doesn't list yet. --finish-only runs that pass alone on items.ndjson.
//
// Then `npx vitest run test/woke/poe2-` and read every new copy in
// testing/fixtures/poe2 (test/woke/poe2-data-parity.test.ts holds every
// fixture's reading, each base's mod tier page and every rune's lines: a
// change there is a change to review).
import fs from 'fs'
import os from 'os'
import path from 'path'
import { fileURLToPath } from 'url'
import { buildSheet } from './build-poe2-client-strings.mjs'
import { buildStats, descriptions, describe, statHash } from './poe2-stat-build.mjs'
import { forReleasedApps } from './released-apps.mjs'
import { buildItems, finishItems } from './poe2-item-build.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const DATA = path.join(HERE, '../public/data')
const OUT = path.join(DATA, 'poe2/en')
const ROOT = path.join(HERE, '../..')
const REPOE = 'https://repoe-fork.github.io/poe2'
const UA = { 'User-Agent': 'woke-poe-trade poe2 data build' }

// The stat description files the item copy's lines come from (RePoE's
// stat_translations/<name>.json). Variant files are the same lines for
// another display and add nothing.
export const STAT_FILES = [
  'active_skill_gem_stat_descriptions', 'advanced_mod_stat_descriptions', 'atlas_stat_descriptions',
  'character_panel_gamepad_stat_descriptions', 'character_panel_stat_descriptions', 'chest_stat_descriptions',
  'endgame_map_stat_descriptions', 'expedition_relic_stat_descriptions', 'gem_stat_descriptions',
  'heist_equipment_stat_descriptions', 'leaguestone_stat_descriptions', 'map_stat_descriptions',
  'meta_gem_stat_descriptions', 'monster_stat_descriptions', 'passive_skill_aura_stat_descriptions',
  'passive_skill_stat_descriptions', 'primordial_altar_stat_descriptions', 'sanctum_relic_stat_descriptions',
  'sentinel_stat_descriptions', 'skill_stat_descriptions', 'stat_descriptions', 'tablet_stat_descriptions',
  'utility_flask_buff_stat_descriptions'
]
const OTHER_FILES = ['base_items', 'item_classes', 'augments', 'mods']

// Stat group strategies our reader resolves (StatGroupResolver in
// src/assets/data/interfaces.ts, _resolveTranslation in parser/stat-translations.ts).
// The build writes plain stats only; the test holds the shipped file to this.
export const KNOWN_STRATS = ['select', 'trivial-merge', 'percent-merge', 'flag-merge']

export const itemKey = (o) => `${o.namespace}:${o.name}`
export const statKeys = (o) => ('stats' in o ? o.stats : [o]).map(s => s.ref)

/** What changed between two ndjson texts, by item name or stat ref. */
export function diffData (oldText, newText, keysOf) {
  const index = (text) => {
    const out = new Map()
    for (const line of text.split(/\r?\n/)) {
      if (!line.trim()) continue
      const o = JSON.parse(line)
      for (const k of keysOf(o)) out.set(k, (out.get(k) ?? '') + JSON.stringify(o))
    }
    return out
  }
  const a = index(oldText)
  const b = index(newText)
  return {
    added: [...b.keys()].filter(k => !a.has(k)),
    dropped: [...a.keys()].filter(k => !b.has(k)),
    changed: [...b.keys()].filter(k => a.has(k) && a.get(k) !== b.get(k))
  }
}

const SOURCE_LINE = /^Built from: .*$/m
export function setSource (readme, line) {
  if (!SOURCE_LINE.test(readme)) throw new Error('README has no "Built from:" line to update')
  return readme.replace(SOURCE_LINE, `Built from: ${line}`)
}

/**
 * What the files being replaced know that no export carries, for the build
 * to keep (see the header).
 */
export function carryOver (prevStats, prevItems) {
  const oils = new Map()
  for (const s of prevStats) {
    for (const m of s.matchers ?? []) if (m.oils && m.value != null) oils.set(m.value, m.oils)
  }
  return {
    oils,
    areaStatIds: new Set(prevStats.filter(s => s.fromAreaMods && s.id).map(s => s.id)),
    factions: prevStats.filter(s => s.ref.startsWith('Has Logbook Faction: ')).map(s => s.ref.slice('Has Logbook Faction: '.length)),
    grantedSkills: prevStats.filter(s => s.ref.startsWith('Grants Skill: ') && !Object.keys(s.trade?.ids ?? {}).length)
      .map(s => ({ name: s.ref.slice('Grants Skill: '.length), id: s.id })),
    prevItems
  }
}

/** Waystone and tablet mods' stats: every "Map..." prefix and suffix the game rolls on an area. */
export function areaStatIds (mods, known) {
  const out = new Set(known)
  for (const [id, m] of Object.entries(mods)) {
    if (!id.startsWith('Map') || m.domain !== 'area' || !['prefix', 'suffix'].includes(m.generation_type)) continue
    for (const s of m.stats) out.add(s.id)
  }
  return out
}

/**
 * The saved trade item list plus a patch's new item names (each as the trade site
 * would list a base), for a build before the patch's trade site is open. Names
 * already listed are left as they are.
 * @param {Array<[string, string | null, string, unknown]>} items
 * @param {Iterable<string>} names
 * @param {(name: string) => boolean} isGem a skill or support gem (the gem group)
 */
export function withLaunchNotes (items, names, isGem) {
  const listed = new Set(items.filter(i => !i[1]).map(i => i[2]))
  const out = [...items]
  for (const name of names) {
    if (listed.has(name)) continue
    listed.add(name)
    out.push([isGem(name) ? 'gem' : 'launch', null, name, null])
  }
  return out
}

/** One item line's identity: a unique on two bases has a line for each. */
export const lineKey = o => `${o.namespace}|${o.refName ?? o.name}|${o.unique?.base ?? ''}`

/**
 * The first list's lines, each unchanged, plus the second list's lines whose
 * item (by name, and base for a unique) the first lacks, in the build's order
 * (namespace, then name). A rebuild keeps every shipped line the build can't
 * make this way: gems a patch removed (old copies still read, `gone` marks
 * them), quest items and keys the trade site doesn't list (Sevira's Signets),
 * bases a patch renamed, and lines the trade sync or the wiki added.
 */
export function addNewItems (old, built) {
  const have = new Set(old.map(lineKey))
  return [...old, ...built.filter(i => !have.has(lineKey(i)))].sort(itemOrder)
}

/** The build's item order: namespace, then name. Lines of one name sit together (the reader's index reads one run). */
export const itemOrder = (a, b) => a.namespace < b.namespace ? -1 : a.namespace > b.namespace ? 1 : a.refName < b.refName ? -1 : a.refName > b.refName ? 1 : 0

/**
 * The items file a rebuild writes: the built lines, plus every shipped line
 * whose item the build lacks, unchanged (addNewItems), then finishItems. The
 * build only makes what the trade site lists and the game's bases name, so
 * without the shipped lines a rebuild dropped removed gems, quest items and
 * renamed bases that old copies still need (1.0: 124 gems, Sevira's Signets).
 * oldFirst keeps every shipped line as it is and adds only new items (a build
 * before a patch's trade site opens).
 */
export function rebuiltItems (built, old, finish, { oldFirst = false } = {}) {
  return finishItems(oldFirst ? addNewItems(old, built) : addNewItems(built, old), finish)
}

/**
 * Items the trade site lists (api/trade2/data/items) that have no line: a
 * unique by name and base, anything else by name. A rebuild that loses one
 * isn't written.
 * @param {Array<[string, string | null, string, unknown]>} tradeItems
 */
export function lostTradeItems (items, tradeItems) {
  const known = new Set(items.flatMap(i => i.namespace === 'UNIQUE'
    ? [`${i.name}|${i.unique?.base}`, `${i.refName}|${i.unique?.base}`]
    : [i.name, i.refName]))
  const out = new Set()
  for (const [, name, type, disc] of tradeItems) {
    // A variant keyed by an internal name, and placeholders with no letters.
    if (disc && !name) continue
    const key = name ? `${name}|${type}` : type
    if (!known.has(key) && /[a-z]/i.test(name ?? type)) out.add(name ? `${name} (${type})` : type)
  }
  return [...out]
}

/**
 * Shipped stat lines the rebuild lost while the trade site still lists one of
 * their ids (a stat whose ids the site dropped may go). Option stats the
 * site splits per value ("explicit.stat_1|3") count by their base id too. A
 * line reworded by a patch isn't lost: another line carries its live ids.
 * @param {Array<[string, string]>} tradeStats
 */
export function lostStats (before, after, tradeStats) {
  const live = new Set(tradeStats.flatMap(([id]) => [id, id.split('|')[0]]))
  const have = new Set(after.flatMap(statKeys))
  const idsOf = s => ('stats' in s ? s.stats : [s]).flatMap(st => Object.values(st.trade?.ids ?? {}).flat())
  const afterIds = new Set(after.flatMap(idsOf))
  const isLive = id => live.has(id) || live.has(id.split('|')[0])
  return before.filter(s => !statKeys(s).some(k => have.has(k)))
    .filter(s => idsOf(s).some(id => isLive(id) && !afterIds.has(id)))
    .map(s => statKeys(s).join(' / '))
}

/** Everything the build reads, built into the two files' lines. */
export function buildAll (src, opts = {}) {
  const files = STAT_FILES.filter(n => src.statFiles[n]).map(n => [n, src.statFiles[n]])
  const descs = descriptions(files)
  const advanced = {}
  for (const e of src.statFiles.advanced_mod_stat_descriptions ?? []) advanced[e.ids[0]] = describe(e).matchers
  const keep = src.carry
  const stats = buildStats(src.trade.stats, descs, {
    advanced,
    oils: keep.oils,
    areaStatIds: areaStatIds(src.mods, keep.areaStatIds),
    factions: keep.factions,
    grantedSkills: keep.grantedSkills
  })
  if (opts.statsOnly) return { stats, items: null }
  // Every game stat id to its line's trade hash, for runes' stats: a line
  // merged from several descriptions keeps one id, but each id's hash is there.
  const statHashes = new Map()
  for (const [, entries] of files) for (const e of entries) for (const id of e.ids) if (!statHashes.has(id)) statHashes.set(id, statHash(e.ids))
  const items = buildItems({
    tradeItems: src.trade.items,
    tradeStatic: src.trade.static,
    baseItems: src.baseItems,
    itemClasses: src.itemClasses,
    augments: src.augments,
    stats,
    statHashes,
    prev: keep.prevItems
  })
  return { stats, items }
}

/** What finishItems reads besides the build: renames (filter-names.json), the
 *  wiki's uniques, the game's flasks and charms (item-text.json), which gems the game (gem-levels.json, from its files)
 *  and the trade site (the trade sync's saved list) still have, and which base and
 *  unique names the game (filter-names.json, scripts/poe2-unique-names.json) and
 *  the trade site (its item and exchange lists: `live`, else the saved ones) still have.
 * @param {{ items: any[], static: any[] }} [live] the lists the build read: an item new on them isn't gone */
export function finishSources (live) {
  const read = f => JSON.parse(fs.readFileSync(path.join(DATA, 'poe2', f), 'utf8'))
  const tradeFile = path.join(ROOT, 'testing/fixtures/poe2-trade2/items.json')
  const trade = live ? live.items : fs.existsSync(tradeFile) ? JSON.parse(fs.readFileSync(tradeFile, 'utf8')) : []
  const staticFile = path.join(ROOT, 'testing/fixtures/poe2-trade2/static.json')
  const tradeStatic = live ? live.static : fs.existsSync(staticFile) ? JSON.parse(fs.readFileSync(staticFile, 'utf8')) : []
  const uniquesFile = path.join(ROOT, 'renderer/scripts/poe2-unique-names.json')
  const filterNames = read('filter-names.json')
  return {
    renamed: filterNames.renamed ?? {},
    names: {
      gameBases: new Set(filterNames.bases ?? []),
      gameUniques: new Set(fs.existsSync(uniquesFile) ? JSON.parse(fs.readFileSync(uniquesFile, 'utf8')).names : []),
      tradeTypes: new Set(trade.map(r => r[2])),
      tradeUniques: new Set(trade.filter(r => r[1]).map(r => r[1])),
      staticTexts: new Set(tradeStatic.map(r => r[2])),
      staticIds: new Set(tradeStatic.map(r => r[1]))
    },
    wikiUniques: read('uniques.json').uniques ?? {},
    flasks: read('item-text.json').flasks ?? {},
    gems: {
      game: new Set(Object.keys(read('gem-levels.json').gems ?? {})),
      trade: new Set(trade.filter(r => r[0] === 'gem').map(r => r[2] ?? r[3]))
    }
  }
}

const readLines = text => text.split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const toNdjson = lines => lines.map(l => JSON.stringify(l)).join('\n') + '\n'

/** The same files as RePoE's, from the game itself (scripts/game-data). */
async function readGame (statsOnly) {
  // Loaded here, not at the top: the tests import this file without the
  // game reader's packages (npm ci --prefix scripts/game-data).
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Sources, poe2StatFiles } = await import('../../scripts/game-data/poe2-sources.mjs')
  const game = await openGame('poe2')
  const source = `the game's files (${game.version})`
  // Only the stat description files (text, no dat tables): the waystone mod
  // stats come from the file being replaced.
  if (statsOnly) return { statFiles: await poe2StatFiles(game, STAT_FILES), mods: {}, source }
  return { ...await poe2Sources(game, STAT_FILES), source }
}

async function readRepoe (dir) {
  const cache = dir ?? path.join(os.tmpdir(), 'woke-repoe-poe2')
  fs.mkdirSync(path.join(cache, 'stat_translations'), { recursive: true })
  const get = async (rel) => {
    const file = path.join(cache, rel + '.json')
    if (dir) return JSON.parse(fs.readFileSync(file, 'utf8'))
    const res = await fetch(`${REPOE}/${rel}.min.json`, { headers: UA, signal: AbortSignal.timeout(180_000) })
    if (!res.ok) throw Object.assign(new Error(`RePoE ${rel}: HTTP ${res.status}`), { status: res.status })
    const text = await res.text()
    const json = JSON.parse(text)
    fs.writeFileSync(file, text)
    return json
  }
  const statFiles = {}
  for (const n of STAT_FILES) {
    try {
      statFiles[n] = await get(`stat_translations/${n}`)
    } catch (e) {
      // A file the game dropped (404): its lines are in another one. Any other
      // failure would quietly turn its stats' wordings into the trade text.
      if (e.status !== 404) throw e
      console.warn(`RePoE stat_translations/${n}: ${e.message}, skipped`)
    }
  }
  if (!statFiles.stat_descriptions?.length) throw new Error('RePoE has no stat_descriptions: not building without it')
  const [baseItems, itemClasses, augments, mods] = await Promise.all(OTHER_FILES.map(get))
  return { statFiles, baseItems, itemClasses, augments, mods, source: `RePoE (${dir ? 'a saved copy' : REPOE})` }
}

async function readTrade () {
  const sync = await import('../../scripts/poe2-trade-sync.mjs')
  if (process.argv.includes('--offline')) return sync.readSnapshot()
  // No quiet fallback: the saved lists are the old game's, and a build on them
  // misses every new stat and item. Rerun later, or pass --offline on purpose.
  try {
    return await sync.readLive()
  } catch (e) {
    throw new Error(`trade site: ${e.message}. Rerun when it answers, or pass --offline to build on the saved lists (testing/fixtures/poe2-trade2)`)
  }
}

function arg (name) {
  const i = process.argv.indexOf(name)
  return i === -1 ? undefined : process.argv[i + 1]
}

function list (label, keys) {
  if (!keys.length) return
  console.log(`  ${label} (${keys.length}): ${keys.slice(0, 25).join(' | ')}${keys.length > 25 ? ' | …' : ''}`)
}

async function main () {
  const check = process.argv.includes('--check')
  if (process.argv.includes('--finish-only')) {
    const file = path.join(OUT, 'items.ndjson')
    const text = fs.readFileSync(file, 'utf8')
    const after = toNdjson(finishItems(readLines(text), finishSources()))
    const d = diffData(text, after, o => [itemKey(o)])
    console.log(`items.ndjson: ${readLines(text).length} -> ${readLines(after).length} lines`)
    list('added', d.added)
    list('dropped', d.dropped)
    list('changed', d.changed)
    if (!check) fs.writeFileSync(file, after)
    return
  }
  const before = {
    stats: fs.readFileSync(path.join(OUT, 'stats.ndjson'), 'utf8'),
    items: fs.readFileSync(path.join(OUT, 'items.ndjson'), 'utf8')
  }
  const repoeDir = arg('--repoe')
  // --stats-only: stats.ndjson alone, from the game's stat descriptions (text
  // files). For a patch day when our column layouts don't read a
  // changed table yet (1.0: BaseItemTypes), so items can't be built, but the
  // trade site lists new stats: without this they read only by the trade
  // site's wording, never a negated one ("Lose #% of your maximum Mana when
  // you Block" is "Recover #% ..." negated).
  const statsOnly = process.argv.includes('--stats-only')
  if (statsOnly && (process.argv.includes('--repoe') || process.argv.includes('--items-only') || process.argv.includes('--launch-notes'))) throw new Error('--stats-only reads the game files alone, without --repoe, --items-only or --launch-notes')
  const src = process.argv.includes('--repoe') ? await readRepoe(repoeDir?.startsWith('--') ? undefined : repoeDir) : await readGame(statsOnly)
  console.log(`game data: ${src.source}`)
  const trade = await readTrade()
  // What the site lists, before --launch-notes adds the patch's names: every one needs a line.
  const tradeListed = trade.items
  if (process.argv.includes('--launch-notes')) {
    const notes = JSON.parse(fs.readFileSync(path.join(HERE, 'poe2-1.0-filter-notes.json'), 'utf8'))
    // Renames found by base id (filter-names.json, built from the same tables) too: GGG's
    // post misses some (Elemental Armament III is Elemental Confluence by its id).
    const byId = JSON.parse(fs.readFileSync(path.join(DATA, 'poe2/filter-names.json'), 'utf8')).renamed ?? {}
    const names = [...Object.values(notes.newItems).flat(), ...Object.values(notes.renamed), ...Object.values(byId)]
    const gems = new Set(Object.values(src.baseItems).filter(b => b.tags?.includes('gem') && !/^Uncut /.test(b.name)).map(b => b.name))
    trade.items = withLaunchNotes(trade.items, names, n => gems.has(n))
  }
  const itemsOnly = process.argv.includes('--items-only')
  const built = buildAll({ ...src, trade, carry: carryOver(readLines(before.stats), readLines(before.items)) }, { statsOnly })
  const { stats } = built
  // Before the trade site opens (--launch-notes --offline): every line of the
  // file stays as it is, and only the patch's new names are added. Otherwise
  // every line is built afresh from the site's lists, and a line the build
  // lacks is kept as it was (see rebuiltItems).
  const oldFirst = process.argv.includes('--launch-notes') && process.argv.includes('--offline')
  const items = statsOnly ? readLines(before.items) : rebuiltItems(built.items, readLines(before.items), finishSources(trade), { oldFirst })
  // The trade sync's additions (option stats split per value, uniques, exchange
  // tags) before the comparison, so the lines below are what gets written.
  if (!process.argv.includes('--no-trade-sync')) {
    const sync = await import('../../scripts/poe2-trade-sync.mjs')
    const report = { ...sync.compare(trade, stats, items), ...sync.compareStatic(trade.static ?? [], items) }
    sync.apply(report, stats, items)
    sync.applyStatic(report, items)
    // The sync appends its uniques: back into order, next to their name's other lines.
    items.sort(itemOrder)
  }

  // Build everything before writing anything, so a failure leaves the files as they were.
  const after = { stats: toNdjson(forReleasedApps(stats, readLines(before.stats))), items: toNdjson(items) }
  let shrunk = false
  for (const [file, keysOf] of itemsOnly ? [['items', itemKey]] : [['stats', statKeys], ['items', itemKey]]) {
    const d = diffData(before[file], after[file], o => [].concat(keysOf(o)))
    const n = (t) => t.split('\n').length - 1
    console.log(`${file}.ndjson: ${n(before[file])} -> ${n(after[file])} lines`)
    list('added', d.added)
    list('dropped', d.dropped)
    list('changed', d.changed)
    if (n(after[file]) < n(before[file]) * 0.9) shrunk = true
  }
  // Stat lines come from the trade list, so lost wordings don't drop lines:
  // count the lines the game's descriptions matched (they have its stat id).
  const described = text => readLines(text).filter(s => s.id && s.matchers?.length).length
  console.log(`stats with the game's wording: ${described(before.stats)} -> ${described(after.stats)}`)
  if (!itemsOnly && described(after.stats) < described(before.stats) * 0.9) shrunk = true
  // Nothing the trade site lists may go: an item it lists with no line, or a
  // stat line lost while the site still lists its id.
  // --stats-only writes no items, and the sync only adds uniques: a new base there waits for a full run.
  const lostItems = statsOnly ? [] : lostTradeItems(items, tradeListed)
  const lost = itemsOnly ? [] : lostStats(readLines(before.stats), stats, trade.stats)
  list('LOST items the trade site lists', lostItems)
  list('LOST stats the trade site lists', lost)
  if (lostItems.length || lost.length) shrunk = true
  // No export has art for an item the old file didn't: it shows no icon until
  // it's listed (the trade site's bulk list gives currency theirs;
  // build-poe2-item-art.mjs takes poe.ninja's too, and a rerun keeps them).
  list('items with no art', items.filter(i => i.icon === '%NOT_FOUND%').map(i => `${i.namespace}:${i.name}`))
  const sheet = buildSheet(fs.readFileSync(path.join(DATA, 'en/client_strings.js'), 'utf8'), fs.readFileSync(path.join(OUT, 'client_strings.js'), 'utf8'))
  // A guard that would refuse a run fails --check too, for scripts.
  if (check) { if (shrunk) process.exitCode = 1; return }
  if (shrunk) throw new Error('a list lost more than a tenth of its lines or game wordings, or lost lines the trade site lists: not writing (read the lines above)')

  if (!statsOnly) fs.writeFileSync(path.join(OUT, 'items.ndjson'), after.items)
  if (itemsOnly) { console.log('written: items.ndjson'); return }
  fs.writeFileSync(path.join(OUT, 'stats.ndjson'), after.stats)
  fs.writeFileSync(path.join(OUT, 'client_strings.js'), sheet)
  const readme = path.join(DATA, 'poe2/README.md')
  const today = new Date().toISOString().slice(0, 10)
  fs.writeFileSync(readme, setSource(fs.readFileSync(readme, 'utf8'), `${src.source} and the trade site's lists, ${today}.`))
  console.log(`written: stats.ndjson, ${statsOnly ? '' : 'items.ndjson, '}client_strings.js, README.md`)

  // From the same replies the build read, so the offline tests hold the data to
  // the lists it was made with. The saved lists (--offline) have no groups.
  if (process.argv.includes('--no-trade-sync') || !trade.groups) return
  const { writeSnapshot } = await import('../../scripts/poe2-trade-sync.mjs')
  const { writeGroups } = await import('../../scripts/poe2-exchange-groups.mjs')
  writeSnapshot({ ...trade, items: tradeListed })
  writeGroups(trade.groups, trade.static)
  console.log('written: exchange-groups.json, the saved trade lists')
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1] ?? '')) {
  main().catch(e => { console.error(e); process.exit(1) })
}

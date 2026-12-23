// PoE 2's trade site lists, kept in step with our PoE 2 stat and item data
// (renderer/public/data/poe2/en). A price check search names each mod by the
// trade stat id our data gives it, and the trade site refuses (or quietly
// matches nothing for) an id it doesn't list. This compares the two:
//
// - our stat ids the trade site doesn't list (an option stat such as
//   "Allocates #" counts when the site lists its per-option ids, which
//   poe2-trade.ts searches by)
// - option values of ours with no per-option id on the site
// - trade stats we have no id for: a text we already read (the id is added to
//   that stat) or a new text (a new stat)
// - trade items (uniques, bases, currency) we don't know by name
// - bulk exchange entries (/data/static) for an item of ours with no trade tag:
//   the price check searches an item by its tag on the exchange (Idol of
//   Estazunti, the Wombgifts, the Gazes). Entries we have no item for are
//   only listed: adding an item needs more than a name.
//
//   node scripts/poe2-trade-sync.mjs check      read the live lists, report
//   node scripts/poe2-trade-sync.mjs apply      the same, then add the missing
//                                               ids, stats and items to our data
//   node scripts/poe2-trade-sync.mjs snapshot   save the live lists for the
//                                               offline test (poe2-trade-sync.test.ts)
//   node scripts/poe2-trade-sync.mjs probe      search each option stat both ways
//                                               and check POE2_OPTION_BY_ID
//   add --offline to check or apply to read the saved lists instead
//   add --trust when the live lists really lost a group or a tenth of one:
//                                               without it that stops the run
//
// After `apply`, run `snapshot` too and commit both: the test then holds the
// data to the lists it was synced with.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { writeGroups } from './poe2-exchange-groups.mjs'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const DATA = path.join(ROOT, 'renderer/public/data/poe2/en')
export const SNAPSHOT = path.join(ROOT, 'testing/fixtures/poe2-trade2')
const API = 'https://www.pathofexile.com/api/trade2/data'
const UA = 'woke-poe-trade data check (github.com/guybnd/woke-poe-trade)'

// The stat group an id belongs to, as our data keys it: "rune.stat_1" is a
// "rune" id though the site calls its kind "augment".
export const groupOf = id => id.slice(0, id.indexOf('.'))
// The per-option id's base: "explicit.stat_3891355829|2" -> "explicit.stat_3891355829".
export const baseOf = id => id.split('|')[0]

// Trade texts mark the item kind a stat is local to; our matchers don't.
const LOCAL_TAG = / \((Local|Global|Shields|Staves|Maps|Jewel|Charms?|Flasks?|Tablets|Gold Piles|Implicit)\)$/
// Our matchers carry no sign on a rolled number ("+#" reads as "#").
export const matcherText = text => text.replace(LOCAL_TAG, '').trim().replace(/\+#/g, '#')

// Just what the compare reads, so the snapshot stays small.
export function compactStats (groups) {
  return groups.flatMap(g => g.entries.map(e => [e.id, e.text]))
}
export function compactItems (groups) {
  return groups.flatMap(g => g.entries.map(e => [g.id, e.name ?? null, e.type, e.disc ?? null]))
}
// [group, id, text, image?]; the group headings ("sep") left out. The image
// is a new item's art for the data build (refresh-poe2-data.mjs).
export function compactStatic (groups) {
  return groups.flatMap(g => g.entries.filter(e => e.text && e.id && e.id !== 'sep').map(e => e.image ? [g.id, e.id, e.text, e.image] : [g.id, e.id, e.text]))
}

// Exchange groups whose entries aren't one item each: a waystone is searched
// as an item (its mods matter), its exchange entry picked by tier in
// map-exchange.ts, so it keeps no tag. Lineage supports left the exchange in
// 1.0: the site lists the group empty and its exchange refuses their tags
// ("No valid exchange `want` tags", 17 Dec 2026), so they're searched as items.
// The saved names still fill the Market's list (keepEmptyGroups).
export const STATIC_SKIPPED = new Set(['Waystones', 'LineageSupportGems'])

// Our items with no trade tag that the exchange lists by name, and exchange
// entries we have no item for.
export function compareStatic (entries, itemLines) {
  const byName = new Map()
  for (const i of itemLines) {
    // Uniques aren't on the exchange; gems (lineage supports) are.
    if (i.namespace === 'UNIQUE' || !i.name) continue
    if (!byName.has(i.name)) byName.set(i.name, [])
    byName.get(i.name).push(i)
  }
  const missingTags = []
  const unknownStatic = []
  for (const [group, id, text] of entries) {
    if (STATIC_SKIPPED.has(group)) continue
    const ours = byName.get(text)
    if (!ours) unknownStatic.push({ group, tag: id, name: text })
    else if (!ours.some(i => i.tradeTag)) missingTags.push({ group, tag: id, name: text })
  }
  return { missingTags, unknownStatic }
}

// Gives each item compareStatic found untagged its exchange tag.
export function applyStatic (found, itemLines) {
  let n = 0
  for (const { tag, name } of found.missingTags) {
    for (const i of itemLines) {
      if (i.namespace !== 'UNIQUE' && i.name === name && !i.tradeTag) { i.tradeTag = tag; n++ }
    }
  }
  return n
}

const statsOf = lines => lines.flatMap(s => s.stats ?? [s])
const idsOf = s => Object.values(s.trade?.ids ?? {}).flat()

export function compare (trade, statLines, itemLines, optionById = []) {
  const live = new Map(trade.stats)
  // Bases the site splits into per-option ids.
  const optionBases = new Set(trade.stats.filter(([id]) => id.includes('|')).map(([id]) => baseOf(id)))
  const stats = statsOf(statLines)
  const ours = new Set(stats.flatMap(idsOf))
  const report = { deadIds: [], deadOptions: [], missingIds: [], newStats: [], missingItems: [], staleNames: [], unlistedOptionIds: [] }

  for (const s of stats) {
    for (const id of idsOf(s)) {
      if (live.has(id)) continue
      if (s.trade?.option && optionBases.has(id)) continue
      report.deadIds.push({ id, ref: s.ref })
    }
    // An option stat: each value it reads needs an id of its own on the site,
    // of some kind. Not every kind lists every option (no crafted "Upgrades
    // Radius to Large" exists), but a value no kind lists is one the site
    // renumbered or dropped.
    if (!s.trade?.option) continue
    const bases = idsOf(s).filter(id => optionBases.has(id))
    if (!bases.length) continue
    for (const m of s.matchers) {
      if (m.value == null || bases.some(id => live.has(`${id}|${m.value}`))) continue
      report.deadOptions.push({ id: bases[0], value: m.value, text: m.string })
    }
  }

  // Our texts, for a trade stat we have no id for. A matcher worth a fixed
  // value (an option, or a 100% chance read without its number) isn't the
  // stat's own wording.
  const byText = new Map()
  for (const s of stats) {
    if (s.trade?.option) continue
    for (const m of s.matchers) {
      const t = m.string.trim()
      if (m.value == null && !byText.has(t)) byText.set(t, s)
    }
  }
  const optionIds = new Set(stats.filter(s => s.trade?.option).flatMap(idsOf))
  for (const [id, text] of trade.stats) {
    if (ours.has(id)) continue
    // A per-option id of an option stat of ours: searched by its base.
    if (id.includes('|') && optionIds.has(baseOf(id))) continue
    const t = matcherText(text)
    const known = byText.get(t)
    if (known) report.missingIds.push({ id, ref: known.ref, stat: known })
    else report.newStats.push({ id, text: t })
  }

  // A unique by name and base: one on two bases ("Reverie" on Shaman Mantle
  // and Runemastered Shaman Mantle) needs a line for each, or the price check
  // can't read it on the other.
  const known = new Set(itemLines.flatMap(i => i.namespace === 'UNIQUE'
    ? [`${i.name}|${i.unique?.base}`, `${i.refName}|${i.unique?.base}`]
    : [i.name, i.refName]))
  const seen = new Set()
  for (const [group, name, type, disc] of trade.items) {
    // A variant keyed by an internal name ("43432"), not a name of its own.
    if (disc && !name) continue
    const key = name ? `${name}|${type}` : type
    if (known.has(key) || seen.has(key) || !/[a-z]/i.test(name ?? type)) continue
    seen.add(key)
    report.missingItems.push({ group, name: name ?? type, base: name ? type : null })
  }

  // A unique whose refName (the name an English search sends) isn't the name
  // it shows, where the site lists it by the shown name and not the refName:
  // the search finds nothing (The Road Warrior searched as "The Immortan" after
  // 1.0). The fix is in poe2-item-build.mjs UNIQUE_RENAMES.
  const listed = new Set(trade.items.filter(([, name]) => name).map(([, name, type]) => `${name}|${type}`))
  const stale = new Set()
  for (const i of itemLines) {
    if (i.namespace !== 'UNIQUE' || i.refName === i.name) continue
    const key = `${i.refName}|${i.unique?.base}`
    if (listed.has(key) || !listed.has(`${i.name}|${i.unique?.base}`) || stale.has(key)) continue
    stale.add(key)
    report.staleNames.push({ name: i.name, refName: i.refName, base: i.unique?.base })
  }

  // Warnings only: per-option ids a search could send for a kind the site
  // lists no such option of. poe2-trade.ts names these stats' options by id,
  // and the site fails a search on an id it doesn't list. Most are mods no one
  // has listed yet (a desecrated "Upgrades Radius to Very Large").

  for (const s of stats.filter(s => s.trade?.option)) {
    for (const id of idsOf(s)) {
      if (!optionById.includes(id.slice(id.indexOf('.') + 1))) continue
      for (const m of s.matchers) {
        if (m.value != null && !live.has(`${id}|${m.value}`)) report.unlistedOptionIds.push({ id: `${id}|${m.value}`, text: m.string })
      }
    }
  }
  return report
}

export const problemCount = r =>
  r.deadIds.length + r.deadOptions.length + r.missingIds.length + r.newStats.length + r.missingItems.length + (r.staleNames?.length ?? 0) + (r.missingTags?.length ?? 0)

// Wordings the game's own item copy uses that neither EE2 nor trade2 lists,
// added to the stat by ref on every apply (a data refresh would drop a hand
// edit). Each was seen on a real copy in testing/fixtures/poe2.
export const GAME_WORDINGS = [
  // RareMap.txt: "+26(26-30)% to Monster Critical Damage Bonus" (poe2db's wording too).
  { ref: 'Monsters have #% Critical Damage Bonus', string: '#% to Monster Critical Damage Bonus' }
]

export function addGameWordings (statLines) {
  let n = 0
  for (const { ref, string } of GAME_WORDINGS) {
    const stat = statLines.flatMap(s => s.stats ?? [s]).find(s => s.ref === ref)
    if (!stat || stat.matchers.some(m => m.string === string)) continue
    stat.matchers.push({ string })
    n++
  }
  return n
}

// Adds what compare found missing: ids to the stats that read their text, a
// stat per new text (every kind's id on one stat), an item per new name. Dead
// ids are only reported: a stat losing its id is a call to make by hand.
export function apply (report, statLines, itemLines) {
  for (const { id, stat } of report.missingIds) {
    const list = (stat.trade.ids[groupOf(id)] ??= [])
    if (!list.includes(id)) list.push(id)
  }
  const added = new Map()
  for (const { id, text } of report.newStats) {
    let stat = added.get(text)
    if (!stat) {
      stat = { ref: text, better: 1, matchers: [{ string: text }], trade: { ids: {} } }
      added.set(text, stat)
      statLines.push(stat)
    }
    ;(stat.trade.ids[groupOf(id)] ??= []).push(id)
  }
  // A unique: upstream sometimes has its line already, without a name (size
  // and tags but no name or art). That line gets the name; else a new line
  // takes its size and tags from the base. Other items need their category,
  // trade tag and more: left for the data refresh, or by hand.
  let items = 0
  for (const { name, base } of report.missingItems) {
    if (!base) continue
    const blank = itemLines.find(i => i.namespace === 'UNIQUE' && !i.name && i.unique?.base === base)
    if (blank) {
      Object.assign(blank, { name, refName: name })
    } else {
      const of = itemLines.find(i => i.namespace === 'ITEM' && i.refName === base)
      itemLines.push({ name, refName: name, namespace: 'UNIQUE', unique: { base }, icon: '%NOT_FOUND%', tags: of?.tags ?? [], w: of?.w ?? 1, h: of?.h ?? 1 })
    }
    items++
  }
  addGameWordings(statLines)
  return { stats: added.size, ids: report.missingIds.length, items }
}

const readNdjson = file => fs.readFileSync(file, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
function writeNdjson (file, lines) {
  const eol = fs.readFileSync(file, 'utf8').includes('\r\n') ? '\r\n' : '\n'
  fs.writeFileSync(file, lines.map(l => JSON.stringify(l)).join(eol) + eol)
}

async function fetchList (kind) {
  const res = await fetch(`${API}/${kind}`, { headers: { 'User-Agent': UA }, signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${kind}: HTTP ${res.status}`)
  return (await res.json()).result
}

export function readSnapshot () {
  const staticFile = path.join(SNAPSHOT, 'static.json')
  return {
    stats: JSON.parse(fs.readFileSync(path.join(SNAPSHOT, 'stats.json'), 'utf8')),
    items: JSON.parse(fs.readFileSync(path.join(SNAPSHOT, 'items.json'), 'utf8')),
    static: fs.existsSync(staticFile) ? JSON.parse(fs.readFileSync(staticFile, 'utf8')) : []
  }
}

/**
 * A bulk exchange group the site lists empty keeps the saved entries: on 1.0's
 * launch day Lineage Support Gems was an empty group, which would have taken
 * the exchange tag (and so the bulk price) off every lineage gem.
 */
export function keepEmptyGroups (live, saved, liveGroups) {
  const empty = new Set(liveGroups.filter(g => !g.entries?.length).map(g => g.id))
  return [...live, ...saved.filter(r => empty.has(r[0]))]
}

/**
 * Groups of the saved lists the live ones lack, or have less than nine tenths
 * of: a partial reply reads as if the site had dropped those ids, names and
 * exchange tags. Groups under ten entries may come and go.
 */
export function shortGroups (live, saved) {
  const count = (rows, of) => {
    const out = new Map()
    for (const r of rows) out.set(of(r), (out.get(of(r)) ?? 0) + 1)
    return out
  }
  const out = []
  for (const [list, of] of [['stats', r => groupOf(r[0])], ['items', r => r[0]], ['static', r => r[0]]]) {
    const now = count(live[list], of)
    for (const [group, n] of count(saved[list], of)) {
      const has = now.get(group) ?? 0
      if (n >= 10 && has < n * 0.9) out.push(`${list} "${group}": ${has}, ${n} before`)
    }
  }
  return out
}

/** Saves the live lists for the offline test, one entry per line: a later diff shows what the site changed. */
export function writeSnapshot (trade) {
  fs.mkdirSync(SNAPSHOT, { recursive: true })
  for (const name of ['stats', 'items', 'static']) fs.writeFileSync(path.join(SNAPSHOT, `${name}.json`), '[\n' + trade[name].map(r => JSON.stringify(r)).join(',\n') + '\n]\n')
}

export async function readLive () {
  const staticGroups = await fetchList('static')
  const before = fs.existsSync(path.join(SNAPSHOT, 'stats.json')) ? readSnapshot() : null
  const saved = before?.static ?? []
  const trade = { stats: compactStats(await fetchList('stats')), items: compactItems(await fetchList('items')), static: keepEmptyGroups(compactStatic(staticGroups), saved, staticGroups), groups: staticGroups }
  // A short or broken list would read as hundreds of dead ids.
  if (trade.stats.length < 5000 || trade.items.length < 2000) throw new Error(`The trade site's lists look short (${trade.stats.length} stats, ${trade.items.length} items): not trusting them`)
  const short = before && !process.argv.includes('--trust') ? shortGroups(trade, before) : []
  if (short.length) throw new Error(`The trade site's lists look partial (${short.join('; ')}): not trusting them. If the site really dropped these, run node scripts/poe2-trade-sync.mjs snapshot --trust`)
  return trade
}

export function describe (r) {
  const out = []
  const list = (title, rows) => {
    out.push(`${title}: ${rows.length}`)
    for (const row of rows) out.push(`  ${row}`)
  }
  const flat = t => t.replace(/\n/g, ' / ')
  list('Stat ids the trade site does not list', r.deadIds.map(d => `- ${d.id}  ${flat(d.ref)}`))
  list('Option values with no per-option id', r.deadOptions.map(d => `- ${d.id}|${d.value}  ${flat(d.text)}`))
  list('Trade ids missing from a stat we read', r.missingIds.map(m => `+ ${m.id}  ${flat(m.ref)}`))
  list('Trade stats we do not read', r.newStats.map(n => `+ ${n.id}  ${flat(n.text)}`))
  list('Trade items we do not know', r.missingItems.map(i => `+ ${i.group}: ${i.name}${i.base ? ` (${i.base})` : '  (not a unique: add by hand or refresh the data)'}`))
  if (r.staleNames) list('Uniques we search by a name the site does not list', r.staleNames.map(n => `- ${n.refName} (${n.base}): the site lists it as ${n.name}`))
  if (r.missingTags) list('Exchange entries for an item of ours with no trade tag', r.missingTags.map(t => `+ ${t.group}: ${t.name}  ${t.tag}`))
  if (r.unknownStatic?.length) list('Note, exchange entries we have no item for (not a problem: add with the data refresh)', r.unknownStatic.map(t => `? ${t.group}: ${t.name}  ${t.tag}`))
  if (r.unlistedOptionIds?.length) list('Warning, option ids a search could send that the site does not list', r.unlistedOptionIds.map(u => `? ${u.id}  ${flat(u.text)}`))
  return out.join('\n')
}

// Which option stats PoE 2's site still searches by "<id>" with the option as
// a value, and which only by "<id>|<option>": one search each way per option
// stat of ours, on Standard, any listing. The answer goes in
// POE2_OPTION_BY_ID (poe2-trade.ts). About a minute: the site's search limit.
const TRADE_TS = path.join(ROOT, 'renderer/src/web/price-check/trade/poe2-trade.ts')
export const readOptionById = source => [...(/POE2_OPTION_BY_ID = \[([^\]]*)\]/.exec(source)?.[1] ?? '').matchAll(/'([^']+)'/g)].map(m => m[1])

async function searchTotal (filter) {
  const body = { query: { status: { option: 'any' }, stats: [{ type: 'and', filters: [filter] }] } }
  const res = await fetch('https://www.pathofexile.com/api/trade2/search/poe2/Standard', {
    method: 'POST',
    headers: { 'User-Agent': UA, 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
    signal: AbortSignal.timeout(30_000)
  })
  const json = await res.json()
  await new Promise(resolve => setTimeout(resolve, 4000))
  return json.error ? -1 : json.total
}

async function probe () {
  const trade = await readLive()
  const statLines = readNdjson(path.join(DATA, 'stats.ndjson'))
  const listed = readOptionById(fs.readFileSync(TRADE_TS, 'utf8'))
  const ids = new Set(trade.stats.map(([id]) => id))
  const wrong = []
  for (const s of statsOf(statLines).filter(s => s.trade?.option)) {
    // The explicit id, else the first kind: one option the site lists.
    const base = idsOf(s).sort((a, b) => Number(b.startsWith('explicit.')) - Number(a.startsWith('explicit.')))
      .find(id => s.matchers.some(m => m.value != null && ids.has(`${id}|${m.value}`)))
    if (!base) continue
    const value = s.matchers.find(m => m.value != null && ids.has(`${base}|${m.value}`)).value
    const byValue = await searchTotal({ id: base, value: { option: value } })
    const byId = await searchTotal({ id: `${base}|${value}` })
    const needsId = byValue <= 0 && byId > 0
    const stat = base.slice(base.indexOf('.') + 1)
    const ok = needsId === listed.includes(stat) || byId <= 0
    if (!ok) wrong.push(stat)
    console.log(`${ok ? ' ' : '!'} ${stat}  option as value: ${byValue}, by id: ${byId}  ${needsId ? 'needs its id' : 'value works'}  ${s.ref.replace(/\n/g, ' / ')}`)
  }
  if (wrong.length) {
    console.log(`POE2_OPTION_BY_ID in poe2-trade.ts is out of date for: ${wrong.join(', ')}`)
    process.exitCode = 1
  }
}

async function main () {
  const mode = process.argv[2]
  const offline = process.argv.includes('--offline')
  if (mode === 'snapshot') {
    const trade = await readLive()
    writeSnapshot(trade)
    // The exchange groups: poe.ninja's PoE 2 categories and the Market's item lists.
    writeGroups(trade.groups, trade.static)
    console.log(`Saved ${trade.stats.length} stats, ${trade.items.length} items and ${trade.static.length} exchange entries to ${path.relative(ROOT, SNAPSHOT)}`)
    return
  }
  if (mode === 'probe') return probe()
  if (!['check', 'apply'].includes(mode)) throw new Error('Usage: node scripts/poe2-trade-sync.mjs check|apply|snapshot|probe [--offline]')
  const trade = offline ? readSnapshot() : await readLive()
  const statsFile = path.join(DATA, 'stats.ndjson')
  const itemsFile = path.join(DATA, 'items.ndjson')
  const statLines = readNdjson(statsFile)
  const itemLines = readNdjson(itemsFile)
  const report = { ...compare(trade, statLines, itemLines, readOptionById(fs.readFileSync(TRADE_TS, 'utf8'))), ...compareStatic(trade.static ?? [], itemLines) }
  console.log(describe(report))
  if (mode === 'check') {
    if (problemCount(report)) process.exitCode = 1
    return
  }
  if (trade.groups) writeGroups(trade.groups, trade.static)
  const n = apply(report, statLines, itemLines)
  const tags = applyStatic(report, itemLines)
  writeNdjson(statsFile, statLines)
  writeNdjson(itemsFile, itemLines)
  console.log(`Added ${n.ids} ids to known stats, ${n.stats} new stats, ${n.items} items, ${tags} exchange tags.${report.deadIds.length || report.deadOptions.length ? ' Dead ids above need a look by hand.' : ''}`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e.message); process.exit(1) })
}

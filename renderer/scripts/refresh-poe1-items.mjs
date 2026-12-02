// Refreshes PoE 1's items.ndjson (public/data/en) from the game's own tables
// (scripts/game-data) and the trade site's item lists
// (pathofexile.com/api/trade/data/items and data/static), instead of merging
// Awakened PoE Trade's file (scripts/upstream-data.mjs).
//
// A refresh, not a rebuild: every line already in the file stays as it is
// (code, loot filters and saved searches key on names, and item art urls hold
// a hash only GGG's site can make). On top, what the trade site lists and the
// file lacks:
// - a base (ITEM): its item class gives the price check category, the game
//   its size and armour, the bulk exchange list its tag and art;
// - a unique (UNIQUE) on a base the file has;
// - a skill gem (GEM), a transfigured one with its normal gem;
// - a divination card (DIVINATION_CARD).
// - a captured beast (CAPTURED_BEAST).
// Only entries the site didn't list at the last refresh count
// (scripts/data/poe1-trade-seen.json): the site also lists every item that no
// longer drops (Orb of Horizons, nets, breach splinters) for old stashes, and
// those stay out as they always were. Its "(Legacy)" uniques never count.
//
//   node scripts/refresh-poe1-items.mjs [--trade-items <items.json>] [--trade-static <static.json>] [--steam <PoE 1 install>]
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/en/items.ndjson')
const SEEN = join(RENDERER, 'scripts/data/poe1-trade-seen.json')
const CDN = 'https://web.poecdn.com'
// Every divination card shows the same inventory art.
const CARD_ICON = 'https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvRGl2aW5hdGlvbi9JbnZlbnRvcnlJY29uIiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/f34bf8cbb5/InventoryIcon.png'

/**
 * The game's bases as the refresh reads them.
 * @param tables { bases: BaseItemTypes rows, classes: ItemClasses rows, armour: ArmourTypes rows }
 * @returns Map name -> [{ id, cls, w, h, armour? }]
 */
export function gameBases ({ bases, classes, armour }) {
  const arm = new Map(armour.map(a => [a.BaseItemTypesKey, a]))
  const out = new Map()
  for (const [i, b] of bases.entries()) {
    if (!b.Name || /^\[/.test(b.Name) || /(Dev|Temp)$/.test(b.Id)) continue
    const a = arm.get(i)
    const armourOf = a && {
      ...(a.ArmourMax ? { ar: [a.ArmourMin, a.ArmourMax] } : {}),
      ...(a.EvasionMax ? { ev: [a.EvasionMin, a.EvasionMax] } : {}),
      ...(a.EnergyShieldMax ? { es: [a.EnergyShieldMin, a.EnergyShieldMax] } : {}),
      ...(a.WardMax ? { ward: [a.WardMin, a.WardMax] } : {})
    }
    const list = out.get(b.Name) ?? out.set(b.Name, []).get(b.Name)
    list.push({ id: b.Id, cls: classes[b.ItemClassesKey]?.Id, w: b.Width, h: b.Height, armour: armourOf && Object.keys(armourOf).length ? armourOf : undefined })
  }
  return out
}

/** An ITEM line for a base, its fields in the file's order. */
export function itemLine (name, base, category, exchange) {
  return {
    name,
    refName: name,
    namespace: 'ITEM',
    ...(exchange ? { tradeTag: exchange.id, exchangeable: true } : {}),
    ...(category ? { craftable: { category } } : {}),
    ...(base.armour ? { armour: base.armour } : {}),
    icon: exchange?.image ? CDN + exchange.image : '',
    // A side of 1 is left out, as in the file.
    ...(base.w !== 1 ? { w: base.w } : {}),
    ...(base.h !== 1 ? { h: base.h } : {})
  }
}

/**
 * @param prev the file's lines now
 * @param src { bases: gameBases(), tradeItems: api/trade/data/items result, tradeStatic: data/static result }
 * @returns {{ lines, report }}
 */
/** The trade site's entries, one key each, to remember as seen. */
export function tradeKeys (tradeItems) {
  return [...new Set(tradeItems.flatMap(g => g.entries.map(e => `${g.id}|${e.name ?? ''}|${e.text ?? e.type}`)))].sort()
}

export function refreshItems (prev, src) {
  const lines = prev.map(l => structuredClone(l))
  const seen = new Set(src.seen ?? [])
  const isNew = (g, e) => !seen.has(`${g.id}|${e.name ?? ''}|${e.text ?? e.type}`)
  const report = { items: [], uniques: [], gems: [], cards: [], beasts: [], skipped: { legacy: 0, unknownBase: [], unknownClass: [], twoBases: [] } }
  const names = new Set(prev.map(l => l.name))
  const add = (line, list) => { lines.push(line); names.add(line.name); list.push(line.name) }

  // What the file says an item class is: its price check category, learned
  // from the bases it has (a class it never had, leaguestones, stays out).
  const byClass = new Map()
  for (const l of prev) {
    if (l.namespace !== 'ITEM') continue
    const cls = src.bases.get(l.refName ?? l.name)?.[0]?.cls
    if (!cls) continue
    const counts = byClass.get(cls) ?? byClass.set(cls, new Map()).get(cls)
    const c = l.craftable?.category ?? null
    counts.set(c, (counts.get(c) ?? 0) + 1)
  }
  const categoryOf = (cls) => {
    const counts = byClass.get(cls)
    if (!counts) return undefined
    return [...counts].sort((a, b) => b[1] - a[1])[0][0]
  }

  const legacyStatic = new Set((src.tradeStatic.find(g => g.id === 'Legacy')?.entries ?? []).map(e => e.text))
  const exchange = new Map()
  for (const g of src.tradeStatic) {
    if (g.id === 'Legacy') continue
    for (const e of g.entries) if (e.id !== 'sep' && !exchange.has(e.text)) exchange.set(e.text, e)
  }

  const groups = src.tradeItems
  const bases = new Map()
  for (const g of groups) {
    if (g.id === 'card' || g.id === 'gem' || g.id === 'monster') continue
    for (const e of g.entries) if (!e.name && !e.disc && isNew(g, e) && !bases.has(e.type)) bases.set(e.type, g)
  }
  for (const [name, group] of bases) {
    if (names.has(name) || legacyStatic.has(name)) continue
    const found = src.bases.get(name)
    if (!found) { report.skipped.unknownBase.push(name); continue }
    // Two bases with one name (Two-Toned Boots) need a hand-made line.
    if (new Set(found.map(b => JSON.stringify([b.cls, b.w, b.h, b.armour]))).size > 1) { report.skipped.twoBases.push(name); continue }
    // A class the file never had (Viscera in 3.30) takes the site's name for its group.
    let category = categoryOf(found[0].cls)
    if (category === undefined) { category = group.label; report.skipped.unknownClass.push(`${name} (${found[0].cls}) as ${group.label}`) }
    add(itemLine(name, found[0], category, exchange.get(name)), report.items)
  }

  for (const g of groups) {
    for (const e of g.entries) {
      if (!isNew(g, e)) continue
      if (e.flags?.unique) {
        if (e.disc === 'legacy') { report.skipped.legacy++; continue }
        if (names.has(e.name)) continue
        if (!names.has(e.type)) { report.skipped.unknownBase.push(`${e.name} (${e.type})`); continue }
        const value = src.disenchant?.get(e.name)
        add({ name: e.name, refName: e.name, namespace: 'UNIQUE', unique: { base: e.type, ...(value != null ? { disenchantValue: Math.round(value * 100) / 100 } : {}) }, icon: '' }, report.uniques)
      } else if (g.id === 'gem') {
        const name = e.disc ? e.text : e.type
        if (names.has(name)) continue
        // A transfigured gem: the site lists it under its normal gem.
        const gem = e.disc ? { transfigured: true, normalVariant: e.type, maxLevel: 20 } : { maxLevel: /^Awakened /.test(name) ? 5 : 20 }
        add({ name, refName: name, namespace: 'GEM', ...(e.disc ? { tradeDisc: e.disc } : {}), icon: '', gem }, report.gems)
      } else if (g.id === 'card') {
        if (names.has(e.type)) continue
        add({ name: e.type, refName: e.type, namespace: 'DIVINATION_CARD', exchangeable: true, icon: CARD_ICON }, report.cards)
      } else if (g.id === 'monster') {
        if (names.has(e.type)) continue
        add({ name: e.type, refName: e.type, namespace: 'CAPTURED_BEAST', icon: '' }, report.beasts)
      }
    }
  }
  return { lines, report }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const args = process.argv.slice(2)
  const opt = (k) => args.includes(k) ? args[args.indexOf(k) + 1] : undefined
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const steam = opt('--steam')
  const game = await openGame('poe1', steam ? { steam } : {})
  const [bases, classes, armour, disenchant, words] = await Promise.all([
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClassesKey', 'Width', 'Height']),
    game.table('ItemClasses', ['Id']),
    game.table('ArmourTypes', ['BaseItemTypesKey', 'ArmourMin', 'ArmourMax', 'EvasionMin', 'EvasionMax', 'EnergyShieldMin', 'EnergyShieldMax', 'WardMin', 'WardMax']),
    // Kingsmarch's disenchant value for each unique.
    game.table('VillageUniqueDisenchantValues', ['UniqueName', 'Value']),
    game.table('Words', ['Text'])
  ])
  const get = async (file, url) => file
    ? JSON.parse(readFileSync(file, 'utf8'))
    : await (await fetch(url, { headers: { 'User-Agent': 'woke-poe-trade data build' }, signal: AbortSignal.timeout(60_000) })).json()
  const tradeItems = (await get(opt('--trade-items'), 'https://www.pathofexile.com/api/trade/data/items')).result
  const tradeStatic = (await get(opt('--trade-static'), 'https://www.pathofexile.com/api/trade/data/static')).result
  const prev = readFileSync(OUT, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
  const seen = existsSync(SEEN) ? JSON.parse(readFileSync(SEEN, 'utf8')) : []
  const { lines, report } = refreshItems(prev, {
    bases: gameBases({ bases, classes, armour }),
    disenchant: new Map(disenchant.map(r => [words[r.UniqueName]?.Text, r.Value])),
    tradeItems,
    tradeStatic,
    seen
  })
  writeFileSync(OUT, lines.map(l => JSON.stringify(l)).join('\n') + '\n')
  // What the site lists now, so the next refresh adds only what's new.
  writeFileSync(SEEN, '[\n' + tradeKeys(tradeItems).map(k => JSON.stringify(k)).join(',\n') + '\n]\n')
  console.log(`patch ${game.version}: ${prev.length} -> ${lines.length} lines`)
  console.log(JSON.stringify({ ...report, skipped: { ...report.skipped } }, null, 1))
}

// Refreshes PoE 1's items.ndjson (public/data/en) from the game's own tables
// (scripts/game-data) and the trade site's item lists
// (pathofexile.com/api/trade/data/items and data/static), as
// part of scripts/refresh-english-data.mjs.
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
//   node scripts/refresh-poe1-items.mjs [--first-run] [--trade-items <items.json>] [--trade-static <static.json>] [--steam <PoE 1 install>]
import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/en/items.ndjson')
const SEEN = join(RENDERER, 'scripts/data/poe1-trade-seen.json')
const CDN = 'https://web.poecdn.com'
// Every divination card shows the same inventory art.
const CARD_ICON = 'https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvRGl2aW5hdGlvbi9JbnZlbnRvcnlJY29uIiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/f34bf8cbb5/InventoryIcon.png'

// Why an entry was left for a person, by report.skipped's keys.
const SKIP_WHY = {
  unknownBase: 'its base is not in the game files or our list',
  unknownGem: 'no such gem in the game files',
  unknownClass: 'an item class the price check has no category for',
  mixedClass: 'an item class our list splits in two',
  twoBases: 'two bases share the name',
  unhandled: 'a variant with no rule'
}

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

/**
 * Each gem's max level: the last level of its experience table (3 for
 * exceptional supports, 6 for Blood and Sand, 5 for Awakened). Keyed by the
 * gem's item name and each variant's name (transfigured, Vaal).
 * @param tables { bases: BaseItemTypes rows, skillGems: SkillGems rows,
 *   gemEffects: GemEffects rows, xp: ItemExperiencePerLevel rows }
 */
export function gemLevels ({ bases, skillGems, gemEffects, xp }) {
  const top = new Map()
  for (const r of xp) top.set(r.ItemExperienceType, Math.max(top.get(r.ItemExperienceType) ?? 0, r.ItemCurrentLevel))
  const out = new Map()
  for (const r of skillGems) {
    const max = top.get(r.ItemExperienceType)
    if (max == null) continue
    const names = [bases[r.BaseItemTypesKey]?.Name, ...(r.GemVariants ?? []).map(v => gemEffects[v]?.Name)]
    for (const n of names) if (n && !out.has(n)) out.set(n, max)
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

/** One key per trade site entry, the same whichever group the site files it under. */
export const tradeKey = (e) => `${e.name ?? ''}|${e.text ?? e.type}`

/** The trade site's entries, one key each, to remember as seen. */
export function tradeKeys (tradeItems) {
  return [...new Set(tradeItems.flatMap(g => g.entries.map(tradeKey)))].sort()
}

/**
 * @param prev the file's lines now
 * @param src { bases: gameBases(), tradeItems: api/trade/data/items result,
 *   tradeStatic: data/static result, seen: keys of the last refresh,
 *   disenchant?: Map unique name -> value, categories?: the app's ItemCategory values,
 *   gemLevels?: gemLevels() }
 * @returns {{ lines, report, seen }} seen: the keys to remember, which leaves out
 *   every entry skipped here, so the next refresh reports it again
 */
export function refreshItems (prev, src) {
  const lines = prev.map(l => structuredClone(l))
  const seen = new Set(src.seen ?? [])
  const isNew = (e) => !seen.has(tradeKey(e))
  const pending = new Set()
  const report = { items: [], uniques: [], gems: [], cards: [], beasts: [], newClass: [], skipped: { legacy: 0, unknownBase: [], unknownGem: [], unknownClass: [], mixedClass: [], twoBases: [], unhandled: [] } }
  const skip = (list, what, e) => { list.push(what); pending.add(tradeKey(e)) }
  const has = (ns, name) => lines.some(l => l.namespace === ns && l.name === name)
  const add = (line, list) => {
    // A second line for a name goes right after its others: the app reads a
    // name's lines from the first one on.
    let at = -1
    for (const [i, l] of lines.entries()) if (l.namespace === line.namespace && l.name === line.name) at = i
    if (at < 0) lines.push(line); else lines.splice(at + 1, 0, line)
    list.push(line.unique ? `${line.name} (${line.unique.base})` : line.name)
  }
  // Base icons: every captured beast shows the same orb.
  const beastIcon = prev.find(l => l.namespace === 'CAPTURED_BEAST')?.icon ?? ''

  // What the file says an item class is: its price check category, learned
  // from the bases it has.
  const byClass = new Map()
  for (const l of prev) {
    if (l.namespace !== 'ITEM') continue
    const cls = src.bases.get(l.refName ?? l.name)?.[0]?.cls
    if (!cls) continue
    const counts = byClass.get(cls) ?? byClass.set(cls, new Set()).get(cls)
    counts.add(l.craftable?.category ?? null)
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
    for (const e of g.entries) if (!e.name && !e.disc && isNew(e) && !bases.has(e.type)) bases.set(e.type, { g, e })
  }
  for (const [name, { g: group, e }] of bases) {
    if (has('ITEM', name) || legacyStatic.has(name)) continue
    const found = src.bases.get(name)
    if (!found) { skip(report.skipped.unknownBase, name, e); continue }
    // Two bases with one name (Two-Toned Boots) need a hand-made line.
    if (new Set(found.map(b => JSON.stringify([b.cls, b.w, b.h, b.armour]))).size > 1) { skip(report.skipped.twoBases, name, e); continue }
    const cats = byClass.get(found[0].cls)
    let category
    if (cats) {
      // A class the file splits (Jewel: Jewel and Cluster Jewel) needs a hand-made line.
      if (cats.size > 1) { skip(report.skipped.mixedClass, `${name} (${found[0].cls})`, e); continue }
      category = [...cats][0] ?? undefined
    } else {
      // A class the file never had (Viscera in 3.30) takes the site's name for
      // its group, when the price check knows that category. Currency lines
      // carry no category (one would make the app treat it as gear).
      if (group.label !== 'Currency' && !src.categories?.includes(group.label)) { skip(report.skipped.unknownClass, `${name} (${found[0].cls}, site: ${group.label})`, e); continue }
      category = group.label === 'Currency' ? undefined : group.label
      report.newClass.push(`${name} (${found[0].cls}) as ${category}`)
    }
    add(itemLine(name, found[0], category, exchange.get(name)), report.items)
  }

  for (const g of groups) {
    for (const e of g.entries) {
      if (!isNew(e)) continue
      if (e.flags?.unique) {
        if (e.disc === 'legacy') { report.skipped.legacy++; continue }
        if (lines.some(l => l.namespace === 'UNIQUE' && l.name === e.name && l.unique?.base === e.type)) continue
        if (e.disc) { skip(report.skipped.unhandled, `${e.name} (${e.type}, ${e.disc})`, e); continue }
        if (!has('ITEM', e.type)) { skip(report.skipped.unknownBase, `${e.name} (${e.type})`, e); continue }
        const value = src.disenchant?.get(e.name)
        add({ name: e.name, refName: e.name, namespace: 'UNIQUE', unique: { base: e.type, ...(value != null ? { disenchantValue: Math.round(value * 100) / 100 } : {}) }, icon: '' }, report.uniques)
      } else if (g.id === 'gem') {
        const name = e.disc ? e.text : e.type
        if (has('GEM', name)) continue
        // Max level: where the gem's experience table ends (gemLevels()).
        const maxLevel = src.gemLevels?.get(name)
        if (maxLevel == null) { skip(report.skipped.unknownGem, name, e); continue }
        // A transfigured gem: the site lists it under its normal gem.
        const gem = e.disc
          ? { transfigured: true, normalVariant: e.type, maxLevel }
          : /^Vaal /.test(name) ? { vaal: true, maxLevel } : { maxLevel }
        add({ name, refName: name, namespace: 'GEM', ...(e.disc ? { tradeDisc: e.disc } : {}), icon: '', gem }, report.gems)
      } else if (g.id === 'card') {
        if (has('DIVINATION_CARD', e.type)) continue
        add({ name: e.type, refName: e.type, namespace: 'DIVINATION_CARD', exchangeable: true, icon: CARD_ICON }, report.cards)
      } else if (g.id === 'monster') {
        if (has('CAPTURED_BEAST', e.type)) continue
        add({ name: e.type, refName: e.type, namespace: 'CAPTURED_BEAST', icon: beastIcon }, report.beasts)
      } else if (e.disc || e.name) {
        // A variant of a base (a new Chart place, a blighted map): no rule
        // for it here, so it's reported until a hand-made line covers it.
        skip(report.skipped.unhandled, e.text ?? e.type, e)
      }
    }
  }
  // Every key ever seen: one missing from a single reply would come back as
  // new, and a retired item with it.
  return { lines, report, seen: [...new Set([...seen, ...tradeKeys(groups)])].filter(k => !pending.has(k)).sort() }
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
  const [skillGems, gemEffects, xp] = await Promise.all([
    game.table('SkillGems', ['BaseItemTypesKey', 'GemVariants', 'ItemExperienceType']),
    game.table('GemEffects', ['Name']),
    game.table('ItemExperiencePerLevel', ['ItemExperienceType', 'ItemCurrentLevel'])
  ])
  const get = async (file, url) => {
    if (file) return JSON.parse(readFileSync(file, 'utf8'))
    const res = await fetch(url, { headers: { 'User-Agent': 'woke-poe-trade data build' }, signal: AbortSignal.timeout(60_000) })
    if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
    return await res.json()
  }
  const tradeItems = (await get(opt('--trade-items'), 'https://www.pathofexile.com/api/trade/data/items')).result
  const tradeStatic = (await get(opt('--trade-static'), 'https://www.pathofexile.com/api/trade/data/static')).result
  const prev = readFileSync(OUT, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
  // Without the last refresh's list every retired item the site still lists
  // would come back: only a deliberate first run may start from nothing.
  if (!existsSync(SEEN) && !args.includes('--first-run')) throw new Error(`${SEEN} is missing (pass --first-run to start one)`)
  const seen = existsSync(SEEN) ? JSON.parse(readFileSync(SEEN, 'utf8')) : []
  // The price check's categories (ItemCategory in src/parser/meta.ts).
  const meta = readFileSync(join(RENDERER, 'src/parser/meta.ts'), 'utf8')
  const categories = [...meta.slice(meta.indexOf('export enum ItemCategory'), meta.indexOf('}', meta.indexOf('export enum ItemCategory'))).matchAll(/= '([^']+)'/g)].map(m => m[1])
  // A short reply hides what's new.
  const listed = tradeKeys(tradeItems).length
  if (listed < Math.max(seen.length * 0.9, 3000) || tradeStatic.flatMap(g => g.entries).length < 500) throw new Error(`The trade site's lists look short (${listed} items, ${seen.length} last time): not trusting them`)
  const { lines, report, seen: nowSeen } = refreshItems(prev, {
    bases: gameBases({ bases, classes, armour }),
    disenchant: new Map(disenchant.map(r => [words[r.UniqueName]?.Text, r.Value])),
    tradeItems,
    tradeStatic,
    seen,
    categories,
    gemLevels: gemLevels({ bases, skillGems, gemEffects, xp })
  })
  writeFileSync(OUT, lines.map(l => JSON.stringify(l)).join('\n') + '\n')
  // What the site has listed so far, less what was skipped, so the next refresh
  // adds only what's new and reports the skipped again.
  writeFileSync(SEEN, '[\n' + nowSeen.map(k => JSON.stringify(k)).join(',\n') + '\n]\n')
  console.log(`patch ${game.version}: ${prev.length} -> ${lines.length} lines`)
  console.log(JSON.stringify({ ...report, skipped: { ...report.skipped } }, null, 1))
  // For the pull request (scripts/refresh-english-data.mjs).
  const { legacy, ...byHand } = report.skipped
  if (process.env.REFRESH_REPORT) appendFileSync(process.env.REFRESH_REPORT, Object.entries(byHand).flatMap(([why, names]) => names.map(n => JSON.stringify(`${n}: ${SKIP_WHY[why] ?? why}`) + '\n')).join(''))
}

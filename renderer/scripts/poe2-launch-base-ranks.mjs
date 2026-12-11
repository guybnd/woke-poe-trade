// Brings our own PoE 2 rare base ranks (loot-filter/poe2/shadow/base-ranks2.json)
// up to a patch before NeverSink has ranked it:
//
//   node scripts/poe2-launch-base-ranks.mjs
//
// - A renamed base keeps its rank under its new name (filter-names.json renamed).
// - A new gear base takes the rank of the ranked base it is closest to: the same
//   item class and attribute tags, the nearest drop level (base-drops.json), ties
//   to the worse rank. One with no such base stays unranked (rank 5).
// - New ones are listed under "estimated", so NeverSink's ranks can replace them,
//   with the base each took its rank from under "estimatedFrom" (the Gear page
//   says so). The written PoE 2 filter uses them too (loot-filter/poe2/launch-ranks2.ts).
// - "New" is against 0.5's item data (testing/fixtures/poe2/gear-bases-0.5.json),
//   not 0.5's game files: those already held most 1.0 bases (Archon Crown,
//   Abyssal Cuirass), which never dropped in 0.5 and NeverSink never ranked.
//
// Jewellery (j1-j4) and the exotic lists (x1, x2, breach) only follow renames:
// they are picks, not something a drop level says.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const RANKS = path.join(HERE, '../src/web/woke/loot-filter/poe2/shadow/base-ranks2.json')
const P2 = path.join(HERE, '../public/data/poe2')
const GEAR_RANKS = ['r1', 'r2', 'r3', 'r4']
// Runeforged/Runemastered copies of a base are not peers (they rank as their base).
const RUNE_VARIANT = /^Rune(forged|mastered) /
const ATTR = /^(str|dex|int|str_dex|str_int|dex_int|str_dex_int)_(armour|shield)$/

/**
 * @param ranks base-ranks2.json
 * @param items items.ndjson lines (ITEM namespace: name, tags, craftable.category)
 * @param drops base name -> drop level
 * @param renamed old name -> new name
 * @param before every base name of the patch before (a base in it that no rank lists is rank 5 on purpose)
 * @returns the ranks, with `estimated` (new bases ranked here) and `estimatedFrom` (base -> its peer)
 */
export function launchRanks (ranks, items, drops, renamed, before) {
  const out = structuredClone(ranks)
  const lists = Object.keys(out).filter(k => Array.isArray(out[k]) && k !== 'estimated')
  for (const k of lists) out[k] = [...new Set(out[k].map(n => renamed[n] ?? n))].sort()

  const gear = new Map()
  for (const i of items) if (i.namespace === 'ITEM' && i.craftable && !gear.has(i.name)) gear.set(i.name, i)
  const rankOf = new Map()
  for (const k of GEAR_RANKS) for (const n of out[k]) rankOf.set(n, Number(k.slice(1)))
  const known = new Set(lists.flatMap(k => out[k]))
  const shape = i => `${i.craftable.category}|${i.tags.filter(t => ATTR.test(t)).sort().join(',')}`

  const byShape = new Map()
  for (const [name, i] of gear) {
    if (drops[name] == null) continue
    const s = shape(i)
    if (!byShape.has(s)) byShape.set(s, [])
    byShape.get(s).push({ name, level: drops[name], rank: rankOf.get(name) ?? 5 })
  }
  // New: in neither the patch before nor a rename (a renamed base kept its rank above).
  // Its peers are the bases of the patch before, ranked or not (unranked: rank 5).
  const fresh = new Set(Object.values(renamed))
  const was = new Set(before)
  // Earlier estimates stay marked (a rerun must not lose them).
  const estimated = (ranks.estimated ?? []).map(n => renamed[n] ?? n).filter(n => known.has(n))
  const from = Object.fromEntries(Object.entries(ranks.estimatedFrom ?? {}).map(([n, p]) => [renamed[n] ?? n, renamed[p] ?? p]).filter(([n]) => known.has(n)))
  for (const [name, i] of gear) {
    if (known.has(name) || was.has(name) || fresh.has(name) || drops[name] == null) continue
    const peers = (byShape.get(shape(i)) ?? []).filter(p => p.name !== name && !RUNE_VARIANT.test(p.name) && (rankOf.has(p.name) || was.has(p.name)))
    if (!peers.length) continue
    peers.sort((a, b) => Math.abs(a.level - drops[name]) - Math.abs(b.level - drops[name]) || b.rank - a.rank)
    const rank = peers[0].rank
    if (rank > 4) continue
    out[`r${rank}`].push(name)
    estimated.push(name)
    from[name] = peers[0].name
  }
  for (const k of GEAR_RANKS) out[k] = [...new Set(out[k])].sort()
  out.estimated = [...new Set(estimated)].sort()
  out.estimatedFrom = Object.fromEntries(out.estimated.filter(n => from[n]).map(n => [n, from[n]]))
  return out
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1] ?? '')) {
  const ranks = JSON.parse(fs.readFileSync(RANKS, 'utf8'))
  const items = fs.readFileSync(path.join(P2, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
  const drops = JSON.parse(fs.readFileSync(path.join(P2, 'base-drops.json'), 'utf8')).drops
  const renamed = JSON.parse(fs.readFileSync(path.join(P2, 'filter-names.json'), 'utf8')).renamed ?? {}
  const before = JSON.parse(fs.readFileSync(path.join(HERE, '../../testing/fixtures/poe2/gear-bases-0.5.json'), 'utf8')).bases
  const out = launchRanks(ranks, items, drops, renamed, before)
  // The file's own layout: one line per list.
  const line = ([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v).replace(/","/g, '", "')}`
  fs.writeFileSync(RANKS, '{\n' + Object.entries(out).map(line).join(',\n') + '\n}\n')
  console.log(`${out.estimated.length} new bases ranked by their nearest ranked base: ${out.estimated.join(', ')}`)
}

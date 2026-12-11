// Seeds our own PoE 2 base ranks (src/web/woke/loot-filter/poe2/shadow/base-ranks2.json)
// from a NeverSink 2 Strict file. Ideas only, run by hand when he ranks a new
// patch (seeded from 0.10.4a on 2026-12-02, reseeded from 1.0.0 on 2026-12-12):
//   node scripts/poe2-seed-base-ranks.mjs "<NeverSink's filter 2 - 3-STRICT.filter>" [version]
// x1/x2 exotic bases, breach the Breach Ring, r1-r4 rare gear bases best first,
// j1-j4 rare jewellery. Names neither PoE 2's item data nor the game's own base
// list (filter-names.json) has are left out.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const OUT = path.join(HERE, '../src/web/woke/loot-filter/poe2/shadow/base-ranks2.json')
const ITEMS = path.join(HERE, '../public/data/poe2/en/items.ndjson')
const GAME_NAMES = path.join(HERE, '../public/data/poe2/filter-names.json')
const BEFORE = path.join(HERE, '../../testing/fixtures/poe2/gear-bases-0.5.json')

/** NeverSink's `type|tier` -> BaseType names, live and commented-out blocks alike. */
export function nsLists (text) {
  const lists = {}
  for (const b of text.split(/\r?\n(?=#?Show|#?Hide)/)) {
    const m = /\$type->(\S+) \$tier->(\S+)/.exec(b.split(/\r?\n/)[0])
    const bt = m && /BaseType == (.*)/.exec(b)
    if (bt) lists[`${m[1]}|${m[2]}`] = [...bt[1].matchAll(/"([^"]+)"/g)].map(x => x[1])
  }
  return lists
}

/**
 * @param before every gear base of the patch before (0.5); a ranked base not in it is new
 *   and is listed under `estimated`, so an older NeverSink file still ranks it
 *   (loot-filter/poe2/launch-ranks2.ts), with `estimatedFrom` naming this file.
 */
export function seedRanks (text, known, version, date, before = null) {
  const lists = nsLists(text)
  const L = k => { if (!lists[k]) throw new Error(`NeverSink file has no ${k}`); return lists[k] }
  const left = new Set()
  const uniq = a => { for (const n of a) if (!known.has(n)) left.add(n); return [...new Set(a.filter(n => known.has(n)))].sort() }
  const out = {
    from: `NeverSink 2 ${version} (Strict), ${date}: our own ranks, reseeded from his file by scripts/poe2-seed-base-ranks.mjs. x1/x2 exotic bases (loud at any rarity; x1 bigger), breach the Breach Ring (normal/magic), r1-r4 rare gear bases best first (the rest are r5), j1-j4 rare jewellery bases best first.`,
    x1: uniq([...L('exoticbases|superexoticbases'), ...L('exoticbases|kalandrabases'), ...L('exoticbases|pseudocrafts1')]),
    x2: uniq(L('exoticbases|pseudocrafts2')),
    breach: uniq(L('exoticbases|commonexoticbases')),
    r1: uniq(L('rr|t1_top')),
    r2: uniq(L('rr|t2_top')),
    r3: uniq(L('rr|t3_top')),
    r4: uniq(L('rr|t4_other')),
    j1: uniq(L('rr->jewellery|t1')),
    j2: uniq(L('rr->jewellery|t2')),
    j3: uniq(L('rr->jewellery|t3')),
    j4: uniq(L('rr->jewellery|t4'))
  }
  if (before) {
    const was = new Set(before)
    const from = `NeverSink 2 ${version}`
    out.estimated = [...new Set([out.r1, out.r2, out.r3, out.r4].flat().filter(n => !was.has(n)))].sort()
    out.estimatedFrom = Object.fromEntries(out.estimated.map(n => [n, from]))
  }
  return { out, left: [...left].sort() }
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1] ?? '')) {
  const [file, version = '?'] = process.argv.slice(2)
  if (!file) throw new Error('usage: node scripts/poe2-seed-base-ranks.mjs <NeverSink 2 Strict filter> [version]')
  const known = new Set(fs.readFileSync(ITEMS, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l).name))
  for (const n of JSON.parse(fs.readFileSync(GAME_NAMES, 'utf8')).bases ?? []) known.add(n)
  const { out, left } = seedRanks(fs.readFileSync(file, 'utf8'), known, version, new Date().toISOString().slice(0, 10), JSON.parse(fs.readFileSync(BEFORE, 'utf8')).bases)
  // The file's own layout: one line per list.
  fs.writeFileSync(OUT, '{\n' + Object.entries(out).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v).replace(/","/g, '", "')}`).join(',\n') + '\n}\n')
  if (left.length) console.log(`not in PoE 2's item data or base list, left out: ${left.join(', ')}`)
  console.log(Object.entries(out).filter(([, v]) => Array.isArray(v)).map(([k, v]) => `${k} ${v.length}`).join(', '))
}

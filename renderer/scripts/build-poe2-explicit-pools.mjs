// Builds public/data/poe2/explicit-pools.json: for each kind of PoE 2 gear,
// the trade site's explicit stat ids its prefixes and suffixes can carry
// (rolled, essence, alloy, desecrated and rune-unlocked pools), matched by mod
// id and stat hash, never by wording. The price check's "Add a mod" list puts
// a mod outside its item's pool under "Not usually on this item" (Guy,
// 2026-12-22): nothing is hidden, so a gap here only moves a mod lower.
//
//   node scripts/build-poe2-explicit-pools.mjs      (renderer/; game files from GGG's patch servers)
//
// Kinds and pools are the mod tier build's (build-poe2-mod-tiers.mjs, which
// needs no poe2db page for this). A line's trade id is "explicit.stat_<hash>",
// the hash of the game's stat description it is worded by (poe2-stat-build.mjs).
//
// Writes { v, source, built, kinds }: kinds[kind] = { cls, tag, ids }, ids the
// hash numbers, sorted. cls and tag as in mod-tiers.json (tag: base tags that
// pick the kind among its class's, comma separated; empty for one-kind classes).
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { KINDS, buildPoe2ModTiers } from './build-poe2-mod-tiers.mjs'
import { statHash } from './poe2-stat-build.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/explicit-pools.json')

/** Each kind's explicit trade hashes, from poe2Mods' raw data. */
export function buildExplicitPools (raw) {
  const built = buildPoe2ModTiers(raw)
  // Every game stat id to the hash of the description that words it.
  // A stat worded alone and in a group has both hashes: either can be the line's.
  const hashOf = new Map()
  for (const e of raw.stat_translations) for (const id of e.ids) (hashOf.get(id) ?? hashOf.set(id, []).get(id)).push(statHash(e.ids))
  const kinds = {}
  let unworded = 0
  for (const [kind, modIds] of Object.entries(built.modIds)) {
    const hashes = new Set()
    for (const id of modIds) {
      for (const s of raw.mods[id]?.stats ?? []) {
        const hs = hashOf.get(s.id)
        if (!hs) unworded++
        else hs.forEach(h => hashes.add(h))
      }
    }
    kinds[kind] = { cls: KINDS[kind].cls, tag: KINDS[kind].tag ?? '', ids: [...hashes].sort((a, b) => a - b) }
  }
  return { kinds, unworded }
}

async function main () {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Mods } = await import('../../scripts/game-data/poe2-mods.mjs')
  const game = await openGame('poe2')
  const raw = await poe2Mods(game)
  const { kinds, unworded } = buildExplicitPools(raw)
  // Sanity: the ids must be the trade site's (stats.ndjson lists them).
  const stats = readFileSync(join(RENDERER, 'public/data/poe2/en/stats.ndjson'), 'utf8')
  const known = new Set([...stats.matchAll(/"explicit\.stat_(\d+)"/g)].map(m => Number(m[1])))
  const all = new Set(Object.values(kinds).flatMap(k => k.ids))
  const listed = [...all].filter(h => known.has(h)).length
  console.log(`${Object.keys(kinds).length} kinds, ${all.size} stat hashes (${listed} are trade explicit ids), ${unworded} mod stats with no wording`)
  if (listed < all.size * 0.8) throw new Error('most hashes are no trade ids: has the stat hash or the trade list changed?')
  const file = { v: 1, source: `game files ${game.version} (scripts/game-data)`, built: new Date().toISOString().slice(0, 10), kinds }
  writeFileSync(OUT, JSON.stringify(file) + '\n')
  console.log(`wrote ${OUT}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) await main()

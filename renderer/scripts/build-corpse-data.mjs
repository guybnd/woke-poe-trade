// What each corpse raises, for its item tooltip: the monster category, the
// spectre's abilities, and whether it only comes from Mirage areas. From the
// game's own files.
//
//   npm run corpse-data              (patch from GGG's CDN)
//   npm run corpse-data -- --steam <PoE folder>
//
// ItemisedCorpse has each corpse's base, its category (CorpseTypeTags) and the
// abilities text the game shows. Mirage's corpses are its Faridun monsters.
// Corpses with no abilities text are left out: the game has them in its files
// but they don't drop (Restless Knight, Riftcaster, ...).
//
// Writes public/data/tips/corpses.json: { "<corpse>": { c, a: string[], m?: 1 } }.
// Then run src/assets/bump-data-version.mjs.
// @ts-check
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/tips/corpses.json')

export const unlink = (/** @type {string} */ s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

/**
 * @param {{ corpses: any[], bases: any[], tags: any[] }} t game tables
 * @returns {Record<string, { c: string, a: string[], m?: 1 }>}
 */
export function corpseTips (t) {
  /** @type {Array<[string, { c: string, a: string[], m?: 1 }]>} */
  const out = []
  for (const r of t.corpses) {
    const base = t.bases[r.BaseItem]
    const a = String(r.MonsterAbilities ?? '').split(/\r?\n/).map(s => unlink(s).trim()).filter(Boolean)
    if (!base?.Name || !a.length) continue
    out.push([base.Name, { c: t.tags[r.MonsterCategory]?.Name ?? '', a, ...(/\/Faridun/.test(base.Id) ? { m: /** @type {1} */ (1) } : {}) }])
  }
  return Object.fromEntries(out.sort(([a], [b]) => a < b ? -1 : 1))
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [corpses, bases, tags] = await Promise.all([
    game.table('ItemisedCorpse'), game.table('BaseItemTypes', ['Id', 'Name']), game.table('CorpseTypeTags')
  ])
  const out = corpseTips({ corpses, bases, tags })
  if (Object.keys(out).length < 50) throw new Error(`only ${Object.keys(out).length} corpses: the table changed?`)
  fs.writeFileSync(OUT, JSON.stringify(out))
  console.log(`corpses.json: ${Object.keys(out).length} corpses (${Object.values(out).filter(c => c.m).length} Mirage), patch ${game.version}`)
  // Check these each league: a new droppable corpse with no abilities text yet would hide here.
  const skipped = corpses.map(r => bases[r.BaseItem]?.Name).filter(n => n && !out[n])
  if (skipped.length) console.log(`Left out (no abilities): ${skipped.join('; ')}`)
}

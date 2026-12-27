// The anoints today's Craft lists for each game, and what a search finds among them.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import { findAnoints } from '@/web/woke/craft/anoint'
import { loadAnointRecipes } from '@/web/woke/craft/anoint-load'

const ASKED = ['life', 'fire damage', 'golden oil', 'liquid', 'cri', 'minions deal', 'zzz']
test.each(['poe1', 'poe2'] as const)('Anoints %s', async (game) => {
  const served = globalThis.fetch
  globalThis.fetch = (async (url: string) => new Response(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public', String(url).replace(/^.*?data\//, 'data/').replace(/\?.*$/, ''))))) as typeof fetch
  if (game === 'poe2') Data.useGameData('poe2')
  await Data.init()
  const all = await loadAnointRecipes(game)
  globalThis.fetch = served
  const line = JSON.stringify({ all: all.map(r => [r.name, r.stats, r.oils]), found: ASKED.map(q => [q, findAnoints(all, q).map(r => r.name)]) })
  fs.writeFileSync(path.join(__dirname, `anoints-${game}.json.gz`), gzipSync(line, { level: 9 }))
  expect(all.length).toBeGreaterThan(100)
})

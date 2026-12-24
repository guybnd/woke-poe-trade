// Installed apps read their data from master (main/src/woke/live-data.ts), and
// players update when they like. A file or a version file entry the last
// released app asks for must stay, whatever this app still uses: without its
// entry, a language gets no data update at all. When they can go:
// handbook/decisions.md, "Data".
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { hashData } from '@/assets/bump-data-version.mjs'

// What 1.330.47 downloads: LANGUAGES, SHARED_FILES and POE2_FILES at its tag.
const RELEASED = {
  format: 1,
  poe2Format: 1,
  items: ['en', 'ru', 'cmn-Hant', 'ko', 'poe2/en'],
  files: [
    'tips/bases.json', 'tips/base-extras.json', 'tips/drops.json', 'tips/gems.json', 'tips/items.json', 'tips/uniques.json',
    'tips/unique-extras.json', 'tips/vestigial.json', 'tips/essences.json', 'tips/corpses.json',
    'tips/unique-drop-tiers.json', 'tree/passive-tree.json', 'tree/timeless.json', 'league/viscera.json', 'mod-tiers.json',
    'craft-mods.json', 'league/ninja-icons.json', 'league/vaults.json', 'map-bonuses.json', 'league/patches.json',
    'tips/keywords.json', 'poe2/affinities.json', 'poe2/bespoke-pools.json', 'poe2/areas.json', 'poe2/base-drops.json',
    'poe2/bosses.json', 'poe2/campaign-route.json', 'poe2/corruption.json', 'poe2/forgemarks.json', 'poe2/emotions.json',
    'poe2/corruption-special.json', 'poe2/expedition-mods.json', 'poe2/filter-names.json', 'poe2/gem-levels.json',
    'poe2/item-text.json', 'poe2/maps.json', 'poe2/mod-tiers.json', 'poe2/explicit-pools.json', 'poe2/passive-tree.json',
    'poe2/trials.json', 'poe2/uniques.json', 'poe2/waystone-mods.json', 'poe2/day1-prices.json',
    'poe2/exchange-groups.json', 'poe2/unique-no-trade.json', 'poe2/quest-items.json', 'poe2/keywords.json'
  ]
}

const DATA = path.resolve(__dirname, '../../public/data')
const manifest = JSON.parse(fs.readFileSync(path.join(DATA, 'data-version.json'), 'utf8')) as {
  format: number
  files: Record<string, Record<string, string> | undefined>
  shared: Record<string, string | undefined>
  formats: { poe2: number }
}
const hashOf = (file: string) => {
  const at = path.join(DATA, file)
  return fs.existsSync(at) ? hashData(fs.readFileSync(at, 'utf8')) : 'no such file'
}

describe('the data the last released app downloads from master', () => {
  it('has a version file that app can read', () => {
    expect([manifest.format, manifest.formats.poe2]).toEqual([RELEASED.format, RELEASED.poe2Format])
  })

  it.each(RELEASED.items)('%s: items and stats are there, with their hashes', folder => {
    expect(manifest.files[folder]).toEqual({ items: hashOf(`${folder}/items.ndjson`), stats: hashOf(`${folder}/stats.ndjson`) })
  })

  it('every other file is there, with its hash', () => {
    expect(Object.fromEntries(RELEASED.files.map(f => [f, manifest.shared[f]]))).toEqual(Object.fromEntries(RELEASED.files.map(f => [f, hashOf(f)])))
  })
})

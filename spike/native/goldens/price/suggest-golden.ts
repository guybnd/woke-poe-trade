// "Add a mod" before anything is typed: what today's empty box lists, with
// nothing, the item's first lines and a build to go by.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { STATS_ITERATOR } from '@/assets/data'
import { setWantedMods } from '@/web/price-check/filters/wanted-mods'
import { poe1KindOf } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { pobItemText } from '@/web/woke/pob-builds/item-text'
import { searchAddIndex, sharedAddIndex } from '@/web/woke/price-insight/add-mod-search'
import { buildStats, popularStats, rollsOf, suggestAdds } from '@/web/woke/price-insight/add-mod-suggest'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

const piece = (rarity: string, base: string, mods: string[]) => ({ rarity, name: 'Test Item', base, sockets: '', implicits: [], mods }) as any
const BUILD = {
  poe1: [
    { slot: 'Boots', item: piece('RARE', 'Wool Shoes', ['+30 to Dexterity', '30% increased Movement Speed', '+40 to maximum Life']) },
    { slot: 'Ring 1', item: piece('RARE', 'Gold Ring', ['+60 to maximum Life', '+30% to Cold Resistance', 'Adds 3 to 9 Fire Damage to Attacks']) },
    { slot: 'Weapon 1', item: piece('MAGIC', 'Driftwood Wand', ['30% increased Spell Damage', '12% increased Cast Speed']) },
    { slot: 'Jewel', item: piece('RARE', 'Cobalt Jewel', ['7% increased maximum Life', '12% increased Cast Speed']) }
  ],
  poe2: [
    { slot: 'Boots', item: piece('RARE', 'Wrapped Sandals', ['+30 to Dexterity', '30% increased Movement Speed', '+40 to maximum Life']) },
    { slot: 'Ring 1', item: piece('RARE', 'Gold Ring', ['+60 to maximum Life', '+30% to Cold Resistance', 'Adds 3 to 9 Fire Damage to Attacks']) },
    { slot: 'Weapon 1', item: piece('MAGIC', 'Withered Wand', ['30% increased Spell Damage', '12% increased Cast Speed']) },
    { slot: 'Jewel', item: piece('RARE', 'Sapphire', ['12% increased Cast Speed', '8% increased maximum Energy Shield']) }
  ]
}

export function writeSuggest (game: 'poe1' | 'poe2') {
  const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../renderer/public/data', f), 'utf-8'))
  setWantedMods(read('wanted-mods.json'))
  const file = read(game === 'poe2' ? 'poe2/mod-tiers.json' : 'craft-mods.json')
  const index = sharedAddIndex(STATS_ITERATOR, 'item')
  const lines = [JSON.stringify({ build: BUILD[game].map(b => [b.slot, pobItemText(b.item)]) })]
  const seen = new Set<string>()
  for (const id of (game === 'poe1' ? ['items', 'items-new-league'] : ['poe2']).flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr()) continue
    const item = res.value
    const kind = item.rarity === 'Unique' ? null : (game === 'poe2' ? poe2KindOf : poe1KindOf)(item, file)
    const key = `${kind}|${item.category}|${item.rarity}`
    if (seen.has(key)) continue
    seen.add(key)
    const rolls = kind ? rollsOf(game, kind, file) : null
    const own = item.statsByType.map(s => s.stat.ref)
    const build = buildStats(BUILD[game], item.category)
    const list = (build: string[], have: string[], picked: string[]) => rolls && suggestAdds(index, { rolls, build, popular: popularStats(item), have, picked }).map(s => [s.entry.ref, s.from])
    lines.push(JSON.stringify({
      id, text, own, build,
      empty: list([], [], []), like: list([], own, own.slice(0, 3)), totals: list([], ['+#% total Elemental Resistance', '+# total maximum Life'], ['+# total maximum Life']), mine: list(build, own, own),
      typed: ['life', 'speed', 'res'].map(q => searchAddIndex(index, q, 'all', 12, [], undefined, undefined, new Set(build)).map(h => [h.entry.ref, h.kind]))
    }))
  }
  fs.writeFileSync(path.join(__dirname, `suggest-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length - 1} items`)
}

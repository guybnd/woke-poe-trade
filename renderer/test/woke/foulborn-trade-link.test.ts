// The side list's trade link for a Foulborn kind searches the stat the price
// check reads on that item: a wording can be local on one item and global on
// another. PoE 1 only: PoE 2 has no Foulborn items.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { loadGameData } from '../helpers/game-data'
import { uniqueDetails } from '@/web/woke/search/unique-details'

vi.mock('@/web/woke/shared/trade-status', () => ({ priceCheckTradeStatus: () => ({ option: 'securable' }) }))
beforeAll(loadGameData)

const uniques = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/tips/uniques.json'), 'utf8'))

async function idsFor (name: string, adds: RegExp): Promise<string[]> {
  const { foulKindUrl } = await import('@/web/woke/related-family/unique-info-trade')
  const kind = uniqueDetails(name, uniques, null)!.foulborn.find(k => k.adds.some(a => adds.test(a)))!
  const url = foulKindUrl('Standard', 'www.pathofexile.com', { name, type: uniques[name].b }, kind.adds)
  const query = JSON.parse(new URL(url).searchParams.get('q')!).query
  expect(query.type).toBe(uniques[name].b)
  return query.stats[0].filters.map((f: { id: string }) => f.id)
}

describe('a Foulborn kind\'s trade link', () => {
  it('asks for the local stat on the item that has it', async () => {
    // Attack speed on an axe, Armour and Energy Shield on armour pieces.
    expect(await idsFor("Moonbender's Wing", /increased Attack Speed/)).toContain('explicit.stat_210067635')
    expect(await idsFor('Bramblejack', /to Armour/)).toContain('explicit.stat_3484657501')
    expect(await idsFor('Snakebite', /to maximum Energy Shield/)).toContain('explicit.stat_4052037485')
  })
  it('asks for the global one elsewhere', async () => {
    // Impale: the second stat is a weapon's, this is body armour.
    expect(await idsFor("Great Old One's Ward", /chance to Impale/)).toContain('explicit.stat_3739863694')
    expect(await idsFor("Asenath's Mark", /Cooldown Recovery Rate/)).toContain('explicit.stat_1004011302')
  })
})

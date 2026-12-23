// What the item reader (src/parser) makes of every item copy in the fixtures,
// both games, held against testing/fixtures/item-readings. A change there
// should be one you meant: look at the difference, then run with -u.
import path from 'path'
import { afterAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { FIXTURES, fixture, fixtureFiles } from '../helpers/game-data'
import { itemReading } from '../helpers/item-reading'

function readings (folder: string): string {
  return fixtureFiles(folder, '.txt').map(file => {
    const res = parseClipboard(fixture(`${folder}/${file}`))
    return `== ${file}\n${res.isOk() ? itemReading(res.value) : `error ${res.error}`}\n`
  }).join('\n')
}

describe('item readings', () => {
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it('PoE 1', async () => {
    Data.useGameData('poe1')
    useGameReader(null)
    await Data.init('en')
    await expect(readings('items')).toMatchFileSnapshot(path.join(FIXTURES, 'item-readings/poe1.txt'))
  })

  it('PoE 2', async () => {
    Data.useGameData('poe2')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    await Data.init('en')
    await expect(readings('poe2')).toMatchFileSnapshot(path.join(FIXTURES, 'item-readings/poe2.txt'))
  })
})

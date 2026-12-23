// The loot filter reads the reference PoE 2 filter's text: its header, and
// which rule takes a currency or a waystone.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

const TEXT = fs.readFileSync(path.join(__dirname, '../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8')
const doc = parseFilter(TEXT)

beforeAll(() => { lootGame.value = 'poe2' })
afterAll(() => { lootGame.value = 'poe1' })

describe('a PoE 2 filter file', () => {
  it('reads its header, and writes it back unchanged', () => {
    expect(doc.isNeverSink).toBe(true)
    expect(doc.strictness).toBe('1-REGULAR')
    expect(serializeFilter(doc)).toBe(TEXT)
  })

  it('finds the rule for currency and waystones (Alt+F)', () => {
    const m = matchItem(doc, itemFacts(['Item Class: Stackable Currency', 'Rarity: Currency', 'Divine Orb', '--------', 'Stack Size: 1/20'].join('\n'), null))
    expect(m.final?.block).toMatchObject({ type: 'currency', tier: 's' })
    expect(m.visibility).toBe('Show')
    const w = matchItem(doc, itemFacts(['Item Class: Waystones', 'Rarity: Normal', 'Waystone (Tier 9)', '--------', 'Waystone Tier: 9', '--------', 'Item Level: 80'].join('\n'), null))
    expect(w.final?.block).toMatchObject({ type: 'waystones', tier: 'waystone_t9' })
  })
})

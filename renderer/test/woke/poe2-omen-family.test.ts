import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { omenCraft } from '@/web/woke/related-family/poe2/family'
import { craftOf, readOmens } from '@/web/woke/search/poe2/omens'

const DATA = join(__dirname, '../../public/data/poe2')
const items = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
const text = JSON.parse(readFileSync(join(DATA, 'item-text.json'), 'utf8')).stackables as Record<string, { text?: string }>
const omens = readOmens(items, n => text[n]?.text).filter(o => o.name.startsWith('Omen of '))

// The price check's sibling list (by name) and Ctrl+Space's omen guide (by
// effect text) group every omen the same way.
const SAME: Record<string, string> = { exalt: 'exalt', regal: 'regal', alch: 'alch', annul: 'annul', chaos: 'chaos', divine: 'divine', chance: 'chance', vaal: 'vaal', essence: 'essence', desecrate: 'desecrate' }

describe('PoE 2 omen siblings on price check', () => {
  it('groups every crafting omen by the craft its effect changes', () => {
    for (const o of omens) {
      const byText = craftOf(o).id
      const byName = omenCraft(o.name)?.[0] ?? null
      expect(byName, o.name).toBe(SAME[byText] ?? null)
    }
  })
  it('labels the family by the item it changes', () => {
    expect(omenCraft('Omen of Sinistral Exaltation')).toEqual(['exalt', 'Exalted Orb'])
    expect(omenCraft('Omen of Light')).toEqual(['annul', 'Orb of Annulment'])
    expect(omenCraft('Omen of Resurgence')).toBeNull()
    expect(omenCraft('Exalted Orb')).toBeNull()
  })
})

// PoE 2 essence tooltips mark each slot's mod prefix or suffix, from the game's
// mod table (Guy, 20 Dec: Perfect Essence of Command's Sceptre line is a suffix).
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { poe2StackableTip, withEssenceAffixes } from '@/web/woke/ui/tooltip/poe2/tip'

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/poe2', f), 'utf8'))
const file = read('mod-tiers.json')
const text = read('item-text.json').stackables as Record<string, { text?: string, help?: string }>
const marks = (name: string) => withEssenceAffixes(poe2StackableTip(name, text[name] as never), name, file)
  .sections.flat().filter(l => l[0]?.tags).map(l => [l[0].text.trim(), l[0].affix])

describe('PoE 2 essence prefix / suffix', () => {
  it('Perfect Essence of Command: the Sceptre aura line is a suffix', () => {
    expect(marks('Perfect Essence of Command')).toEqual([['Sceptre:', 'S']])
  })

  it('every essence row with a slot gets a mark', () => {
    const essences = Object.keys(text).filter(n => /\bEssence\b/.test(n) && /:/.test(text[n].text ?? ''))
    expect(essences.length).toBeGreaterThan(30)
    const missing = essences.flatMap(n => marks(n).filter(([, a]) => !a).map(([slot]) => `${n} ${slot}`))
    expect(missing).toEqual([])
  })

  it('a line worded unlike the table takes the essence\'s one kind (Sorcery: all prefixes)', () => {
    expect(marks('Essence of Sorcery').map(([, a]) => a)).toEqual(['P', 'P'])
    expect(marks('Essence of Seeking').map(([, a]) => a)).toEqual(['S', 'S', 'S'])
  })

  it('leaves a non-essence alone', () => {
    const tip = poe2StackableTip('Orb of Alchemy', text['Orb of Alchemy'] as never)
    expect(withEssenceAffixes(tip, 'Orb of Alchemy', file)).toEqual(tip)
  })
})

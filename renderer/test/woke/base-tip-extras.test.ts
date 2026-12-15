// A gear base's tooltip line on the item level its best tiers need (tooltip
// audit pick I7), on the real tier data.
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { topTierLines } from '@/web/woke/ui/tooltip/base-tip-extras'

const data = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/mod-tiers.json'), 'utf8'))
const text = (key: string) => topTierLines(data, key)?.map(l => l.map(p => p.text).join('')).join('\n')

describe('top tier lines', () => {
  it('names the three highest item levels, highest first, one a line', () => {
    const got = text('Boots_dex')!.split('\n')
    expect(got.slice(0, 3)).toEqual(['Top tier needs', 'Movement Speed: item level 86', 'Suppression: item level 85'])
    expect(got[3]).toMatch(/: item level 84$/)
    expect(got).toHaveLength(4)
    expect(got.join('\n')).toContain('Resistances')
  })
  it('counts the three resistances once', () => {
    expect(text('Rings')!.match(/Resistances/g)).toHaveLength(1)
  })
  it('has no line for a class the data lacks', () => {
    expect(topTierLines(data, 'Flasks')).toBeNull()
  })
})

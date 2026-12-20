// PoE 2 data gaps from the 2026-12-20 data hunt: a unique with no Ctrl+Space
// text, a unique with no picture, and uniques searched by a name trade2 no
// longer lists.
import fs from 'node:fs'
import path from 'node:path'
import { describe, it, expect } from 'vitest'

const DATA = path.join(__dirname, '../../public/data/poe2')
const items = fs.readFileSync(path.join(DATA, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
  .map(l => JSON.parse(l) as { name: string, refName: string, namespace: string, icon?: string, localArt?: string, unique?: { base: string } })
const uniques = (JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8')) as { uniques: Record<string, { base: string, explicit?: string[] }> }).uniques

describe('PoE 2 data hunt, 20 Dec', () => {
  it('has the wiki mod lines for Aegis Aurora', () => {
    expect(uniques['Aegis Aurora']).toMatchObject({ base: 'Deified Crest Shield' })
    expect(uniques['Aegis Aurora'].explicit).toContain('Recover Energy Shield equal to 2% of Armour over 4 seconds when you Block')
  })

  it('gives Caged Mammoth a picture (its base\'s, as poe.ninja shows it)', () => {
    const line = items.find(i => i.namespace === 'UNIQUE' && i.name === 'Caged Mammoth')!
    expect(line.icon).toMatch(/^https:\/\/web\.poecdn\.com\//)
  })

  it('searches renamed uniques by the name they show and trade2 lists', () => {
    for (const name of ['The Road Warrior', 'Byrnabas', 'Splinter of Lorrata']) {
      const lines = items.filter(i => i.namespace === 'UNIQUE' && i.name === name)
      expect(lines.length, name).toBeGreaterThan(0)
      expect(lines.map(i => i.refName), name).toEqual(lines.map(() => name))
      // One line per base.
      expect(new Set(lines.map(i => i.unique?.base)).size, name).toBe(lines.length)
    }
    expect(items.some(i => ['The Immortan', 'Brynabas', 'Splinter of Loratta'].includes(i.refName))).toBe(false)
  })
})

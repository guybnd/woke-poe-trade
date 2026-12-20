// Every gear tooltip says what it needs, attributes included, in both games:
// PoE 1 bases and uniques (tips/bases.json), PoE 2 bases and uniques
// (poe2/base-drops.json reqs; a unique's attributes are its base's).
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { baseTip, uniqueTip } from '@/web/woke/ui/tooltip/tip-content'
import type { TipBase, TipModel, TipUnique } from '@/web/woke/ui/tooltip/tip-content'
import { poe2UniqueTip, needsLine } from '@/web/woke/ui/tooltip/poe2/tip'
import { Poe2Uniques } from '@/assets/data/poe2/wiki'

const DATA = path.join(__dirname, '../../public/data')
const json = (f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8'))
const requires = (m: TipModel) => m.sections.flat().map(l => l.map(p => p.text).join('')).find(t => t.startsWith('Requires'))

describe('PoE 1', () => {
  const bases = json('tips/bases.json') as Record<string, TipBase>
  const uniques = json('tips/uniques.json') as Record<string, TipUnique>
  it('a base says its level and attributes', () => {
    expect(requires(baseTip('Vaal Regalia', bases['Vaal Regalia']))).toBe('Requires Level 68, 194 Int')
  })
  it("a unique says its base's attributes", () => {
    const kaom = uniques["Kaom's Heart"]
    expect(requires(uniqueTip("Kaom's Heart", kaom, bases[kaom.b!]))).toMatch(/^Requires Level 68, \d+ Str$/)
  })
})

describe('PoE 2', () => {
  const file = json('poe2/base-drops.json')
  const needs = (name: string) => { const r = file.reqs[name]; return r && { level: r[0], str: r[1], dex: r[2], int: r[3] } }
  const uniques = new Poe2Uniques(json('poe2/uniques.json'))
  it('a base says its level and attributes', () => {
    expect(needsLine(needs('Obliterator Bow'))?.map(p => p.text).join('')).toBe('Requires: Level 78, 163 Dex')
  })
  it("a unique says its own level and its base's attributes", () => {
    const u = uniques.get('Abyssus')!
    expect(requires(poe2UniqueTip('Abyssus', u, needs(u.base!)))).toMatch(/^Requires: Level 58, \d+ Str$/)
  })
  it('a unique on a base with no attributes says only its level', () => {
    const u = uniques.get("Hinekora's Sight")!
    expect(requires(poe2UniqueTip("Hinekora's Sight", u, needs(u.base!)))).toBe(`Requires: Level ${u.level}`)
  })
  it('every unique on gear with attributes shows them', () => {
    const missing: string[] = []
    for (const [name, u] of Object.entries(json('poe2/uniques.json').uniques as Record<string, { base?: string }>)) {
      const n = u.base ? needs(u.base) : undefined
      if (!n || !(n.str || n.dex || n.int)) continue
      const line = requires(poe2UniqueTip(name, uniques.get(name)!, n)) ?? ''
      if (!/(Str|Dex|Int)/.test(line) && !/no Attribute Requirements/i.test(JSON.stringify(uniques.get(name)))) missing.push(name)
    }
    expect(missing).toEqual([])
  })
})

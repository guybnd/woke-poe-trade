// The loot filter's safety pass: names a game patch dropped or renamed don't
// reach the written filter, as one unknown name makes PoE 2 refuse all of it.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterEach, describe, expect, it } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { filterNames, keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { FilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { poe2NameCheck } from '@/web/woke/loot-filter/poe2/names2'
import { buildFilterNames } from '../../../scripts/build-poe2-filter-names.mjs'

const DIR = path.join(__dirname, '../../../../testing/fixtures/filters/neversink2')
const texts = fs.readdirSync(DIR).filter(f => f.endsWith('.gz')).map(f => zlib.gunzipSync(fs.readFileSync(path.join(DIR, f))).toString('utf8'))

// Every name NeverSink's filter uses: today's game, which loads it.
function namesOf (text: string) {
  const out = { bases: new Set<string>(), classes: new Set<string>() }
  for (const b of parseFilter(text).blocks) {
    if (b.disabled) continue
    for (const c of b.conditions) {
      if (c.key === 'BaseType') c.values.forEach(v => out.bases.add(v))
      if (c.key === 'Class') c.values.forEach(v => out.classes.add(v))
    }
  }
  return out
}
const today = (text: string): FilterNames => ({ ...namesOf(text), renamed: {} })
// 1.0, as its patch notes have it.
function launch (text: string): FilterNames {
  const n = namesOf(text)
  n.classes.delete('Shields')
  for (const c of ['Tower Shields', 'Crest Shields', 'Targes']) n.classes.add(c)
  n.bases.delete('Sword Spear')
  n.bases.add('Bladed Spear')
  return { ...n, renamed: { 'Sword Spear': 'Bladed Spear' } }
}
const FILTER = [
  'Show # $type->a $tier->1', '\tClass == "Boots" "Shields"', '\tBaseType == "Sword Spear" "Gone Spear"', '\tSetFontSize 40', '',
  'Hide # $type->a $tier->2', '\tBaseType == "Gone Spear"', '',
  'Show # $type->a $tier->3', '\tBaseType "Gone"', '\tBaseType == "Waystone (Tier 15)" "Gold"', '',
  'Show # $type->a $tier->4', '\tClass != "Shields"', '\tBaseType "Spear"', '',
  'Show # $type->a $tier->5', '\tBaseType == "Plain Spear" "Round Spear" "Long Spear" "Short Spear" "Odd Spear" "Even Spear" "Red Spear"', ''
].join('\n')
const small: FilterNames = {
  bases: new Set(['Bladed Spear', 'Plain Spear', 'Round Spear', 'Long Spear', 'Short Spear', 'Odd Spear', 'Even Spear', 'Red Spear', 'Blue Spear']),
  classes: new Set(['Boots', 'Tower Shields', 'Crest Shields', 'Targes', 'Helmets', 'Gloves']),
  renamed: { 'Sword Spear': 'Bladed Spear' }
}

afterEach(() => { filterNames.value = null })

describe('PoE 2 filter names', () => {
  it('changes nothing with no list, or with the game NeverSink was made for', () => {
    for (const text of texts) {
      for (const names of [null, today(text)]) {
        const doc = parseFilter(text)
        expect(keepGameNames(doc, names)).toBe(0)
        expect(serializeFilter(doc)).toBe(text)
      }
    }
  })

  it("leaves no name 1.0 doesn't have in NeverSink's filter, at every strictness", () => {
    expect(texts.length).toBeGreaterThanOrEqual(7)
    for (const text of texts) {
      const doc = parseFilter(text)
      expect(doc.blocks.length).toBeGreaterThan(100)
      expect(keepGameNames(doc, launch(text))).toBeGreaterThan(0)
      const now = parseFilter(serializeFilter(doc))
      const live = namesOf(serializeFilter(doc))
      expect(live.classes.has('Shields')).toBe(false)
      expect(live.classes.has('Crest Shields')).toBe(true)
      expect(live.bases.has('Sword Spear')).toBe(false)
      // No rule lost: every one still has something to match.
      expect(now.blocks.filter(b => b.disabled).length).toBe(parseFilter(text).blocks.filter(b => b.disabled).length)
    }
  })

  it('swaps, trims and switches off', () => {
    filterNames.value = small
    // A bad-list guard would stop a filter this small; let it pass here.
    const padded = parseFilter(FILTER + Array.from({ length: 12 }, (_, i) => `Show\n\tClass == "${['Boots', 'Helmets', 'Gloves', 'Targes'][i % 4]}"\n`).join('\n'))
    expect(keepGameNames(padded)).toBe(4)
    const [a, b, c, d] = padded.blocks
    expect(a.conditions.map(x => x.values)).toEqual([['Boots', 'Tower Shields', 'Crest Shields', 'Targes'], ['Bladed Spear']])
    expect(b.disabled).toBe(true)
    expect(c.disabled).toBe(true)
    expect(d.conditions.map(x => [x.key, x.values])).toEqual([['Class', ['Tower Shields', 'Crest Shields', 'Targes']], ['BaseType', ['Spear']]])
    expect(serializeFilter(padded)).toContain('#Hide # $type->a $tier->2\n#\tBaseType')
  })

  it('leaves the filter alone when the list misses too much of it', () => {
    const text = texts[1]
    const half = [...namesOf(text).bases].filter((_, i) => i % 2)
    const doc = parseFilter(text)
    expect(keepGameNames(doc, { ...today(text), bases: new Set(half) })).toBe(0)
    expect(serializeFilter(doc)).toBe(text)
  })

  it('takes only a whole list from the file, and the shipped one is readable', () => {
    const many = (n: number) => Array.from({ length: n }, (_, i) => `N${i}`)
    expect(readFilterNames({ version: '1.0', bases: many(600), classes: many(30), renamed: { a: 'b' } })?.renamed).toEqual({ a: 'b' })
    expect(readFilterNames({ version: '1.0', bases: many(10), classes: many(30), renamed: {} })).toBeNull()
    expect(readFilterNames({ version: null, bases: many(600), classes: many(30), renamed: {} })).toBeNull()
    expect(readFilterNames(null)).toBeNull()
    const shipped = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/filter-names.json'), 'utf8'))
    expect(readFilterNames(shipped) !== null).toBe(shipped.version !== null)
  })

  it('is in every filter the app writes, and an own rule can name the new classes', () => {
    const text = texts[1]
    filterNames.value = launch(text)
    const source = parseFilter(text)
    const out = serializeFilter(applyEdits2(source, defaultPoe2Loot()))
    expect(namesOf(out).classes.has('Shields')).toBe(false)
    // NeverSink's own copy isn't touched.
    expect(serializeFilter(source)).toBe(text)
    expect(poe2NameCheck(source)('Class', 'Targes')).toBe(true)
  })
})

describe('the names file build', () => {
  it('finds a rename by the base\'s id', () => {
    const cls = [{ Id: 'Spear', Name: 'Spears' }]
    const first = buildFilterNames('0.5', [{ Id: 's1', Name: 'Sword Spear' }, { Id: 's2', Name: 'Old' }, { Id: 'x', Name: '' }], cls)
    expect(first.file).toEqual({ version: '0.5', bases: ['Old', 'Sword Spear'], classes: ['Spears'], renamed: {} })
    const next = buildFilterNames('1.0', [{ Id: 's1', Name: 'Bladed Spear' }, { Id: 's2', Name: 'Old' }], cls, first.ids)
    expect(next.file.renamed).toEqual({ 'Sword Spear': 'Bladed Spear' })
    const third = buildFilterNames('1.1', [{ Id: 's1', Name: 'Final Spear' }], cls, next.ids, next.file.renamed)
    expect(third.file.renamed).toEqual({ 'Bladed Spear': 'Final Spear', 'Sword Spear': 'Final Spear' })
  })
})

// The loot filter's safety pass: names a game patch dropped or renamed don't
// reach the written filter, as one unknown name makes PoE 2 refuse all of it.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterEach, describe, expect, it } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { droppedNames, filterNames, keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { FilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { applyEdits2, defaultPoe2Loot, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { poe2NameCheck } from '@/web/woke/loot-filter/poe2/names2'
import { buildFilterNames, checkNotes, neverSinkNames } from '../../../scripts/build-poe2-filter-names.mjs'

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
  it('lists a base in the capitals filters use, and never swaps to a placeholder', () => {
    const t = (o: Record<string, string>) => Object.entries(o).map(([Id, Name]) => ({ Id, Name }))
    const was = { a: 'Fist Of Kalguur', b: 'Round Spear', c: 'Shared Ring', d: 'Shared Ring' }
    const { file } = buildFilterNames('1.0', t({ a: 'Hand Of Kalguur', b: '[UNUSED] Round Spear', c: 'New Ring', d: '[DNT] Shared Ring', e: 'Blade Of The Dawn' }), [], was)
    expect(file.bases).toEqual(expect.arrayContaining(['Blade Of The Dawn', 'Blade of the Dawn', 'Hand of Kalguur']))
    expect(file.renamed).toEqual({ 'Fist Of Kalguur': 'Hand Of Kalguur', 'Fist of Kalguur': 'Hand Of Kalguur', 'Shared Ring': 'New Ring' })
  })

  // scripts/poe2-base-ids.json: the base table as last read from the game.
  it("a base NeverSink spells with other capitals than the game's table stays in its filters", () => {
    const ids = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../scripts/poe2-base-ids.json'), 'utf8')) as Record<string, string>
    const table = Object.entries(ids).map(([Id, Name]) => ({ Id, Name }))
    const used = neverSinkNames()
    const classes = [...used.Class].map(n => ({ Id: n, Name: n }))
    const { file } = buildFilterNames('x', table, classes, {}, {}, used.BaseType)
    const inGame = new Set(Object.values(ids).map(n => n.toLowerCase()))
    for (const text of texts) {
      expect(droppedNames(parseFilter(text), readFilterNames(file)).split('|').filter(n => inGame.has(n.toLowerCase()))).toEqual([])
    }
  })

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

describe('your own changes on top', () => {
  const text = texts[1]
  it('put no dropped name back, and follow a rename', () => {
    filterNames.value = launch(text)
    const source = parseFilter(text)
    const s = defaultPoe2Loot()
    const rule = (id: number, key: string, value: string) => ({ id, name: 'r', on: true, visibility: 'Show' as const, patch: {}, conditions: [{ key, op: '==', count: null, values: [value] }] })
    s.gearRanks = { 'Sword Spear': 1 }
    s.moves = [{ type: 'rr', base: 'Sword Spear', to: 't1_top' }]
    s.rules = [rule(1, 'Class', 'Shields'), rule(2, 'BaseType', 'Sword Spear'), rule(3, 'BaseType', 'Never Was')]
    const doc = applyEdits2(source, s)
    const out = serializeFilter(doc)
    const live = namesOf(out)
    expect([live.classes.has('Shields'), live.bases.has('Sword Spear'), live.bases.has('Never Was')]).toEqual([false, false, false])
    // Two rules kept, in today's names.
    const mine = doc.blocks.filter(b => b.added && !b.disabled).map(b => b.conditions[0].values)
    expect(mine).toEqual([['Tower Shields', 'Crest Shields', 'Targes'], ['Bladed Spear']])
    expect(s.rules[0].conditions[0].values).toEqual(['Shields'])
  })

  it('a rule NeverSink has switched off vouches for nothing', () => {
    filterNames.value = launch(text)
    const off = parseFilter(text.replace(/^Show/gm, '#Show'))
    expect(poe2NameCheck(off)('BaseType', 'Never Was')).toBe(false)
    expect(poe2NameCheck(parseFilter('#Show\n#\tBaseType == "Never Was"\n'))('BaseType', 'Never Was')).toBe(false)
  })

  it('says which names a saved filter lost', () => {
    expect(droppedNames(parseFilter(text))).toBe('')
    expect(droppedNames(parseFilter(text), launch(text))).toBe('Shields')
    expect(normalizePoe2Loot({ ...defaultPoe2Loot(), savedNames: 'Shields' }).savedNames).toBe('Shields')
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
  it("GGG's 1.0 list: every rename lands, by id or from the notes, and the check reads clean", () => {
    const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../scripts', f), 'utf8'))
    // 0.5.5.10's base table, kept as it was before the 1.0 run moved scripts/poe2-base-ids.json on.
    const lastIds: Record<string, string> = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2/base-ids-0.5.5.10.json'), 'utf8'))
    const notes = read('poe2-1.0-filter-notes.json')
    expect(Object.keys(notes.renamed).length).toBe(54)
    // 1.0's tables as the notes describe them: half the renames keep their id,
    // half come back under a new one (the ids can't find those).
    const removed = new Set<string>(notes.removed)
    const renames = Object.entries(notes.renamed as Record<string, string>)
    const byId = new Map(renames.filter((_, i) => i % 2 === 0))
    const moved = new Map(renames.filter((_, i) => i % 2 === 1))
    const bases = Object.entries(lastIds)
      .filter(([, name]) => !removed.has(name) && !moved.has(name))
      .map(([Id, Name]) => ({ Id, Name: byId.get(Name) ?? Name }))
    for (const name of moved.values()) bases.push({ Id: `new/${name}`, Name: name })
    for (const list of Object.values(notes.newItems as Record<string, string[]>)) for (const name of list) bases.push({ Id: `new/${name}`, Name: name })
    const classes = ['Tower Shields', 'Crest Shields', 'Targes', 'Bucklers', 'Rings', 'Amulets', 'Belts'].map(Name => ({ Id: Name, Name }))
    const without = buildFilterNames('1.0', bases, classes, lastIds)
    expect(checkNotes(without.file, notes).filter(l => l.includes('not in the renames'))).toHaveLength(moved.size)
    const built = buildFilterNames('1.0', bases, classes, lastIds, {}, [], notes.renamed)
    expect(built.file.renamed).toMatchObject(notes.renamed)
    expect(checkNotes(built.file, notes)).toEqual([])
    // A filter of today with a removed base and a renamed one loads in 1.0.
    // (Mostly names that stay: a list that misses a quarter of a filter is left alone.)
    const doc = parseFilter(['Show', '  BaseType == "Marching Mace" "Sword Spear" "Divine Orb" "Chaos Orb" "Exalted Orb" "Regal Orb" "Gold Amulet" "Azure Amulet" "Amber Amulet"',
      '  Class == "Shields" "Rings" "Amulets" "Belts" "Bucklers"', ''].join(String.fromCharCode(10)))
    keepGameNames(doc, { bases: new Set(built.file.bases), classes: new Set(built.file.classes), renamed: built.file.renamed })
    const text = serializeFilter(doc)
    expect(text).toContain('"Bladed Spear"')
    expect(text).not.toContain('Marching Mace')
    expect(text).not.toContain('"Shields"')
  })

  it("1.0's real names file takes every rename GGG published", () => {
    const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, f), 'utf8'))
    const file = read('../../../public/data/poe2/filter-names.json')
    const notes = read('../../../scripts/poe2-1.0-filter-notes.json')
    expect(file.version).toMatch(/^1\./)
    // Where the base's id says otherwise, the id wins: GGG's post has Elemental Armament III
    // become Elemental Conflux, the table gives its id Elemental Confluence (both gems exist).
    const BY_ID: Record<string, string> = { 'Elemental Armament III': 'Elemental Confluence' }
    for (const [from, to] of Object.entries(notes.renamed as Record<string, string>)) {
      expect(file.bases, to).toContain(to)
      expect(file.renamed[from], from).toBe(BY_ID[from] ?? to)
    }
    expect(file.classes).toEqual(expect.arrayContaining(['Tower Shields', 'Crest Shields', 'Targes', 'Bucklers']))
    expect(file.classes).not.toContain('Shields')
  })

  // Patch 1.0.1 (2026-12-17) renamed the Upgrading Forgemarks. NeverSink's
  // 1.0.0c, still in players' caches, names the old ones, which the game now
  // refuses; his 1.0.1 names the new ones (both blocks as he wrote them).
  it("1.0.1's real names file: a 1.0.0 filter's Crimson Forgemarks become Sanguar ones, and 1.0.1's stay", () => {
    const file = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/filter-names.json'), 'utf8'))
    const names = readFilterNames(file)!
    const block = (list: string) => ['Show # %H6 $type->xenotiering $tier->c !xeno_c', `\tBaseType == ${list}`, '\tSetFontSize 42', ''].join('\n')
    // A whole filter has far more names than these (three unknown of five reads as a bad list).
    const rest = ['Show', `\tBaseType == ${[...names.bases].filter(b => /^[A-Z][a-z]+ [A-Z][a-z]+$/.test(b)).slice(0, 40).map(b => `"${b}"`).join(' ')}`, ''].join('\n')
    const old = block('"Crimson Copper" "Crimson Iron" "Crimson Leather" "Crimson Silver" "Scarlet Hide"') + '\n' + rest
    const now = block('"Crimson Iron" "Sanguar Oil" "Sanguar Resin" "Sanguar Thread" "Scarlet Hide"') + '\n' + rest
    const doc = parseFilter(old)
    expect(keepGameNames(doc, names)).toBe(1)
    const base = doc.blocks[0].conditions.find(c => c.key === 'BaseType')!
    expect([...base.values].sort()).toEqual(['Crimson Iron', 'Sanguar Oil', 'Sanguar Resin', 'Sanguar Thread', 'Scarlet Hide'])
    expect(doc.blocks[0].disabled).toBeFalsy()
    const fresh = parseFilter(now)
    expect(droppedNames(fresh, names)).toBe('')
    expect(keepGameNames(fresh, names)).toBe(0)
    expect(serializeFilter(fresh)).toBe(now)
  })
})

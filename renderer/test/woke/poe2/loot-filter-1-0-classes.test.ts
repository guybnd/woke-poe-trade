// PoE 2 1.0's gear classes in the loot filter pages (Gear, Weights, Preview,
// shadow mode): shields split into Tower Shields, Targes and Crest Shields,
// and swords, daggers and axes drop. The pages read their classes from the
// item data (readLists2); every class they write or give a sample must be one
// the 1.0 game has (filter-names.json, read from its files).
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { filterNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { gearClassOf, readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { sweepSamples } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { weightBlocks, defaultWeights2 } from '@/web/woke/loot-filter/poe2/weights2'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const names = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const items = fs.readFileSync(path.join(DATA, 'en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
const ns = (file: string) => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/filters/neversink2', file))).toString('utf8'))

beforeAll(() => { filterNames.value = names })
afterAll(() => { filterNames.value = null })

describe('PoE 2 1.0 gear classes', () => {
  it('shields go by their 1.0 class, from the base tags', () => {
    const tagsOf = (n: string) => items.find(i => i.name === n)!.tags
    expect(gearClassOf('Shield', 'Aged Tower Shield', tagsOf('Aged Tower Shield'))).toBe('Tower Shields')
    expect(gearClassOf('Shield', 'Aureate Targe', tagsOf('Aureate Targe'))).toBe('Targes')
    expect(gearClassOf('Shield', 'Blacksteel Crest Shield', tagsOf('Blacksteel Crest Shield'))).toBe('Crest Shields')
    expect(lists.gear.has('Shields')).toBe(false)
    expect(lists.gear.get('Tower Shields')).toContain('Aged Tower Shield')
    expect(lists.gear.get('Targes')).toContain('Aureate Targe')
    expect(lists.gear.get('Crest Shields')).toContain('Blacksteel Crest Shield')
  })

  it('swords, daggers and axes are gear classes (they drop in 1.0)', () => {
    expect(lists.gear.get('Daggers')).toContain('Arcane Dirk')
    expect(lists.gear.get('One Hand Swords')).toContain('Broadsword')
    expect(lists.gear.get('Two Hand Swords')).toContain('Ancestral Sword')
    expect(lists.gear.get('One Hand Axes')).toContain('Battle Axe')
    expect(lists.gear.get('Two Hand Axes')).toContain('Arched Greataxe')
  })

  it('every gear class the pages use is a class the 1.0 game has', () => {
    const unknown = [...lists.gear.keys()].filter(c => !names.classes.has(c))
    expect(unknown).toEqual([])
  })

  it('a rare Tower Shield sample is taken by NeverSink\'s class rule, as the game would', () => {
    // NeverSink 0.10.4a says "Shields"; the written filter says the 1.0 classes.
    const doc = applyEdits2(ns('3-STRICT.filter.gz'), defaultPoe2Loot())
    const sample = sweepSamples(lists).find(s => s.key === 'gear|Aged Tower Shield|Rare|82')!
    expect(sample.facts.itemClass).toBe('Tower Shields')
    const m = matchItem2(doc, { ...sample.facts, areaLevel: 79 })
    const cls = m.final!.block.conditions.find(c => c.key === 'Class')
    expect(cls?.values).toContain('Tower Shields')
  })

  it("the Weights page's hide rule covers shields and swords by their 1.0 classes", () => {
    const classes = [...lists.gear.keys()].filter(c => !['Charms', 'Life Flasks', 'Mana Flasks'].includes(c)).sort()
    const blocks = weightBlocks({ ...defaultWeights2(), on: true, hideBelow: true }, { basesByRank: new Map(), classes, looks: [] })
    const hide = blocks.find(b => b.visibility === 'Hide')!
    const cls = hide.conditions.find(c => c.key === 'Class')!.values
    expect(cls).toEqual(expect.arrayContaining(['Tower Shields', 'Targes', 'Crest Shields', 'One Hand Swords', 'Daggers']))
    expect(cls).not.toContain('Shields')
  })
})

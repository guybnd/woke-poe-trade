// PoE 2 1.0's new items, from GGG's own list (scripts/poe2-1.0-filter-notes.json,
// pathofexile2.com/news/1420): before anything knows a price for them, NeverSink 2's
// pre-1.0 file and our own filter both show every new currency, augment,
// pinnacle key and coin at every Strictness, and a new shield class's rare shows in maps, once the safety pass
// has 1.0's names. Also: a filter naming a removed base still matches.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterAll, describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import type { ItemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { filterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { ownFilter2Text } from '@/web/woke/loot-filter/poe2/shadow/own2'

const SCRIPTS = path.join(__dirname, '../../../scripts')
const notes = JSON.parse(fs.readFileSync(path.join(SCRIPTS, 'poe2-1.0-filter-notes.json'), 'utf8')) as {
  renamed: Record<string, string>, removed: string[], newItems: Record<string, string[]>
}
const lastIds = JSON.parse(fs.readFileSync(path.join(SCRIPTS, 'poe2-base-ids.json'), 'utf8')) as Record<string, string>

// 1.0's names as GGG's list has them: today's bases, renamed, less the removed,
// plus the new ones; the classes NeverSink names, Shields split in three.
const removed = new Set(notes.removed)
const bases = new Set<string>()
for (const name of Object.values(lastIds)) if (!removed.has(name)) bases.add(notes.renamed[name] ?? name)
for (const list of Object.values(notes.newItems)) for (const n of list) bases.add(n)
bases.add('Gold')

const DIR = path.join(__dirname, '../../../../testing/fixtures/filters/neversink2')
const files = fs.readdirSync(DIR).filter(f => f.endsWith('.gz')).sort()
const ns = files.map(f => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(DIR, f))).toString('utf8')))
const classes = new Set<string>(['Tower Shields', 'Crest Shields', 'Targes'])
for (const doc of ns) for (const b of doc.blocks) for (const c of b.conditions) if (c.key === 'Class') c.values.forEach(v => { if (v !== 'Shields') classes.add(v) })
filterNames.value = { bases, classes, renamed: notes.renamed }
afterAll(() => { filterNames.value = null })

const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
// No prices: launch day, before poe.ninja has the league.
const own = (level: number) => parseFilter(ownFilter2Text({ level, lists, price: () => null, divine: null }))

const written = (doc: FilterDoc) => applyEdits2(doc, defaultPoe2Loot())
const drop = (cls: string, rarity: string, base: string, areaLevel = 80, extra: string[] = []): ItemFacts2 =>
  ({ ...itemFacts2([`Item Class: ${cls}`, `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Doom Grip'] : []), base, '--------', 'Item Level: 81', ...extra].join('\n'), null), areaLevel })

const levels = [...Array(7).keys()]
const newCurrency = notes.newItems['Stackable Currency']
// Everything new that stacks or socketed into gear: currency, augments (soul
// cores, legacies), pinnacle keys, coins. Each with the class the game gives it.
const STACKED = ['Stackable Currency', 'Augment', 'Pinnacle Keys', 'Coin']
const newStacked = STACKED.flatMap(cls => (notes.newItems[cls] ?? []).map(name => ({ cls, name })))
const hiddenIn = (doc: FilterDoc) => newStacked.filter(({ cls, name }) =>
  matchItem2(doc, drop(cls, 'Currency', name, 80, ['Stack Size: 1/20'])).visibility !== 'Show').map(i => i.name)

describe('PoE 2 1.0 new items on launch day, with no prices', () => {
  it('GGG lists 18 new currencies and 16 other new stackables and augments', () => {
    expect(newCurrency).toHaveLength(18)
    expect(newCurrency).toContain('Crimson Iron')
    expect(newStacked).toHaveLength(34)
    expect(newStacked.map(i => i.name)).toEqual(expect.arrayContaining(['Soul Core of Vizoma', 'Legacy of Greentusk', "Sevira's First Signet", "Prospero's Coin"]))
  })

  it("NeverSink 2's file shows every new currency, augment, key and coin at every Strictness", () => {
    for (const lv of levels) {
      const doc = written(ns[lv])
      expect(hiddenIn(doc), files[lv]).toEqual([])
    }
  })

  it('our own filter shows every new currency, augment, key and coin at every Strictness', () => {
    for (const lv of levels) {
      const doc = written(own(lv))
      expect(hiddenIn(doc), `own level ${lv}`).toEqual([])
    }
  })

  it('a rare of each new shield class shows in maps up to Strict, in both', () => {
    const shields = [['Tower Shields', 'Tawhoan Tower Shield'], ['Crest Shields', 'Blacksteel Crest Shield'], ['Targes', 'Golden Targe']] as const
    for (const lv of [0, 1, 2, 3]) {
      for (const doc of [written(ns[lv]), written(own(lv))]) {
        for (const [cls, base] of shields) expect(matchItem2(doc, drop(cls, 'Rare', base, 80)).visibility, `${cls} at ${lv}`).toBe('Show')
      }
    }
  })
})

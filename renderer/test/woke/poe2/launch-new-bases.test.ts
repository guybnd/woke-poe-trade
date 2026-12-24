// PoE 2 1.0's new bases and gems before the 1.0 trade site opens: added to the
// item list from the game's files and GGG's published list
// (refresh-poe2-data.mjs --launch-notes), and new gear bases ranked in our own
// filter by their nearest ranked base (poe2-launch-base-ranks.mjs).
import { describe, it, expect } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { withLaunchNotes, addNewItems } from '../../../scripts/refresh-poe2-data.mjs'
import { launchRanks } from '../../../scripts/poe2-launch-base-ranks.mjs'

const P2 = path.join(__dirname, '../../../public/data/poe2')
const items = fs.readFileSync(path.join(P2, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const json = (f: string) => JSON.parse(fs.readFileSync(path.join(P2, f), 'utf8'))

describe('PoE 2 1.0 new bases and gems', () => {
  it('lists new bases, gems and currency, and keeps the old names for old copies', () => {
    const find = (name: string) => items.find(i => i.name === name)
    expect(find('Plumed Cap')).toMatchObject({ namespace: 'ITEM', craftable: { category: 'Helmet' }, armour: { ev: [279, 279] } })
    expect(find('Grand Targe')).toMatchObject({ craftable: { category: 'Shield' } })
    expect(find('Crimson Iron')).toMatchObject({ namespace: 'ITEM' })
    expect(find('Blade Vortex')).toMatchObject({ namespace: 'GEM' })
    // Renamed by its id (GGG's post names it Elemental Conflux).
    expect(find('Elemental Confluence')).toMatchObject({ namespace: 'GEM' })
    // 0.5's names stay, so a copy of an old item still reads.
    expect(find('Mirage Archer')).toMatchObject({ namespace: 'GEM' })
  })

  it('gives new gems their tooltip text and levels', () => {
    const text = json('item-text.json')
    const levels = json('gem-levels.json')
    for (const n of ['Blade Vortex', 'Elemental Confluence']) {
      expect(text.gems[n], n).toBeTruthy()
      expect(levels.gems[n], n).toBeTruthy()
    }
  })

  it('adds a name once, as a gem when it is one', () => {
    const got = withLaunchNotes([['gem', null, 'Spark', null], ['armour', null, 'Old Cap', null]], ['Spark', 'New Cap', 'New Gem', 'New Cap'], n => n === 'New Gem')
    expect(got).toEqual([['gem', null, 'Spark', null], ['armour', null, 'Old Cap', null], ['launch', null, 'New Cap', null], ['gem', null, 'New Gem', null]])
  })

  it('keeps every old line as it was and adds only the new ones', () => {
    const old = [{ name: 'B', refName: 'B', namespace: 'ITEM', tags: ['old'] }]
    const built = [{ name: 'B', refName: 'B', namespace: 'ITEM', tags: ['new'] }, { name: 'A', refName: 'A', namespace: 'ITEM', tags: [] }]
    expect(addNewItems(old, built)).toEqual([built[1], old[0]])
  })

  it('ranks a new base by its nearest base of the patch before, and leaves the rest unranked', () => {
    const ranks = { from: 'x', x1: [], x2: [], breach: [], r1: ['Top Cap'], r2: [], r3: [], r4: [], j1: [], j2: [], j3: [], j4: [] }
    const cap = (name: string) => ({ name, namespace: 'ITEM', tags: ['dex_armour', 'helmet'], craftable: { category: 'Helmet' } })
    const drops = { 'Top Cap': 75, 'Low Cap': 20, 'New High Cap': 78, 'New Low Cap': 22, 'Old Cap': 50 }
    const out = launchRanks(ranks, ['Top Cap', 'Low Cap', 'New High Cap', 'New Low Cap', 'Renamed Cap'].map(cap), drops, { 'Old Cap': 'Renamed Cap' }, ['Top Cap', 'Low Cap', 'Old Cap'])
    expect(out.r1).toEqual(['New High Cap', 'Top Cap'])
    expect(out.estimated).toEqual(['New High Cap'])
  })

  it('a rerun keeps the earlier estimates marked, and a tie takes the worse rank', () => {
    const ranks = { from: 'x', x1: [], x2: [], breach: [], r1: ['Top Cap', 'High Cap'], r2: [], r3: [], r4: [], j1: [], j2: [], j3: [], j4: [] }
    const cap = (name: string) => ({ name, namespace: 'ITEM', tags: ['dex_armour', 'helmet'], craftable: { category: 'Helmet' } })
    const drops = { 'Top Cap': 65, 'Plain Cap': 65, 'Runemastered Plain Cap': 80, 'New Cap': 65, 'Far Cap': 80, 'High Cap': 78 }
    const names = ['Top Cap', 'Plain Cap', 'Runemastered Plain Cap', 'New Cap', 'Far Cap', 'High Cap']
    // New Cap ties Top Cap (r1) and Plain Cap (unranked): it stays unranked.
    // Far Cap's nearest is a Runemastered copy (not a peer), so High Cap (r1).
    const once = launchRanks(ranks, names.map(cap), drops, {}, ['Top Cap', 'Plain Cap', 'Runemastered Plain Cap', 'High Cap'])
    expect(once.estimated).toEqual(['Far Cap'])
    const twice = launchRanks(once, names.map(cap), drops, {}, ['Top Cap', 'Plain Cap', 'Runemastered Plain Cap', 'High Cap'])
    expect(twice.estimated).toEqual(['Far Cap'])
    expect(twice.r1).toEqual(['Far Cap', 'High Cap', 'Top Cap'])
  })

  it('a renamed base keeps its rank', () => {
    const ranks = { from: 'x', x1: [], x2: [], breach: [], r1: [], r2: ['Old Cap'], r3: [], r4: [], j1: [], j2: [], j3: [], j4: [] }
    const out = launchRanks(ranks, [], {}, { 'Old Cap': 'Renamed Cap' }, ['Old Cap'])
    expect(out.r2).toEqual(['Renamed Cap'])
  })

  it('the shipped ranks list any estimates in a rank; NeverSink 1.0 ranks the new bases', () => {
    const r = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../src/web/woke/loot-filter/poe2/shadow/base-ranks2.json'), 'utf8'))
    for (const n of r.estimated ?? []) expect(['r1', 'r2', 'r3', 'r4'].some(k => r[k].includes(n)), n).toBe(true)
    // Reseeded from NeverSink 2 1.0.0 (scripts/poe2-seed-base-ranks.mjs), gear ranks from his
    // 1.0.3; 1.0's new bases stay listed as estimates, for an older file that doesn't rank them.
    expect(r.from).toMatch(/NeverSink 2 1\.0\.0/)
    expect(r.r1).toContain('Balanced Longsword')
    expect(r.r2).toContain('Ancestral Sword')
    expect(r.r3).toContain('Grand Targe')
  })
})

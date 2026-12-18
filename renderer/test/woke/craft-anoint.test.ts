// Craft's Anoint (PoE 1) / Instil (PoE 2) row on amulets (Guy, 18 Dec, pick A):
// the copy's anoint is read, a notable is found by name or what it does, and
// anointing puts it on the amulet as a step that spends its three oils.
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { passiveList, poe2Passives, withOils } from '@/web/woke/search/lookups/tree'
import { anointRecipes } from '@/web/woke/search/lookups/anoint-list'
import { notableOils } from '@/web/price-check/filters/pseudo/anointments'
import { anointLines, anointRefusal, findAnoints } from '@/web/woke/craft/anoint'
import { anointStep, type SimItem } from '@/web/woke/craft/sim'

const DATA = join(__dirname, '../../public/data')
const FIXTURES = join(__dirname, '../../../testing/fixtures')

const poe1Tree = JSON.parse(readFileSync(join(DATA, 'tree/passive-tree.json'), 'utf8'))
const stats = new Map<string, unknown>(readFileSync(join(DATA, 'en/stats.ndjson'), 'utf8')
  .split('\n').filter(Boolean).map(l => { const s = JSON.parse(l); return [s.ref, s] }))
const poe1 = anointRecipes(withOils(
  passiveList((poe1Tree.nodes as Array<[number, number, number, string, string, string[]]>).map(n => ({ kind: n[3], name: n[4], stats: n[5] })), poe1Tree.clusters.named),
  n => notableOils(n, ref => stats.get(ref))))
const poe2 = anointRecipes(poe2Passives(JSON.parse(readFileSync(join(DATA, 'poe2/passive-tree.json'), 'utf8'))))

const amulet = (anoints?: string[]): SimItem => ({
  game: 'poe1', name: 'Doom Clasp', base: 'Onyx Amulet', itemClass: 'Amulets', rarity: 'rare', itemLevel: 84,
  corrupted: false, mirrored: false, mods: [], kind: 'Amulets', runes: [], runeLines: [], sockets: 0, enchant: null, anoints
} as unknown as SimItem)

describe('the copy\'s anoint', () => {
  it('PoE 1: "Allocates X (enchant)"', () => {
    expect(anointLines(readFileSync(join(FIXTURES, 'items/rare-onyx-amulet-anointed.txt'), 'utf8'))).toEqual(['Whispers of Doom'])
  })
  it('PoE 2: an advanced copy\'s bare lines, two on a Twisted Amulet', () => {
    expect(anointLines(readFileSync(join(FIXTURES, 'poe2/AnointedAmuletAdvanced.txt'), 'utf8'))).toEqual(['Touch of the Grave', 'Shattering Claws'])
  })
  it('a unique jewel\'s own "Allocates" mods aren\'t an anoint (Megalomaniac)', () => {
    const mega = 'Item Class: Jewels\nRarity: Unique\nMegalomaniac\nMedium Cluster Jewel\n--------\nItem Level: 84\n--------\nAdds 4 Passive Skills (enchant)\n--------\nAllocates Pure Agony\nAllocates Disease Vector\n--------\n'
    expect(anointLines(mega)).toEqual([])
  })
  it('none on a plain item', () => {
    expect(anointLines(readFileSync(join(FIXTURES, 'items/rare-body-armour-tiers.txt'), 'utf8'))).toEqual([])
  })
})

describe('PoE 1: anoint with three oils', () => {
  it('finds a notable by its name first, then by what it does', () => {
    expect(findAnoints(poe1, 'whispers')[0].name).toBe('Whispers of Doom')
    const life = findAnoints(poe1, 'maximum life', 50)
    expect(life.length).toBeGreaterThan(5)
    expect(life.every(r => /maximum/i.test(`${r.name} ${r.stats.join(' ')}`) && /life/i.test(`${r.name} ${r.stats.join(' ')}`))).toBe(true)
    expect(findAnoints(poe1, '')).toEqual([])
  })
  it('anointing replaces the notable and spends its three oils', () => {
    const acuity = poe1.find(r => r.name === 'Acuity')!
    const s = anointStep(amulet(['Whispers of Doom']), acuity, 'poe1')
    expect(s.item.anoints).toEqual(['Acuity'])
    expect(s.uses).toEqual(['Clear Oil', 'Violet Oil', 'Black Oil'])
    expect(s.note).toBe('Anointed Acuity (was Whispers of Doom)')
    expect(s.label).toBe('Anoint')
  })
  it('only an amulet that isn\'t corrupted takes one', () => {
    expect(anointRefusal(amulet())).toBeNull()
    expect(anointRefusal({ ...amulet(), corrupted: true })).toMatch(/corrupted/)
    expect(anointRefusal({ ...amulet(), itemClass: 'Rings' })).toMatch(/Only amulets/)
    // A talisman is always corrupted, and still takes one (PoE 1).
    expect(anointRefusal({ ...amulet(), base: 'Wereclaw Talisman', corrupted: true })).toBeNull()
    expect(anointRefusal({ ...amulet(), game: 'poe2', base: 'Wereclaw Talisman', corrupted: true })).toMatch(/corrupted/)
  })
})

describe('PoE 2: instil with three Distilled Emotions', () => {
  it('Efficient Killing takes Envy, Guilt and Paranoia; instilling it is a step', () => {
    const r = findAnoints(poe2, 'efficient killing')[0]
    expect(r.name).toBe('Efficient Killing')
    expect(r.oils.every(o => /Liquid /.test(o))).toBe(true)
    const s = anointStep({ ...amulet(), game: 'poe2' } as SimItem, r, 'poe2')
    expect(s.note).toBe('Instilled Efficient Killing')
    expect(s.label).toBe('Instil')
    expect(s.uses).toEqual(r.oils)
  })
})

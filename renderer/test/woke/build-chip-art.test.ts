import fs from 'fs'
import path from 'path'
import { afterEach, describe, expect, it } from 'vitest'
import { CHIP_ART_TABLES, groupWeapons, weaponArt, offHandArt, defenceArt } from '@/web/woke/loot-filter/build-chip-art'
import { WEAPON_CLASSES, WEAPON_CLASSES2 } from '@/web/woke/loot-filter/build-rules'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

// Your build chips (Loot › Levelling) show a base's art: every weapon class,
// off-hand kind and defence of both games names a real base of that game with
// art (a CDN icon, or PoE 2's shipped game art via localArt), from the real item data.
const pub = path.join(__dirname, '../../public')
function artOf (file: string) {
  const m = new Map<string, boolean>()
  for (const l of fs.readFileSync(path.join(pub, file), 'utf8').split('\n')) {
    if (!l) continue
    const o = JSON.parse(l) as { name: string, namespace: string, icon?: string, localArt?: string, unique?: unknown }
    if (o.namespace !== 'ITEM' || o.unique) continue
    const has = (!!o.icon && o.icon !== '%NOT_FOUND%') || (!!o.localArt && fs.existsSync(path.join(pub, o.localArt)))
    m.set(o.name, (m.get(o.name) ?? false) || has)
  }
  return m
}
const art1 = artOf('data/en/items.ndjson')
const art2 = artOf('data/poe2/en/items.ndjson')
const T = CHIP_ART_TABLES
const noArt = (table: Record<string, { art: string } | string>, art: Map<string, boolean>) =>
  Object.values(table).map(v => typeof v === 'string' ? v : v.art).filter(n => !art.get(n))

afterEach(() => { lootGame.value = 'poe1' })

describe('Your build chip art', () => {
  it('PoE 1: every weapon class, off-hand and defence has art', () => {
    expect(Object.keys(T.WEAPONS1).sort()).toEqual([...WEAPON_CLASSES].sort())
    expect([...noArt(T.WEAPONS1, art1), ...noArt(T.OFF1, art1), ...noArt(T.DEF1, art1)]).toEqual([])
  })
  it('PoE 2: every weapon class, off-hand and defence has art', () => {
    expect(Object.keys(T.WEAPONS2).sort()).toEqual([...WEAPON_CLASSES2].sort())
    expect([...noArt(T.WEAPONS2, art2), ...noArt(T.OFF2, art2), ...noArt(T.DEF2, art2)]).toEqual([])
  })
  it('groups each game\'s weapons by hands, every class once', () => {
    lootGame.value = 'poe1'
    const g1 = groupWeapons(WEAPON_CLASSES)
    expect(g1.map(g => g.label)).toEqual(['One hand', 'Two hand', 'Ranged'])
    expect(g1.flatMap(g => g.classes).sort()).toEqual([...WEAPON_CLASSES].sort())
    expect(g1[2].classes).toEqual(['Bows'])
    expect(weaponArt('Thrusting One Hand Swords')).toMatchObject({ art: 'Rusted Spike', group: 'one' })
    expect(defenceArt('Armour')).toBe('Plate Vest')
    lootGame.value = 'poe2'
    const g2 = groupWeapons(WEAPON_CLASSES2)
    expect(g2.flatMap(g => g.classes).sort()).toEqual([...WEAPON_CLASSES2].sort())
    expect(g2.find(g => g.key === 'ranged')?.classes).toEqual(['Bows', 'Crossbows', 'Traps'])
    expect(g2.find(g => g.key === 'two')?.classes).toContain('Quarterstaves')
    expect(offHandArt('Foci').art).toBe('Twig Focus')
    expect(defenceArt('Armour')).toBe('Rusted Cuirass')
  })
})

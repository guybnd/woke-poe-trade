// Tag icons (Guy's pick B, 2026-12-20, WOKEPOET-1118): every tag a screen
// shows draws the matching passive art from the loaded game's own tree, in
// PoE 1 and PoE 2, and no two tags in one set share an icon.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { RARE_TAGS, tagArtUrl, tagLook } from '@/web/woke/megalo/rare/tags'
import { TAG_ORDER } from '@/web/woke/megalo/pale/affinities'
import { TAGS } from '@/web/woke/megalo/tags'
import { POE2_TAGS } from '@/web/woke/megalo/poe2/tags'

const PUBLIC = path.resolve(__dirname, '../../public')
const GAMES = ['poe1', 'poe2'] as const
const LOOT_BUILD = ['Caster', 'Attack', 'Bow', 'Minion']

describe('tag icons', () => {
  it('Pale Sovereign: each of its 19 tags has its own icon (PoE 2)', () => {
    const arts = TAG_ORDER.map(t => tagLook(t).art)
    expect(arts.every(Boolean)).toBe(true)
    expect(new Set(arts).size).toBe(TAG_ORDER.length)
    // The four defences and Curse/Aura used to share two glyphs.
    expect(['Armour', 'Evasion', 'Energy Shield', 'Resistance'].map(t => tagLook(t).art)).toEqual(['armour', 'evasion', 'energy-shield', 'resistance'])
    expect([tagLook('Curse').art, tagLook('Aura').art]).toEqual(['curse', 'aura'])
  })

  it('Energy Shield is not drawn as Attack (its "shield" word)', () => {
    expect(tagLook('Energy Shield').id).toBe('Energy Shield')
    expect(tagLook('Energy shield').id).toBe('Energy Shield')
    expect(tagLook('Shield').id).toBe('Attack')
  })

  it('Rare jewels: every tag has its own icon (both games)', () => {
    const arts = RARE_TAGS.map(t => t.art)
    expect(new Set(arts).size).toBe(RARE_TAGS.length)
  })

  it('Megalomaniac build tags resolve to a tag look in each game', () => {
    for (const t of [...TAGS, ...POE2_TAGS]) expect(tagLook(t.id).colour).toMatch(/^#/)
    expect(tagLook('Spells').id).toBe('Caster')
    expect(tagLook('Minions').id).toBe('Minion')
    expect(tagLook('Auras').id).toBe('Aura')
  })

  it('every icon a tag names ships for PoE 1 and PoE 2', () => {
    const shared = [...RARE_TAGS.map(t => t.id), ...LOOT_BUILD]
    const names = { poe1: [...shared, ...TAGS.map(t => t.id)], poe2: [...shared, ...TAG_ORDER, ...POE2_TAGS.map(t => t.id)] }
    for (const game of GAMES) {
      for (const n of names[game]) {
        const url = tagArtUrl(n, game)
        if (url) expect(fs.existsSync(path.join(PUBLIC, url)), `${game} ${n} ${url}`).toBe(true)
      }
    }
    expect(tagArtUrl('Fire', 'poe1')).toBe('/images/tag-icons/poe1/fire.webp')
    expect(tagArtUrl('Fire', 'poe2')).toBe('/images/tag-icons/poe2/fire.webp')
    // A tag only one game's tree has art for draws a plain node in the other.
    expect(tagArtUrl('Grenades', 'poe2')).toBe('/images/tag-icons/poe2/grenade.webp')
    expect(tagArtUrl('Grenades', 'poe1')).toBeNull()
    expect(tagArtUrl('Traps', 'poe1')).toBe('/images/tag-icons/poe1/trap.webp')
  })

  it('Megalomaniac skill kinds with a passive of their own show it (PoE 1 and PoE 2)', () => {
    for (const [tag, art] of [['Totems', 'totem'], ['Warcries', 'warcry'], ['Channelling', 'channelling'], ['Corpses', 'corpse'], ['Rage', 'rage'], ['Skill duration', 'duration']]) {
      expect(tagLook(tag).art).toBe(art)
      for (const game of GAMES) expect(tagArtUrl(tag, game)).toBe(`/images/tag-icons/${game}/${art}.webp`)
    }
  })
})

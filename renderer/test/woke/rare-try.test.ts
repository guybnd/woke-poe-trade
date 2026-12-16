// Alt+F on an identified rare, As unidentified (Guy's E, 2026-12-16): the
// parts a tried drop offers in each game, and its score as Rare weights
// gives it.
import { describe, it, expect, afterEach } from 'vitest'
import { defaultWeights } from '@/web/woke/loot-filter/weights'
import type { WeightItem } from '@/web/woke/loot-filter/weights'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { hasLinks, hasMark, hasQuality, ilvlRange, marksInGame, tryDrop, unidDrop, withMark } from '@/web/woke/loot-filter/rare-try'

const MACE: WeightItem = {
  rarity: 'Rare', rank: 'r2', tier: 0, itemLevel: 84, influenced: false, eldritch: false, quality: 0, fractured: false, synthesised: false, fated: false,
  mirrored: false, abyssal: false, strands: 0, enchanted: false, crucible: false, links: 0, rgb: false, corruption: 'no', width: 2, height: 3, old: false
}
const LEVEL = 3

afterEach(() => { lootGame.value = 'poe1' })

describe('Alt+F: try a rare as unidentified', () => {
  it('PoE 1: links, quality, influence; no extra socket', () => {
    lootGame.value = 'poe1'
    const marks = marksInGame().map(m => m.mark)
    expect(marks).toContain('influenced')
    expect(marks).toContain('corrupted')
    expect(marks).not.toContain('extraSocket')
    expect(hasLinks()).toBe(true)
    expect(hasQuality()).toBe(true)
    expect(ilvlRange()).toEqual({ min: 68, max: 86 })
  })

  it('PoE 2: an extra socket chip; no links, quality or influence', () => {
    lootGame.value = 'poe2'
    const marks = marksInGame().map(m => m.mark)
    expect(marks).toContain('extraSocket')
    expect(marks).toContain('corrupted')
    expect(marks).not.toContain('influenced')
    expect(marks).not.toContain('synthesised')
    expect(hasLinks()).toBe(false)
    expect(hasQuality()).toBe(false)
    expect(ilvlRange()).toEqual({ min: 65, max: 82 })
  })

  it('scores the drop: a better drop tier and rank add, a corruption takes (PoE 1)', () => {
    lootGame.value = 'poe1'
    const w = defaultWeights()
    const it0 = unidDrop(MACE)
    const base = tryDrop(w, LEVEL, it0)
    expect(tryDrop(w, LEVEL, { ...it0, tier: 5 }).pts).toBeGreaterThan(base.pts)
    expect(tryDrop(w, LEVEL, { ...it0, links: 6 }).pts).toBeGreaterThan(base.pts)
    const bad = withMark(it0, 'corrupted', true)
    expect(hasMark(bad, 'corrupted')).toBe(true)
    expect(tryDrop(w, LEVEL, bad).pts).toBeLessThan(base.pts)
    const byRank = Object.fromEntries(base.ranks.map(r => [r.key, r.pts]))
    expect(byRank.x1).toBeGreaterThan(byRank.r3)
    expect(base.ranks.find(r => r.key === it0.rank)!.pts).toBe(base.pts)
  })

  it('PoE 2: an extra socket adds to the score', () => {
    lootGame.value = 'poe2'
    const w = defaultWeights()
    const it0 = unidDrop({ ...MACE, itemLevel: 80 })
    const plain = tryDrop(w, LEVEL, it0)
    const sock = tryDrop(w, LEVEL, withMark(it0, 'extraSocket', true))
    expect(sock.pts).toBeGreaterThan(plain.pts)
    expect(sock.counted.has('xsock')).toBe(true)
  })
})

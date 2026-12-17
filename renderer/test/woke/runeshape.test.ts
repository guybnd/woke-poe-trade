// Runeshape scan (PoE 2): rumour matching, reward parsing and the
// Combinations lookup, against RuneTracker's own cases
// (RumourTableTests, RuneCombinationTableTests).
import { describe, it, expect } from 'vitest'
import { matchRumour, matchRumourMap, rateRumourLines, ratingRank } from '@/web/woke/runeshape/rumours'
import { lookupCombination, matchGlyph, parseRewardText, rewardOf, runeFromTooltip, RUNES, scoreRows } from '@/web/woke/runeshape/runes'
import { editDistance, normalizeWords } from '@/web/woke/runeshape/text'
import seed from '@/web/woke/runeshape/data/seed.json'
import { normalizeRuneshapeScanWidget, seedRuneshapeScanWidget } from '@/web/woke/runeshape/widget'

describe('rumours', () => {
  it('names mangled handwriting', () => {
    expect(matchRumour("Nothin' to drink")?.rumour.name).toBe('Nothing to drink')
    expect(matchRumour('Cold as lce')?.rumour.name).toBe('Cold as ice')
    expect(matchRumour('Sulphlte!')?.rumour.name).toBe('Sulphite!')
  })

  it('refuses text that is no rumour', () => {
    for (const t of ['', 'Expedition Logbook', 'USE A LOGBOOK TO CHART THE AREA', '2,265/2,783', 'Fall']) {
      expect(matchRumour(t), t).toBeNull()
    }
  })

  it('names the map a rumour charts, and nothing else', () => {
    expect(matchRumourMap('Sloughed Gully')?.rumour.name).toBe("It's Dry At Least")
    expect(matchRumourMap('Frigid Bluffs')?.rumour.name).toBe('Cold as ice')
    expect(matchRumourMap('Lake of Kalandra')?.rumour.name).toBe('Reflective Waters')
    expect(matchRumourMap('Secluded Temple')?.rumour.name).toBe('Stardrinker')
    expect(matchRumourMap('Biome: Ocean')).toBeNull()
    expect(matchRumourMap('Requires: Waystone')).toBeNull()
  })

  it('stars the best rating, the first on a tie', () => {
    expect(ratingRank('S+')).toBeLessThan(ratingRank('A'))
    expect(ratingRank('?')).toBe(9)
    const rated = rateRumourLines(['Nothing to drink', 'Cold as ice', 'Stardrinker'])
    expect(rated.map(r => r.best)).toEqual([false, true, false])
  })
})

describe('Combinations table', () => {
  it('parses a reward line', () => {
    expect(parseRewardText('10x Divine Orb')).toMatchObject({ key: 'divineorb', quantity: 10 })
    expect(parseRewardText('Divine Orb x3')).toMatchObject({ key: 'divineorb', quantity: 3 })
    expect(parseRewardText('Reward: Uncut Skill Gem (Level 19)')).toMatchObject({ key: 'uncutskillgem', level: 19 })
  })

  it('names a rune by its place in the row, only when the cell count fits', () => {
    expect(lookupCombination('10x Divine Orb', 9, 2)).toBe('power')
    expect(lookupCombination('1Ox Divlne Orb', 9, 2)).toBe('power')
    // The clipped row reads 8 cells: no row of 8 for this reward, so no name.
    expect(lookupCombination('10x Divine Orb', 8, 1)).toBeNull()
    expect(lookupCombination('Nothing like it', 4, 0)).toBeNull()
  })

  it('names the reward for its price', () => {
    expect(rewardOf('10x Divlne Orb')).toEqual({ name: 'Divine Orb', quantity: 10 })
    expect(rewardOf('')).toBeNull()
  })

  it('knows the rewards added in Conquerors of Wraeclast (poe2db, December 2026)', () => {
    // Read off Guy's Combinations panel: each is a 4-cell row.
    expect(rewardOf('1x Ancient Rune of Blades')).toEqual({ name: 'Ancient Rune of Blades', quantity: 1 })
    expect(rewardOf('1x Ancient Rune of Extraction')).toEqual({ name: 'Ancient Rune of Extraction', quantity: 1 })
    expect(lookupCombination('1x Ancient Rune of Blades', 4, 0)).toBe('volcanic')
    expect(lookupCombination('1x Ancient Rune of Blades', 4, 3)).toBe('rage')
    expect(lookupCombination('1x Ancient Rune of Extraction', 4, 1)).toBe('bloodletting')
    expect(lookupCombination('1x Ancient Rune of Extraction', 4, 3)).toBe('earth')
    for (const name of ['Ancient Rune of Mechanism', 'Rune of Liberation', 'Krillson\'s Bay Key', 'Very Rare Unique item',
      'Rare Unique Item', 'Unique Sword', 'Verisium Pile']) {
      expect(rewardOf(name), name).toEqual({ name, quantity: 1 })
    }
    expect(rewardOf('5x Random Currency')).toEqual({ name: 'Random Currency', quantity: 5 })
    // Swift Alloy's recipe ends in Fire now; Rune of Acrobatics is Rune of Liberation.
    expect(lookupCombination('Swift Alloy', 4, 3)).toBe('fire')
    expect(rewardOf('Rune of Acrobatics')).toBeNull()
    // A leveled gem reward still isn't taken for the plain gem.
    expect(rewardOf('Uncut Skill Gem (Level 19)')).toBeNull()
  })

  it('every rune in the table and seed is in the catalog', () => {
    const ids = new Set(RUNES.map(r => r.id))
    for (const [, , rune] of seed.bindings as Array<[string, number, string]>) expect(ids.has(rune), rune).toBe(true)
  })

  it('matches a glyph hash to its seed binding', () => {
    const [hash, hue, rune] = (seed.bindings as Array<[string, number, string]>)[0]
    expect(matchGlyph(hash, hue)).toBe(rune)
    expect(matchGlyph(hash, (hue + 5) % 12)).not.toBe(rune)
  })
})

describe('text', () => {
  it('edit distance stops past the bound', () => {
    expect(editDistance('kitten', 'sitting', 3)).toBe(3)
    expect(editDistance('kitten', 'sitting', 2)).toBe(-1)
    expect(normalizeWords("It's  Warm!")).toBe('it s warm')
  })
})

describe('socketed rune tooltip', () => {
  it('names the rune above "Runes gain", past OCR junk', () => {
    expect(runeFromTooltip(['~~ Power Rune', 'Runes gain +1 to Level', 'Socketed in a Remnant'])?.id).toBe('power')
    expect(runeFromTooltip(['Opu1ent Rune'])?.id).toBe('opulent')
  })

  it('does not take PoE 2\'s own socketable runes for Runeshape runes', () => {
    expect(runeFromTooltip(['Iron Rune', 'Stackable Currency'])).toBeNull()
    expect(runeFromTooltip(['Lesser Storm Rune'])).toBeNull()
    expect(runeFromTooltip(['Body Rune'])).toBeNull()
    expect(runeFromTooltip(['Socketed: the rune'])).toBeNull()
  })

  it('names nothing in a tooltip with no rune', () => {
    expect(runeFromTooltip(['Divine Orb', 'Stack Size: 3/20'])).toBeNull()
    expect(runeFromTooltip([])).toBeNull()
  })
})

describe('named glyphs', () => {
  it('a glyph you named is that rune from then on, a few bits off or not', () => {
    const row = { text: '', textRect: { x: 0, y: 0, width: 0.1, height: 0.02 }, cellCount: 3, keys: [{ cellIndex: 0, cellCount: 3, rect: { x: 0, y: 0, width: 0.02, height: 0.02 }, hash: 'f0f0f0f0f0f0f0f1', hue: 3 }] }
    expect(scoreRows([row], { weights: {}, carried: [] })[0].keys[0].runeId).toBeNull()
    const named = scoreRows([row], { weights: {}, carried: [], glyphs: [['f0f0f0f0f0f0f0f0', 3, 'bond']] })
    expect(named[0].keys[0].runeId).toBe('bond')
    expect(matchGlyph('f0f0f0f0f0f0f0f0', 4, [['f0f0f0f0f0f0f0f0', 3, 'bond']])).not.toBe('bond')
  })
})

describe('saved settings', () => {
  it('drops a malformed named glyph instead of breaking the marks', () => {
    const w = seedRuneshapeScanWidget(1)
    ;(w as any).glyphs = [null, ['ab', 3], ['f0f0', 2, 'bond'], 'x'] // eslint-disable-line @typescript-eslint/no-explicit-any
    normalizeRuneshapeScanWidget(w)
    expect(w.glyphs).toEqual([['f0f0', 2, 'bond']])
  })
})

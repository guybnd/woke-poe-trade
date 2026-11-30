// PoE 2's starter search strings (regex-library/poe2/starters.ts), tried on
// PoE 2 item text the way the stash search box reads them.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { POE2_STARTERS, addPoe2Starters } from '@/web/woke/regex-library/poe2/starters'
import { regexLint, MAX_SEARCH_LENGTH } from '@/web/woke/regex-library/widget'
import type { RegexLibraryWidget } from '@/web/woke/regex-library/widget'

const fixture = (name: string) => readFileSync(join(__dirname, '../../../testing/fixtures/poe2', name), 'utf8')

// The game's search: terms (quoted or single words) must all match, case
// blind; a "!" at a term's start means "doesn't match".
function stashMatch (search: string, text: string): boolean {
  const terms = [...search.matchAll(/"([^"]*)"|(\S+)/g)].map(m => m[1] ?? m[2])
  return terms.every(t => {
    const not = t.startsWith('!')
    const hit = new RegExp(not ? t.slice(1) : t, 'i').test(text)
    return not ? !hit : hit
  })
}

const by = (name: string) => POE2_STARTERS.find(s => s.name === name)!.text

const T14 = fixture('RareMap.txt') // Tier 14, Pack Size +34%, Drop Chance +75%
const T16 = fixture('RareMapFakeAllProps.txt') // Tier 16, Pack +20%, Drop +90%, Rarity +17%
const waystone = (lines: string) => `Item Class: Waystones\nRarity: Rare\nWaystone (Tier 15)\n--------\n${lines}\n--------\nItem Level: 79`

describe('PoE 2 regex starters', () => {
  it('are clean, short enough and each string once', () => {
    for (const s of POE2_STARTERS) {
      expect(regexLint(s.text), s.name).toEqual([])
      expect(s.text.length).toBeLessThanOrEqual(MAX_SEARCH_LENGTH)
      expect(s.text, s.name).not.toContain('+')
      expect(() => new RegExp(s.text.replace(/^"!?|"$/g, ''))).not.toThrow()
    }
    expect(new Set(POE2_STARTERS.map(s => s.text)).size).toBe(POE2_STARTERS.length)
    expect(POE2_STARTERS.every(s => s.category.startsWith('PoE 2/'))).toBe(true)
  })

  it('waystones: tier, pack size, drop chance, rarity', () => {
    expect(stashMatch(by('Tier 15-16'), T16)).toBe(true)
    expect(stashMatch(by('Tier 15-16'), T14)).toBe(false)
    expect(stashMatch(by('Pack size 30%+'), T14)).toBe(true)
    expect(stashMatch(by('Pack size 30%+'), T16)).toBe(false)
    expect(stashMatch(by('Waystone drops 100%+'), T14)).toBe(false)
    expect(stashMatch(by('Waystone drops 100%+'), waystone('Waystone Drop Chance: +120% (augmented)'))).toBe(true)
    expect(stashMatch(by('Item rarity 50%+'), T16)).toBe(false)
    expect(stashMatch(by('Item rarity 50%+'), waystone('Item Rarity: +55% (augmented)'))).toBe(true)
    // Monster Rarity is its own line.
    expect(stashMatch(by('Item rarity 50%+'), waystone('Monster Rarity: +80% (augmented)'))).toBe(false)
  })

  it('waystones: safe skips max res and less recovery', () => {
    const safe = by('No max res, no less recovery')
    expect(stashMatch(safe, T14)).toBe(true)
    expect(stashMatch(safe, waystone('-8% maximum Player Resistances'))).toBe(false)
    expect(stashMatch(safe, waystone('Players have 30% less Recovery Rate of Life and Energy Shield'))).toBe(false)
    expect(stashMatch(safe, waystone('Players have 20% less Cooldown Recovery Rate'))).toBe(true)
    expect(stashMatch(safe, waystone('+35% Monster Elemental Resistances'))).toBe(true)
    // The good form of the recovery mod stays.
    expect(stashMatch(safe, waystone('Players have 20% more Recovery Rate of Life and Energy Shield'))).toBe(true)
  })

  it('rares', () => {
    expect(stashMatch(by('Item level 82+'), 'Item Level: 82')).toBe(true)
    expect(stashMatch(by('Item level 82+'), 'Item Level: 81')).toBe(false)
    expect(stashMatch(by('Movement speed 25%+'), '30% increased Movement Speed')).toBe(true)
    expect(stashMatch(by('Movement speed 25%+'), '20% increased Movement Speed')).toBe(false)
    expect(stashMatch(by('+ skill levels'), '+3 to Level of all Spell Skills')).toBe(true)
    expect(stashMatch(by('Spirit'), '+45 to Spirit')).toBe(true)
  })

  it('runes, by their names', () => {
    const all = by('All runes')
    const good = by('Greater, Perfect and named')
    const lesser = by('Lesser')
    for (const n of ['Iron Rune', 'Lesser Iron Rune', 'Greater Rune of Alacrity', 'Farrul\'s Rune of Grace', 'Perfect Storm Rune', 'Fenumus\' Rune of Agony']) {
      expect(stashMatch(all, `Item Class: Socketables\nRarity: Currency\n${n}`), n).toBe(true)
    }
    for (const n of ['16% increased Armour, Evasion and Energy Shield (rune)', 'Concussive Runes', 'The Runefather\'s Alloy', 'Runeforged Runed Focus', '20% increased effect of Socketed Runes']) {
      expect(stashMatch(all, n), n).toBe(false)
    }
    for (const n of ['Ancient Rune of Control', 'Farrul\'s Rune of Grace', 'Fenumus\' Rune of Agony', 'Courtesan Mannan\'s Rune of Cruelty']) {
      expect(stashMatch(good, n), n).toBe(true)
    }
    expect(stashMatch(good, 'Greater Iron Rune')).toBe(true)
    expect(stashMatch(good, 'Perfect Storm Rune')).toBe(true)
    expect(stashMatch(good, 'Greater Rune of Alacrity')).toBe(true)
    expect(stashMatch(good, 'Iron Rune')).toBe(false)
    expect(stashMatch(lesser, 'Lesser Glacial Rune')).toBe(true)
    expect(stashMatch(lesser, 'Glacial Rune')).toBe(false)
  })

  it('adds them once, skipping strings already there', () => {
    const lib = { entries: [{ id: 7, name: 'mine', text: '"tier 1[56]"', category: '', tags: [], notes: '', hotkey: null }] } as unknown as RegexLibraryWidget
    expect(addPoe2Starters(lib)).toBe(true)
    expect(lib.entries).toHaveLength(POE2_STARTERS.length)
    expect(new Set(lib.entries.map(e => e.id)).size).toBe(lib.entries.length)
    lib.entries = lib.entries.slice(0, 2)
    expect(addPoe2Starters(lib)).toBe(false)
    expect(lib.entries).toHaveLength(2)
    // A second library window doesn't get a copy.
    const other = { entries: [] } as unknown as RegexLibraryWidget
    expect(addPoe2Starters(other, [lib, other])).toBe(false)
    expect(other.entries).toHaveLength(0)
  })
})

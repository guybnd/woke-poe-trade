// The no-app copy (WOKEPOET-861): one Strictness looser, its own file, only
// price moves that still hold in weeks; and the startup "prices are days old"
// check. Real items from both games.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import { fixture, loadGameData } from '../helpers/game-data'
import { parseClipboard } from '@/parser'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { LEVEL_IDS, LEVEL_NAMES } from '@/web/woke/loot-filter/strictness'
import { NO_APP_MARK, choiceLabel, copyChoices, isNoAppName, looserLevel, noAppHeader, noAppName, oldPricesDays } from '@/web/woke/loot-filter/noapp'
import { movesForNoApp } from '@/web/woke/loot-filter/noapp-moves'
import { NEVERSINK_OUTPUT, OWN_OUTPUT } from '@/web/woke/loot-filter/widget'
import { OUTPUT2, applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'

const DAY = 86400000

beforeAll(loadGameData)

describe('no-app copy', () => {
  it('offers yours, one and two looser, never below Soft or twice', () => {
    expect(copyChoices(3).map(c => c.level)).toEqual([3, 2, 1])
    expect(copyChoices(1).map(c => c.level)).toEqual([1, 0])
    expect(copyChoices(0).map(c => c.level)).toEqual([0])
    expect(choiceLabel({ looser: 1 }, 'Semi-strict')).toBe('One looser (Semi-strict)')
  })

  it('is one Strictness looser, never below Soft', () => {
    expect(looserLevel(3)).toBe(2)
    expect(looserLevel(0)).toBe(0)
  })

  it('writes a file of its own next to the woke filter, in both games', () => {
    expect(noAppName(NEVERSINK_OUTPUT)).toBe('NeverSink (offline).filter')
    expect(noAppName(OWN_OUTPUT)).toBe('Loot filter (offline).filter')
    expect(noAppName('Mapping (woke).filter')).toBe('Mapping (offline).filter')
    expect(noAppName(OUTPUT2)).toBe('NeverSink 2 (offline).filter')
    expect(isNoAppName('NeverSink (offline)')).toBe(true)
    expect(isNoAppName('NeverSink (no app)')).toBe(true)
    expect(isNoAppName('NeverSink (export).filter')).toBe(true)
    expect(isNoAppName('NeverSink (offline).filter')).toBe(true)
    expect(isNoAppName('NeverSink (woke)')).toBe(false)
    expect(isNoAppName(null)).toBe(false)
  })

  it('keeps moves that show more, drops the ones that hide or lower', () => {
    const moves = [
      { type: 'currency', base: 'Orb of Fusing', from: 't5', to: 't3', chaos: 2 },
      { type: 'currency', base: 'Orb of Binding', from: 't3', to: 't6', chaos: 0.1 },
      { type: 'currency', base: 'Portal Scroll', from: 't5', to: 't7', chaos: 0, hides: true },
      { type: 'uniques', base: 'Leather Belt', from: 'restex', to: 't1', chaos: 300 },
      // Down to a tier outside the ranks (hideable uniques): not kept.
      { type: 'uniques', base: 'Iron Ring', from: 't2', to: 'hideable', chaos: 1 }
    ]
    expect(movesForNoApp(moves).map(m => m.base)).toEqual(['Orb of Fusing', 'Leather Belt'])
  })

  it('PoE 1: a real rare jewel Uber strict hides shows in the looser copy', () => {
    const text = fixture('items/rare-cluster-large.txt')
    const res = parseClipboard(text)
    const facts = { ...itemFacts(text, res.isOk() ? res.value : null), areaLevel: 83 }
    const uber = settleDoc(parseFilter(ownBaseText(LEVEL_IDS[5])))
    const looser = settleDoc(parseFilter(ownBaseText(LEVEL_IDS[looserLevel(5)])))
    expect(matchItem(uber, facts).final?.block.visibility).toBe('Hide')
    expect(matchItem(looser, facts).final?.block.visibility).toBe('Show')
  })

  it('PoE 1: the file starts with its own mark, not the editor\'s, and says what it is', () => {
    const doc = parseFilter(ownBaseText(LEVEL_IDS[2]))
    const head = noAppHeader({ at: Date.UTC(2026, 11, 1), league: 'Keepers', level: LEVEL_NAMES[2], from: LEVEL_NAMES[3], pricesAt: Date.UTC(2026, 11, 1) })
    const out = serializeFilter(doc, head)
    expect(out.startsWith(NO_APP_MARK + '\n')).toBe(true)
    expect(out).not.toMatch(/^# WOKE-LOOT-FILTER-EDITOR/)
    expect(out).toContain('for Keepers')
    expect(out).toContain('Semi-strict: one looser than your Strict')
    expect(out).toContain('1 Dec 2026')
    expect(out).not.toContain('League start')
    expect(noAppHeader({ at: 0, league: null, level: LEVEL_NAMES[3], from: null, pricesAt: null, leagueStart: true })).toContain('# League start: not included.')
    // Still the same rules for the game.
    expect(parseFilter(out).blocks.length).toBe(doc.blocks.length)
  })

  it('names how much looser the copy is than your Strictness', () => {
    for (const [looser, words] of [[1, 'Strict: one looser than your Very strict'], [2, 'Semi-strict: two looser than your Very strict']] as const) {
      const pick = copyChoices(4).find(c => c.looser === looser)!
      const head = noAppHeader({ at: 0, league: null, level: LEVEL_NAMES[pick.level], from: LEVEL_NAMES[4], pricesAt: null })
      expect(head.join('\n')).toContain(words)
    }
  })

  it('PoE 2: your hidden step stays hidden in the copy, with a real item', () => {
    const TEXT = fs.readFileSync(path.join(__dirname, '../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8')
    const doc = parseFilter(TEXT)
    const item = itemFacts2(fixture('poe2/ArmourHighValueRareItem.txt'), null)
    const alch = itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', 'Orb of Alchemy', '--------', 'Stack Size: 1/20'].join('\n'), null)
    expect(matchItem2(doc, alch).visibility).toBe('Show')
    const state = defaultPoe2Loot()
    state.vis['currency|c'] = 'Hide'
    const out = applyEdits2(doc, state)
    expect(matchItem2(out, alch).visibility).toBe('Hide')
    expect(matchItem2(out, item).visibility).toBe(matchItem2(doc, item).visibility)
    const head = noAppHeader({ at: Date.now(), league: null, level: LEVEL_NAMES[0], from: LEVEL_NAMES[1], pricesAt: null })
    const text = serializeFilter(out, head)
    expect(text.startsWith(NO_APP_MARK)).toBe(true)
    expect(text).toContain('Made without prices')
    expect(matchItem2(parseFilter(text), alch).visibility).toBe('Hide')
  })
})

describe('saved filter prices are days old', () => {
  const now = Date.UTC(2026, 11, 10)
  it('says so after 3 days, with fresher prices to rebuild from', () => {
    expect(oldPricesDays(now - 5 * DAY, now - DAY / 2, now)).toBe(5)
  })
  it('stays quiet under 3 days', () => {
    expect(oldPricesDays(now - 2.5 * DAY, now - DAY / 2, now)).toBe(null)
  })
  it('stays quiet when today\'s prices are no newer (poe.ninja down)', () => {
    expect(oldPricesDays(now - 5 * DAY, now - 5 * DAY + 3600000, now)).toBe(null)
  })
  it('stays quiet with nothing saved yet', () => {
    expect(oldPricesDays(undefined, now, now)).toBe(null)
  })
})

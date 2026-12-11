// PoB builds in PoE 2 follows your level (Guy's pick B, bug hunt page): the
// quest passive points come from PoE 2's own Client.txt line, not PoE 1's
// table by act.
import { afterEach, describe, expect, it } from 'vitest'
import { POE2_ACT_START_LEVEL, POE2_QUEST_POINTS, loadoutOf, pickStage, pointsBy, treeAhead, useActStarts, useQuestPoints } from '@/web/woke/pob-builds/build-model'
import { questPointsIn } from '@/web/woke/campaign/log-parse'
import { addQuestPoints, emptyState } from '@/web/woke/campaign/widget'

// Real lines from Guy's PoE 2 Client.txt (2024/12/07 and 2024/12/10).
const POINTS = '2024/12/07 15:42:27 178036734 3ef2336d [INFO Client 51508] : You have received 2 Passive Skill Points.'
const WEAPON = '2024/12/07 15:42:27 178036734 3ef2336d [INFO Client 51508] : You have received 2 Weapon Set Passive Skill Points.'
const CHAT = '2024/12/07 15:26:02 177051468 3ef2336d [INFO Client 51508] #Trollkotze: You have received 2 Passive Skill Points.'

afterEach(() => { useQuestPoints(() => null); useActStarts(() => null) })

describe('PoE 2 quest passive points', () => {
  it('reads the points line, not the Weapon Set line or chat', () => {
    expect(questPointsIn(POINTS)).toBe(2)
    expect(questPointsIn(WEAPON)).toBeNull()
    expect(questPointsIn(CHAT)).toBeNull()
  })

  it('counts them for the followed character only', () => {
    const s = emptyState()
    s.questPoints = 0
    // Nobody followed yet: not counted.
    expect(addQuestPoints(s, POINTS)).toBe(false)
    s.charName = 'jizaro'
    expect(addQuestPoints(s, POINTS)).toBe(true)
    expect(addQuestPoints(s, WEAPON)).toBe(false)
    expect(addQuestPoints(s, POINTS)).toBe(true)
    expect(s.questPoints).toBe(4)
    // One met mid-campaign (no count from its start) isn't counted from a part.
    const mid = { ...emptyState(), charName: 'whekk' }
    expect(addQuestPoints(mid, POINTS)).toBe(false)
    expect(mid.questPoints).toBeUndefined()
  })

  it('reads the one-point line', () => {
    expect(questPointsIn('2026/09/09 05:41:39 1 abc [INFO Client 1] : You have received a Passive Skill Point.')).toBe(1)
  })

  it('sorts PoE 2 act titles by PoE 2 act levels', () => {
    // PoE 1: Act 3 starts at 23, so a "Level 28" set comes after it. PoE 2's
    // act 3 starts at 33: there "Act 3" is the later set at level 34.
    const sets = [{ title: 'Level 28', isActive: true }, { title: 'Act 3', isActive: false }]
    expect(pickStage(sets, 34, 3)?.item.title).toBe('Level 28')
    useActStarts(() => POE2_ACT_START_LEVEL)
    expect(pickStage(sets, 34, 3)?.item.title).toBe('Act 3')
  })

  it("sorts 1.0's Acts 5 and 6 by their own start levels (bug hunt POB-3)", () => {
    // From the game's WorldAreas (data/poe2/areas.json): G5_1 is level 54, G6_1 61.
    expect(POE2_ACT_START_LEVEL[5]).toBe(54)
    expect(POE2_ACT_START_LEVEL[6]).toBe(61)
    useActStarts(() => POE2_ACT_START_LEVEL)
    const sets = [
      { title: 'Act 4', isActive: true },
      { title: 'Act 5', isActive: false },
      { title: 'Level 58', isActive: false },
      { title: 'Act 6', isActive: false }
    ]
    // Level 62 in act 6: Act 6 (61) is the furthest, past Level 58.
    expect(pickStage(sets, 62, 6)?.item.title).toBe('Act 6')
    // On Act 4, the Act 5 and 6 sets are still to come (their gems are "later").
    const on4 = pickStage(sets, 53, 4)!
    expect(on4.item.title).toBe('Act 4')
    expect(on4.later.map(s => s.title)).toEqual(['Act 5', 'Level 58', 'Act 6'])
    // Acts 5 and 6 add no quest points we know of yet: act 4's, on the low side.
    expect(POE2_QUEST_POINTS[5]).toBe(12)
    expect(POE2_QUEST_POINTS[6]).toBe(12)
  })

  it('points by level use the counted quest points instead of PoE 1\'s table', () => {
    // PoE 1: level 29 in act 3 = 28 + 3 from its table.
    expect(pointsBy(29, 3)).toBe(31)
    useQuestPoints(() => 6)
    expect(pointsBy(29, 3)).toBe(34)
    useQuestPoints(() => 0)
    expect(pointsBy(29, 3)).toBe(28)
  })

  it('moves the PoE 2 tree on by level and the points the game gave', () => {
    const n = (k: number) => Array.from({ length: k }, (_, i) => i)
    const t = (title: string, k: number) => ({ title, url: '', isActive: false, nodes: n(k) })
    const list = [t('Level 12', 15), t('Level 24', 30), t('Level 33', 43)]
    // Level 29 with 2 quest points: 30 points, past "Level 24" (29 + start node).
    useQuestPoints(() => 2)
    expect(treeAhead(list, list[1], 29, 2).title).toBe('Level 33')
    // No quest points counted yet: 28, still on "Level 24" (low side, never early).
    useQuestPoints(() => 0)
    expect(treeAhead(list, list[1], 29, 2).title).toBe('Level 24')
    const d = { skills: [], skillSets: [], trees: list } as never
    useQuestPoints(() => 4)
    expect(loadoutOf(d, 29, 2).tree?.title).toBe('Level 33')
    // No level known (no campaign tracker): PoB's active loadout, as before.
    expect(loadoutOf(d, null, null).tree?.title).toBe('Level 12')
  })
})

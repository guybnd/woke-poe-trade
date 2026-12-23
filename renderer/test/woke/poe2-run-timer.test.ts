// PoE 2's run timer: acts 1-6, the Ziggurat Refuge ends the run (Early Access:
// acts 1-4, then interludes in any order), and PoE 2's runs kept apart from PoE 1's.
import { describe, it, expect, afterEach } from 'vitest'
import { parsePoe2Line } from '@/web/woke/poe2/client-log'
import type { LogEvent } from '@/web/woke/campaign/log-parse'
import {
  CHAPTERS, POE2_RUN_RULES, applyRunEvent, chapterLabel, chapterOf, endRun, isComplete, personalBest, runTotal, segmentMs, splitRows, sumOfBest, sumOfBestNow
} from '@/web/woke/poe2/run-timer'
import { HISTORY_LIMIT, POE1_RUN_RULES, newRun, runRules, timerStore, useRunRules } from '@/web/woke/campaign/run-timer'
import type { CampaignRun, RunTimerWidget } from '@/web/woke/campaign/run-timer'
import { matchesRunTimer, runTimerCard } from '@/web/woke/search/poe2/run-timer-card'

type W = Pick<RunTimerWidget, 'run' | 'history' | 'autoStart' | 'charName' | 'subSplits'>
const widget = (): W => ({ run: null, history: [], autoStart: true, charName: '', subSplits: true })

const MIN = 60_000
// As PoE 2 writes it (testing/fixtures/client-logs/poe2-lines.txt).
const area = (id: string) => `2026/11/30 10:00:00 1 abc [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`
const level = (name: string, lv: number) => `2026/11/30 10:00:00 1 abc [INFO Client 1] : ${name} (Mercenary) is now level ${lv}`

function enter (w: W, id: string, at: number) {
  applyRunEvent(w, parsePoe2Line(area(id)) as LogEvent, at)
}

// Plays the whole campaign, `min` minutes per chapter in the given order.
function play (w: W, order: number[], min: number[], start = 0) {
  enter(w, 'G1_1', start)
  let t = start
  const first: Record<number, string> = { 1: 'G1_2', 2: 'G2_1', 3: 'G3_1', 4: 'G4_town', 5: 'G5_1', 6: 'G6_1', 21: 'P1_Town', 22: 'P2_Town', 23: 'P3_Town' }
  order.forEach((ch, i) => {
    if (i > 0) enter(w, first[ch], t)
    t += min[i] * MIN
  })
  enter(w, 'G_Endgame_Town', t)
  return t
}

describe('PoE 2 chapters', () => {
  it('reads acts, interludes and the rest from area ids', () => {
    expect(chapterOf('G1_1')).toBe(1)
    expect(chapterOf('G2_4_1')).toBe(2)
    expect(chapterOf('G4_town')).toBe(4)
    expect(chapterOf('G6_town')).toBe(6)
    expect(chapterOf('P1_Town')).toBe(21)
    expect(chapterOf('P3_7')).toBe(23)
    expect(chapterOf('G_Endgame_Town')).toBeNull()
    expect(chapterOf('MapBluff')).toBeNull()
    expect(chapterOf('HideoutFelled')).toBeNull()
    expect(chapterLabel(2)).toBe('Act 2')
    expect(chapterLabel(22)).toBe('Interlude 2')
  })
})

const EA = [1, 2, 3, 4, 21, 22, 23]

describe('PoE 2 run timer', () => {
  it('1.0: splits acts 1 to 6, ends at The Ziggurat Refuge', () => {
    const w = widget()
    const end = play(w, CHAPTERS as number[], [10, 20, 30, 40, 50, 60])
    const run = w.run!
    expect(run.finished).toBe(true)
    expect(run.splits.map(s => s.act)).toEqual([1, 2, 3, 4, 5, 6])
    expect(segmentMs(run, 5)).toBe(50 * MIN)
    expect(runTotal(run)).toBe(end)
    expect(personalBest(w.history)).toBe(run)
    expect(splitRows(run, null, [], end).map(r => r.act)).toEqual([1, 2, 3, 4, 5, 6])
  })

  it('1.0: the endgame town before act 6 is another character', () => {
    const w = widget()
    play(w, [1, 2, 3, 4, 5], [10, 10, 10, 10, 10])
    expect(w.run!.finished).toBe(false)
    expect(w.run!.act).toBe(5)
  })

  it('1.0: ending by hand in act 6 finishes the campaign', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    for (const [id, t] of [['G2_1', 10], ['G3_1', 20], ['G4_town', 30], ['G5_1', 40], ['G6_1', 50]] as const) enter(w, id, t * MIN)
    endRun(w, 60 * MIN)
    expect(runTotal(w.history[0])).toBe(60 * MIN)
  })

  it('an Early Access run stays a finished campaign but is never the PB', () => {
    const ea = widget()
    play(ea, EA, [1, 2, 3, 4, 1, 1, 1])
    const now = widget()
    play(now, CHAPTERS as number[], [10, 20, 30, 40, 50, 60], 1000)
    expect(isComplete(ea.run!)).toBe(true)
    expect(personalBest([ea.run!])).toBeNull()
    expect(personalBest([ea.run!, now.run!])).toBe(now.run)
    // Nor do its acts count as best chapters.
    expect(sumOfBest([ea.run!, now.run!])).toBe(210 * MIN)
    // Raced by hand, its interludes add no rows to a 1.0 run.
    expect(splitRows(now.run!, ea.run!, [], 0).map(r => r.act)).toEqual([1, 2, 3, 4, 5, 6])
  })

  it('a run given up in Early Access sets no best chapters', () => {
    const ea = widget()
    const nov = Date.UTC(2026, 10, 20)
    enter(ea, 'G1_1', nov)
    enter(ea, 'G2_1', nov + MIN)
    enter(ea, 'G3_1', nov + 2 * MIN)
    endRun(ea, nov + 3 * MIN)
    const now = widget()
    play(now, CHAPTERS as number[], [10, 20, 30, 40, 50, 60], Date.UTC(2026, 11, 11, 19))
    expect(ea.history[0].splits.length).toBe(2)
    expect(sumOfBest([ea.history[0], now.run!])).toBe(210 * MIN)
    expect(personalBest([now.run!])).toBe(now.run)
  })

  it('keeps the best Early Access run and the PB past the history limit', () => {
    const ea = widget()
    play(ea, EA, [1, 2, 3, 4, 1, 1, 1])
    const pb = widget()
    play(pb, CHAPTERS as number[], [1, 1, 1, 1, 1, 1], 1000 * MIN)
    const w = widget()
    w.history = [pb.run!, ea.run!]
    for (let i = 0; i < 35; i++) play(w, CHAPTERS as number[], [9, 9, 9, 9, 9, 9], (2000 + i * 1000) * MIN)
    expect(w.history.length).toBe(HISTORY_LIMIT)
    expect(w.history.map(r => r.id)).toEqual(expect.arrayContaining([pb.run!.id, ea.run!.id]))
    expect(new Set(w.history.map(r => r.id)).size).toBe(HISTORY_LIMIT)
  })

  it('Early Access: splits each act and interlude, ends at The Ziggurat Refuge', () => {
    const w = widget()
    const end = play(w, EA, [10, 20, 30, 40, 5, 6, 7])
    const run = w.run!
    expect(run.finished).toBe(true)
    expect(run.splits.map(s => s.act)).toEqual([1, 2, 3, 4, 21, 22, 23])
    expect(segmentMs(run, 3)).toBe(30 * MIN)
    expect(segmentMs(run, 22)).toBe(6 * MIN)
    expect(runTotal(run)).toBe(end)
    expect(isComplete(run)).toBe(true)
    expect(w.history[0]).toBe(run)
  })

  it('times interludes in the order played, a trip back counting toward the current one', () => {
    const w = widget()
    play(w, [1, 2, 3, 4], [10, 10, 10, 10])
    // play() ended the run; play again with the interludes 2, 3, 1.
    const w2 = widget()
    enter(w2, 'G1_1', 0)
    enter(w2, 'G2_1', 10 * MIN)
    enter(w2, 'G3_1', 20 * MIN)
    enter(w2, 'G4_town', 30 * MIN)
    enter(w2, 'P2_Town', 40 * MIN)
    enter(w2, 'P3_Town', 45 * MIN)
    enter(w2, 'P2_3', 47 * MIN) // back into interlude 2: still timing interlude 3
    enter(w2, 'G4_town', 48 * MIN)
    enter(w2, 'P1_Town', 50 * MIN)
    enter(w2, 'G_Endgame_Town', 60 * MIN)
    const run = w2.run!
    expect(run.splits.map(s => s.act)).toEqual([1, 2, 3, 4, 22, 23, 21])
    expect(segmentMs(run, 23)).toBe(5 * MIN)
    expect(segmentMs(run, 21)).toBe(10 * MIN)
    expect(isComplete(run)).toBe(true)
    const rows = splitRows(run, null, [], 60 * MIN)
    expect(rows.map(r => r.act)).toEqual([1, 2, 3, 4, 22, 23, 21])
  })

  it('an alt in a later act or an interlude moves nothing', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    enter(w, 'G2_1', 10 * MIN)
    enter(w, 'G4_town', 11 * MIN)
    enter(w, 'P1_Town', 12 * MIN)
    enter(w, 'G_Endgame_Town', 13 * MIN)
    expect(w.run!.act).toBe(2)
    expect(w.run!.finished).toBe(false)
    expect(w.run!.splits.map(s => s.act)).toEqual([1])
  })

  it('maps, hideouts and act towns before act 4 are not interludes', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    enter(w, 'HideoutFelled', 1 * MIN)
    enter(w, 'G1_town', 2 * MIN)
    expect(w.run!.act).toBe(1)
    expect(w.run!.townMs).toBe(1 * MIN)
  })

  it('fills skipped acts when its own character levels in a later act', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    applyRunEvent(w, parsePoe2Line(level('Exile', 2)) as LogEvent, 1 * MIN)
    enter(w, 'G3_1', 50 * MIN)
    expect(w.run!.act).toBe(1)
    applyRunEvent(w, parsePoe2Line(level('Exile', 30)) as LogEvent, 51 * MIN)
    expect(w.run!.act).toBe(3)
    expect(w.run!.splits.map(s => s.act)).toEqual([1, 2])
  })

  it('catches up into an interlude when its character levels there', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    applyRunEvent(w, parsePoe2Line(level('Exile', 2)) as LogEvent, 1 * MIN)
    enter(w, 'G3_1', 50 * MIN)
    enter(w, 'P2_Town', 90 * MIN)
    applyRunEvent(w, parsePoe2Line(level('Exile', 55)) as LogEvent, 91 * MIN)
    expect(w.run!.act).toBe(22)
    expect(w.run!.splits.map(s => s.act)).toEqual([1, 2, 3, 4])
  })

  it('PB, sum of best, and an unfinished campaign is not a PB', () => {
    const a = widget()
    play(a, CHAPTERS as number[], [10, 20, 30, 40, 5, 6])
    const b = widget()
    play(b, CHAPTERS as number[], [12, 18, 30, 40, 5, 7], 1000)
    const quit = widget()
    enter(quit, 'G1_1', 2000)
    enter(quit, 'G2_1', 2000 + 5 * MIN)
    endRun(quit, 2000 + 6 * MIN)
    const history: CampaignRun[] = [a.run!, b.run!, quit.run!]
    expect(personalBest(history)).toBe(a.run)
    // The quit run's 5 minute act 1 counts: it finished that act.
    expect(sumOfBest(history)).toBe((5 + 18 + 30 + 40 + 5 + 6) * MIN)
    expect(isComplete(quit.run!)).toBe(false)
    // The same split counts while that run is still the current one.
    expect(sumOfBestNow({ history: [a.run!, b.run!], run: { ...quit.run!, finished: false } })).toBe(sumOfBest(history))
  })

  it('shows the zone name without the trailing space PoE 2 can log', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    applyRunEvent(w, { kind: 'zone', name: 'Sel Khari Sanctuary ' }, 1000)
    expect(w.run!.zone).toBe('Sel Khari Sanctuary')
  })

  it('keeps the zone clock when the world map closes and logs the zone again', () => {
    // Real PoE 2 log: area G2_3, its scene, the "[Act 2]" world map, the scene again.
    const w = widget()
    enter(w, 'G1_1', 0)
    enter(w, 'G2_3', 10 * MIN)
    applyRunEvent(w, { kind: 'zone', name: 'The Halani Gates' }, 10 * MIN)
    applyRunEvent(w, { kind: 'zone', name: 'Act 2' }, 10 * MIN + 4000)
    applyRunEvent(w, { kind: 'zone', name: 'The Halani Gates' }, 10 * MIN + 9000)
    expect(w.run!.zone).toBe('The Halani Gates')
    expect(w.run!.zoneSinceMs).toBe(10 * MIN)
  })

  it('ending by hand in the last chapter left finishes the campaign', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    for (const [id, t] of [['G2_1', 10], ['G3_1', 20], ['G4_town', 30], ['P1_Town', 40], ['P2_Town', 45], ['P3_Town', 50]] as const) enter(w, id, t * MIN)
    endRun(w, 60 * MIN)
    expect(isComplete(w.history[0])).toBe(true)
    expect(runTotal(w.history[0])).toBe(60 * MIN)
  })

  it('times each chapter\'s last boss by its area', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    enter(w, 'G1_15', 8 * MIN)
    expect(w.run!.marks).toMatchObject([{ id: 'geonor', totalMs: 8 * MIN }])
  })

  // Hunt 13 Dec: 1.0's acts 5 and 6 had no boss split. Area lines as PoE 2
  // writes them, with the ids in data/poe2/areas.json.
  it('1.0: times the act 5 and act 6 last bosses (Lumerius, The Beast)', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    const first: Record<number, string> = { 2: 'G2_1', 3: 'G3_1', 4: 'G4_town', 5: 'G5_1', 6: 'G6_1' }
    for (let ch = 2; ch <= 5; ch++) enter(w, first[ch], ch * 10 * MIN)
    enter(w, 'G5_15', 55 * MIN)
    enter(w, 'G5_16', 58 * MIN) // Square of the Saviour
    enter(w, 'G6_1', 60 * MIN)
    enter(w, 'G6_6_1', 68 * MIN)
    enter(w, 'G6_6_2', 70 * MIN) // Nexus of Nightmare
    enter(w, 'G6_6_2', 72 * MIN) // back in after a death: the first entry stays
    expect(w.run!.marks).toMatchObject([{ id: 'lumerius', totalMs: 58 * MIN }, { id: 'beast', totalMs: 70 * MIN }])
    const rows = splitRows(w.run, null, [], 72 * MIN)
    expect(rows.find(r => r.act === 5)!.marks.map(m => m.label)).toEqual(['Lumerius'])
    expect(rows.find(r => r.act === 6)!.marks.map(m => m.label)).toEqual(['The Beast'])
  })
})

describe('PoE 2 runs kept apart', () => {
  afterEach(() => useRunRules(null))

  it('PoE 1 reads the widget, PoE 2 its own store', () => {
    const w = { run: newRun(1), history: [], compareTo: null, lastLogAt: 5 } as unknown as RunTimerWidget
    expect(runRules.value).toBe(POE1_RUN_RULES)
    expect(timerStore(w)).toBe(w)
    useRunRules(POE2_RUN_RULES)
    expect(timerStore(w)).toBeNull()
    const st = timerStore(w, true)
    expect(st).toBe(w.poe2)
    expect(st.run).toBeNull()
    expect(st.history).toEqual([])
    expect(w.run!.id).toBe(1)
  })

  it('Ctrl+Space shows the PoE 2 run and PB', () => {
    useRunRules(POE2_RUN_RULES)
    const w = { run: null, history: [], compareTo: null, lastLogAt: 0, autoStart: true, charName: '', subSplits: true } as unknown as RunTimerWidget
    const st = timerStore(w, true)
    const h = { run: null as CampaignRun | null, history: st.history, autoStart: true, charName: '', subSplits: true }
    play(h, CHAPTERS as number[], [10, 20, 30, 40, 5, 13])
    st.history = h.history
    expect(matchesRunTimer('tim')).toBe(true)
    expect(matchesRunTimer('pb')).toBe(true)
    expect(matchesRunTimer('rune')).toBe(false)
    const card = runTimerCard(w, 0)!
    expect(card.sub).toBe('PB 1:58:00')
    expect(card.sections[1].table!.rows.map(r => r.cells[0])).toEqual(['Act 1', 'Act 2', 'Act 3', 'Act 4', 'Act 5', 'Act 6'])
  })
})

// Pick new-char-run: before the first split, a new character takes the run
// over. Lines from the real PoE 2 Client.txt.
describe('PoE 2: a new character before the first split', () => {
  const ev = (line: string) => parsePoe2Line(line) as LogEvent
  const at = (hms: string) => Date.parse(`2025-12-12T${hms}Z`)
  const RIVERBANK_A = '2025/12/12 22:07:49 403605546 2caa22da [DEBUG Client 63616] Generating level 1 area "G1_1" with seed 3894562043'
  const TWO_WOLVES_3 = '2025/12/12 22:28:33 404850015 3ef232c2 [INFO Client 63616] : TwoWolvesContainer (Warrior) is now level 3'
  const RIVERBANK_B = '2025/12/12 22:31:32 405028953 2caa22da [DEBUG Client 63616] Generating level 1 area "G1_1" with seed 4976749'
  const WHEKK_2 = '2025/12/12 22:35:11 405247468 3ef232c2 [INFO Client 63616] : whekk (Monk) is now level 2'
  const WHEKK_3 = '2025/12/12 22:45:04 405840437 3ef232c2 [INFO Client 63616] : whekk (Monk) is now level 3'

  it('a new Riverbank seed starts a new run (2025/12/12, TwoWolvesContainer then whekk)', () => {
    const w = widget()
    applyRunEvent(w, ev(RIVERBANK_A), at('22:07:49'))
    applyRunEvent(w, ev('2025/12/12 22:12:20 403876890 3ef232c2 [INFO Client 63616] : TwoWolvesContainer (Warrior) is now level 2'), at('22:12:20'))
    applyRunEvent(w, ev('2025/12/12 22:12:38 403894578 2caa22da [DEBUG Client 63616] Generating level 15 area "G1_town" with seed 1'), at('22:12:38'))
    applyRunEvent(w, ev('2025/12/12 22:14:51 404027156 2caa22da [DEBUG Client 63616] Generating level 2 area "G1_2" with seed 92285038'), at('22:14:51'))
    applyRunEvent(w, ev(TWO_WOLVES_3), at('22:28:33'))
    const old = w.run!
    expect(old.charName).toBe('TwoWolvesContainer')
    expect(old.startSeed).toBe('3894562043')
    applyRunEvent(w, ev(RIVERBANK_B), at('22:31:32'))
    // Could be TwoWolvesContainer in a fresh instance: wait for whekk.
    expect(w.run).toBe(old)
    applyRunEvent(w, ev(WHEKK_2), at('22:35:11'))
    expect(w.run).not.toBe(old)
    expect(w.run!.startSeed).toBe('4976749')
    expect(w.run!.charName).toBe('whekk')
    expect(w.run!.level).toBe(2)
    expect(w.run!.startedAt).toBe(at('22:31:32'))
  })

  it('without a new Riverbank, another character reaching level 2 is a party member', () => {
    const w = widget()
    applyRunEvent(w, ev(RIVERBANK_A), at('22:07:49'))
    applyRunEvent(w, ev(TWO_WOLVES_3), at('22:28:33'))
    const old = w.run
    applyRunEvent(w, ev(WHEKK_2), at('22:35:11'))
    expect(w.run).toBe(old)
    expect(w.run!.charName).toBe('TwoWolvesContainer')
    // The new character's own later levels carry on in its run.
    const w2 = widget()
    applyRunEvent(w2, ev(RIVERBANK_A), at('22:07:49'))
    applyRunEvent(w2, ev(TWO_WOLVES_3), at('22:28:33'))
    applyRunEvent(w2, ev(RIVERBANK_B), at('22:31:32'))
    applyRunEvent(w2, ev(WHEKK_2), at('22:35:11'))
    const run = w2.run
    applyRunEvent(w2, ev(WHEKK_3), at('22:45:04'))
    expect(w2.run).toBe(run)
    expect(w2.run!.level).toBe(3)
  })

  it('another character past level 2, or a run following one by name, keeps the run', () => {
    const w = widget()
    applyRunEvent(w, ev(RIVERBANK_A), at('22:07:49'))
    applyRunEvent(w, ev(TWO_WOLVES_3), at('22:28:33'))
    const run = w.run
    applyRunEvent(w, ev(WHEKK_3), at('22:45:04'))
    expect(w.run).toBe(run)
    expect(w.run!.charName).toBe('TwoWolvesContainer')

    const named = { ...widget(), charName: 'TwoWolvesContainer' }
    applyRunEvent(named, ev(RIVERBANK_A), at('22:07:49'))
    applyRunEvent(named, ev(TWO_WOLVES_3), at('22:28:33'))
    const own = named.run
    applyRunEvent(named, ev(WHEKK_2), at('22:35:11'))
    expect(named.run).toBe(own)
  })

  it('the same Riverbank seed again keeps the run (2026/09/08 17:51 and 18:26)', () => {
    const w = widget()
    const t0 = Date.parse('2026-09-08T17:51:17Z')
    applyRunEvent(w, ev('2026/09/08 17:51:17 456902500 2caa229f [DEBUG Client 34964] Generating level 1 area "G1_1" with seed 4293132862'), t0)
    const run = w.run
    applyRunEvent(w, ev('2026/09/08 18:26:58 459043109 2caa229f [DEBUG Client 34964] Generating level 1 area "G1_1" with seed 4293132862'), Date.parse('2026-09-08T18:26:58Z'))
    applyRunEvent(w, ev('2026/09/08 18:29:35 459200046 3ef23348 [INFO Client 34964] : gemlinyahu (Mercenary) is now level 2'), Date.parse('2026-09-08T18:29:35Z'))
    expect(w.run).toBe(run)
    expect(w.run!.startedAt).toBe(t0)
    expect(w.run!.charName).toBe('gemlinyahu')
  })

  it('after the first split, only the Riverbank starts a new character', () => {
    const w = widget()
    enter(w, 'G1_1', 0)
    applyRunEvent(w, parsePoe2Line(level('Alpha', 2)) as LogEvent, MIN)
    enter(w, 'G2_1', 40 * MIN)
    const run = w.run
    applyRunEvent(w, parsePoe2Line(level('Beta', 2)) as LogEvent, 41 * MIN)
    expect(w.run).toBe(run)
    expect(w.run!.charName).toBe('Alpha')
  })
})

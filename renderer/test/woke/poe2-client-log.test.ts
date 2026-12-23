// PoE 2's Client.txt reader (web/woke/poe2/client-log.ts) on real PoE 2 lines
// (testing/fixtures/client-logs/poe2-lines.txt). PoE 1's reader is untouched:
// game-log.test.ts guards it.
import { afterEach, describe, it, expect } from 'vitest'
import { fixture } from '../helpers/game-data'
import { isScreen, parsePoe2Line, poe2LogEvent } from '@/web/woke/poe2/client-log'
import { parseLogLine, useLogReader } from '@/web/woke/campaign/log-parse'

const lines = fixture('client-logs/poe2-lines.txt').split('\n').filter(l => l && !l.startsWith('#'))
const events = lines.map(parsePoe2Line).filter(Boolean)
const line = (part: string) => {
  const l = lines.find(l => l.includes(part))
  if (!l) throw new Error(`no line with ${part}`)
  return l
}

describe('PoE 2 Client.txt lines', () => {
  it('reads area lines', () => {
    expect(events.filter(e => e!.kind === 'area')).toEqual([
      { kind: 'area', areaLevel: 1, areaId: 'G1_1', seed: '2071041774' },
      { kind: 'area', areaLevel: 15, areaId: 'G1_town', seed: '1' },
      { kind: 'area', areaLevel: 1, areaId: 'G1_1', seed: '2590316184' },
      { kind: 'area', areaLevel: 4, areaId: 'G1_4', seed: '3690647437' }
    ])
  })

  it('takes zone names from scene lines, and keeps screens apart', () => {
    expect(events.filter(e => e!.kind === 'zone').map(e => (e as { name: string }).name))
      .toEqual(['Clearfell Encampment', 'The Riverbank', 'The Grelwood', 'The Grelwood'])
    expect(events.filter(e => e!.kind === 'screen').map(e => (e as { name: string }).name))
      .toEqual(['(unknown)', '(null)', '(null)', 'Act 1', '(null)', 'Atlas'])
    expect(isScreen('Interlude 2')).toBe(true)
    expect(isScreen('The Red Vale')).toBe(false)
  })

  it('reads level, death, AFK, whispers, joined/left and trade results', () => {
    expect(parsePoe2Line(line('is now level 2'))).toEqual({ kind: 'level', charName: 'Exile_one', className: 'Mercenary', level: 2 })
    expect(parsePoe2Line(line('has been slain'))).toEqual({ kind: 'death', charName: 'Exile_one', suicide: false })
    expect(parsePoe2Line(line('committed suicide'))).toEqual({ kind: 'death', charName: 'Exile_one', suicide: true })
    expect(parsePoe2Line(line('AFK mode is now ON.'))).toEqual({ kind: 'afk', mode: 'afk', on: true, reply: null })
    expect(parsePoe2Line(line('Autoreply "This player'))).toEqual({ kind: 'afk', mode: 'afk', on: true, reply: 'This player is AFK.' })
    expect(parsePoe2Line(line('AFK mode is now OFF'))).toEqual({ kind: 'afk', mode: 'afk', on: false, reply: null })
    expect(parsePoe2Line(line('DND mode'))).toEqual({ kind: 'afk', mode: 'dnd', on: true, reply: 'busy' })
    expect(parsePoe2Line(line('@To'))).toEqual({ kind: 'whisper', to: true, guild: null, charName: 'Other_one', body: 'thanks' })
    expect(parsePoe2Line(line('@From'))).toMatchObject({ kind: 'whisper', to: false, guild: 'GLD', charName: 'Buyer_one' })
    expect((parsePoe2Line(line('@From')) as { body: string }).body).toMatch(/^Hi, I would like to buy your Tabula Rasa/)
    expect(parsePoe2Line(line('has joined the area'))).toEqual({ kind: 'party', charName: 'Buyer_one', joined: true })
    expect(parsePoe2Line(line('has left the area'))).toEqual({ kind: 'party', charName: 'Buyer_one', joined: false })
    expect(parsePoe2Line(line('Trade accepted'))).toEqual({ kind: 'trade', accepted: true })
    expect(parsePoe2Line(line('Trade cancelled'))).toEqual({ kind: 'trade', accepted: false })
  })

  it('ignores chat, NPC talk and engine noise, and chat can\'t fake a level', () => {
    for (const part of ['#Someone', '#Faker', 'Bloated Miller', 'Tile hash', 'Lost focus', 'LOG FILE OPENING', 'joined trade chat', 'has received +10%', 'Passive Skill Points', 'User agent']) {
      expect(parsePoe2Line(line(part))).toBeNull()
    }
  })

  it('hands area, zone and level to the shared reading, nothing else', () => {
    expect(poe2LogEvent(line('Set Source [The Riverbank]'))).toEqual({ kind: 'zone', name: 'The Riverbank' })
    expect(poe2LogEvent(line('Set Source [Act 1]'))).toBeNull()
    expect(poe2LogEvent(line('has been slain'))).toBeNull()
    expect(poe2LogEvent(line('"G1_4"'))).toEqual({ kind: 'area', areaLevel: 4, areaId: 'G1_4', seed: '3690647437' })
  })
})

describe('swapping the shared reader', () => {
  afterEach(() => { useLogReader(null) })
  it("parseLogLine reads PoE 2's game starts, AFK and deaths as PoE 1's", () => {
    useLogReader(poe2LogEvent)
    expect(parseLogLine(line('LOG FILE OPENING'))).toEqual({ kind: 'opening' })
    expect(parseLogLine(line('AFK mode is now ON.'))).toEqual({ kind: 'afk', on: true })
    expect(parseLogLine(line('AFK mode is now OFF'))).toEqual({ kind: 'afk', on: false })
    expect(parseLogLine(line('has been slain'))).toEqual({ kind: 'death', charName: 'Exile_one' })
    // Not read as a death by any tool today.
    expect(parseLogLine(line('committed suicide'))).toBeNull()
    expect(parseLogLine(line('DND mode'))).toBeNull()
    useLogReader(null)
  })

  it('parseLogLine reads PoE 2 scene lines once PoE 2\'s reader is in', () => {
    const scene = line('Set Source [The Riverbank]')
    useLogReader(poe2LogEvent)
    expect(parseLogLine(scene)).toEqual({ kind: 'zone', name: 'The Riverbank' })
    useLogReader(null)
    expect(parseLogLine(scene)).toBeNull()
  })
})

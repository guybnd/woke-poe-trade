// A passive's stat text: the game's own line breaks inside a sentence are
// joined, the ones between two stats stay (both games' trees).
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { statLines } from '@/web/woke/shared/stat-lines'

const DATA = join(__dirname, '../../public/data')
function broken (file: string): string[] {
  const out = new Set<string>()
  const walk = (x: unknown): void => {
    if (typeof x === 'string') { if (x.includes('\n')) out.add(x) } else if (x && typeof x === 'object') Object.values(x).forEach(walk)
  }
  walk(JSON.parse(readFileSync(join(DATA, file), 'utf8')))
  return [...out]
}

describe('statLines', () => {
  it('joins a sentence the game breaks', () => {
    expect(statLines('For each corpse within 6 metres, you and Allies within 6 metres Regenerate 5 Mana\nper second, up to 50 per second')).toHaveLength(1)
    expect(statLines('10% increased Critical Strike Chance for each Mine Detonated\nRecently, up to 100%')).toHaveLength(1)
    expect(statLines('Auras from your Skills grant 3% increased Attack and Cast\nSpeed to you and Allies')).toHaveLength(1)
  })
  it('keeps two stats apart', () => {
    expect(statLines('Removes all mana\n10% more maximum Life\nSkills Cost Life instead of Mana')).toEqual(['Removes all mana', '10% more maximum Life', 'Skills Cost Life instead of Mana'])
    expect(statLines('Auras from your Skills can only affect you\nAura Skills have 1% more Aura Effect')).toHaveLength(2)
    expect(statLines('Storm and Plant Spells:\n• deal 50% more damage\n• cost 50% less\n• have 75% less duration')).toHaveLength(4)
    expect(statLines('Every 10 seconds:\nTake 50% less Damage from Hits for 5 seconds')).toHaveLength(2)
  })
  it('no line of either tree starts mid-sentence', () => {
    for (const file of ['tree/passive-tree.json', 'poe2/passive-tree.json']) {
      const all = broken(file)
      expect(all.length).toBeGreaterThan(20)
      expect(all.flatMap(statLines).filter(l => /^[a-z]/.test(l))).toEqual([])
    }
  })
})

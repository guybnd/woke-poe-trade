// A run's map count with Session story off: its map history is empty, so the
// maps come from Client.txt itself (a user's runs all read "0 maps").
import { describe, it, expect, vi } from 'vitest'

const H = 3_600_000
const T0 = new Date(2026, 10, 27, 18, 0, 0).getTime()
const stamp = (ms: number) => {
  const d = new Date(ms)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} 1 abc [DEBUG Client 1]`
}
const area = (ms: number, id: string, seed: number) => `${stamp(ms)} Generating level 83 area "${id}" with seed ${seed}`
const LINES = [
  area(T0 + 60_000, 'HideoutCelestial', 1),
  area(T0 + 120_000, 'MapWorldsStrand', 11),
  area(T0 + 600_000, 'HideoutCelestial', 1),
  // Back through the portal: the same map.
  area(T0 + 660_000, 'MapWorldsStrand', 11),
  area(T0 + 900_000, 'HideoutCelestial', 1),
  area(T0 + 960_000, 'MapWorldsStrand', 22),
  area(T0 + 1_500_000, 'HideoutCelestial', 1),
  area(T0 + 1_560_000, 'MapWorldsCrimsonTemple', 33)
]

vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async () => ({ path: 'C:/PoE/logs/Client.txt', lines: LINES })
}))

const { runTimeIn, timeOrKept } = await import('@/web/woke/net-worth/run-time')
const { runMapCount, shownMaps } = await import('@/web/woke/net-worth/runs')

describe('a run counts its maps from Client.txt', () => {
  it('counts each map once, a portal back in included', async () => {
    const read = await runTimeIn(T0, T0 + H)
    expect(read?.maps).toBe(3)
  })

  it('only the maps opened inside the run', async () => {
    const read = await runTimeIn(T0 + 800_000, T0 + 1_520_000)
    expect(read?.maps).toBe(1)
  })

  it('the kept time keeps the read maps', async () => {
    const read = await runTimeIn(T0 + 2 * H, T0 + 3 * H)
    const kept = { map: H, play: 0, hub: 0, off: 0 }
    expect(timeOrKept({ ms: { map: 0, play: 0, hub: 0, off: H }, fights: 0, maps: 2 }, kept)?.maps).toBe(2)
    expect(read?.maps).toBe(0)
  })
})

describe('runMapCount', () => {
  it('takes the larger of map history and Client.txt', () => {
    // Session story off: no history, Client.txt has them.
    expect(runMapCount(0, 7)).toBe(7)
    // Client.txt no longer covers an old run: history stands.
    expect(runMapCount(5, 0)).toBe(5)
    expect(runMapCount(4, null)).toBe(4)
    expect(runMapCount(null, 3)).toBe(3)
    expect(runMapCount(null, null)).toBeNull()
  })

  it('a live run with nothing read yet shows 0, a stopped one what Stop kept', () => {
    expect(shownMaps({}, runMapCount(null, undefined))).toBe(0)
    expect(shownMaps({ stoppedAt: 10, final: { profitChaos: 0, maps: 6, perMapChaos: null, perHourChaos: null } }, runMapCount(0, 2))).toBe(6)
  })
})

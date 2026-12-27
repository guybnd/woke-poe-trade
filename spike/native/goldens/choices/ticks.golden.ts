// "Always tick" and "Never tick" (tick-prefs.ts): made-up choices and rows,
// and what today's code ticks, saves and forgets.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'

let seed = 21
// The products stay whole numbers: rounded ones come round again after a few hundred.
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
const TAGS = ['pseudo', 'explicit', 'implicit', 'fractured', 'crafted', 'enchant', 'property']
const REFS = ['#% increased Movement Speed', '+# to maximum Life', '#% increased Rarity of Items found']

it('writes the ticks golden', async () => {
  await loadGameData()
  stubPage()
  const Config = await import('@/web/Config')
  const { ensureWokeConfig } = await import('@/web/woke/modules')
  const { activeGame } = await import('@/web/woke/game')
  const { applyTickPrefs, setTickPref, tickPref } = await import('@/web/woke/price-insight/tick-prefs')
  const { Host } = await import('@/web/background/IPC')
  vi.spyOn(Host, 'sendEvent').mockImplementation(() => {})
  const lines: unknown[] = []
  for (const game of ['poe1', 'poe2'] as const) {
    activeGame.value = game
    for (let i = 0; i < 400; i++) {
      const config = copy(ensureWokeConfig(Config.defaultConfig())) as any
      const w = config.widgets.find((w: any) => w.wmType === 'price-check')
      if (rnd() < 0.85) w.wokeTickPrefs = Object.fromEntries(TAGS.flatMap(t => REFS.map(r => [`${t}|${r}`, one(['on', 'off'])])).filter(() => rnd() < 0.3))
      Config.updateConfig(copy(config))
      const rows = Array.from({ length: 8 }, () => ({
        tag: one(TAGS), statRef: one(REFS), disabled: rnd() < 0.5, not: rnd() < 0.1, inTotal: rnd() < 0.1, hidden: rnd() < 0.1 ? 'hidden' : undefined, mapExtra: rnd() < 0.1
      })) as any[]
      const before = copy(rows)
      const prefs = rows.map(r => tickPref(r) ?? null)
      applyTickPrefs(rows)
      const after = rows.map(r => r.disabled)
      const row = one(rows)
      const choice = one(['on', 'off', undefined] as const)
      setTickPref(row, choice)
      lines.push({ game, config, rows: before, prefs, after, set: { row: rows.indexOf(row), choice: choice ?? null }, saved: copy(Config.AppConfig<any>('price-check').wokeTickPrefs) })
    }
  }
  fs.writeFileSync(path.join(__dirname, 'ticks.ndjson.gz'), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  setTimeout(() => process.exit(0), 100).unref()
})

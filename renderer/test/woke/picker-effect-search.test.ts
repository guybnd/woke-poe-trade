// The item picker's Add box also finds notables by what they do: "attack
// speed" lists every Megalomaniac notable with an attack speed line, name
// matches first, each with the line that matched (pickers/match.ts). Guy,
// 22 Dec 2026. Both games, with each game's real passive tree and real
// Megalomaniac list.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'node:fs'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', language: 'en', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import * as Data from '@/assets/data'
import { pickList } from '@/web/price-check/filters/pickers/options'
import type { PickOption } from '@/web/price-check/filters/pickers/options'
import { matchOptions } from '@/web/price-check/filters/pickers/match'
import { virtualUnique } from '@/web/woke/ui/tooltip/item-menu-logic'
/* eslint-enable import-x/first */

// The tree's notable lines by name, as treeLines() reads them in the app.
function treeLines (game: 'poe1' | 'poe2') {
  const by = new Map<string, string[]>()
  if (game === 'poe1') {
    const t = JSON.parse(readFileSync('public/data/tree/passive-tree.json', 'utf8'))
    for (const [, , , kind, name, stats] of Object.values<[number, number, number, string, string, string[]]>(t.nodes)) if (kind === 'notable' && !by.has(name)) by.set(name, stats.flatMap((s: string) => s.split('\n')))
    // Megalomaniac's notables are cluster jewel notables.
    for (const [name, n] of Object.entries<{ stats: string[] }>(t.clusters.named)) if (!by.has(name)) by.set(name, n.stats.flatMap((s: string) => s.split('\n')))
  } else {
    const t = JSON.parse(readFileSync('public/data/poe2/passive-tree.json', 'utf8'))
    for (const n of Object.values<{ kind: string, name: string, stats: string[] }>(t.nodes)) if (n.kind === 'notable' && !by.has(n.name)) by.set(n.name, n.stats.flatMap((s: string) => s.split('\n')))
  }
  return (name: string) => by.get(name)
}

for (const game of ['poe1', 'poe2'] as const) {
  describe(`${game}: Megalomaniac's Add box`, () => {
    let options: PickOption[]
    beforeAll(async () => {
      Data.useGameData(game); await Data.init('en')
      const item = virtualUnique(Data.ITEM_BY_REF('UNIQUE', 'Megalomaniac')![0])
      options = (await pickList('megalo', item, treeLines(game))).options
      expect(options.filter(o => o.lines?.length).length).toBeGreaterThan(50)
    })

    it('lists notables whose effect has the words, after the name matches, with the matched line', () => {
      const found = matchOptions(options, 'attack speed')
      const byLine = found.filter(m => m.line)
      expect(byLine.length).toBeGreaterThan(5)
      // Loosely: each word starts a word of the line ("Attack and Cast Speed" too).
      for (const m of byLine) expect(m.line!.toLowerCase()).toMatch(/\battack.*\bspeed|\bspeed.*\battack/)
      expect(byLine.some(m => /attack speed/i.test(m.line!))).toBe(true)
      // Every name match comes before every effect match.
      const firstLine = found.findIndex(m => m.line)
      expect(found.slice(firstLine).every(m => m.line)).toBe(true)
      expect(found.slice(0, firstLine).every(m => /attack/i.test(m.option.label) && /speed/i.test(m.option.label))).toBe(true)
    })

    it('puts a notable named by the query first', () => {
      const named = options.find(o => o.lines?.length)!
      expect(matchOptions(options, named.label)[0].option.key).toBe(named.key)
    })

    it('needs a few letters before it reads effects', () => {
      expect(matchOptions(options, 'at').every(m => !m.line)).toBe(true)
      expect(matchOptions(options, '').length).toBe(options.length)
    })
  })
}

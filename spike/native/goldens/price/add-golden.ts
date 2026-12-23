// "Add a mod": what today's search lists, counts and adds for many typed words,
// on one item of every kind of gear in the fixtures.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { STATS_ITERATOR, STAT_BY_REF_V2, isPoe2Data } from '@/assets/data'
import { ItemCategory } from '@/parser'
import { ADD_KINDS, addedModFrom, kindCounts, searchAddIndex, sharedAddIndex } from '@/web/woke/price-insight/add-mod-search'
import { augmentIdsOffItem, runeLines } from '@/web/woke/price-insight/augment-runes'
import { explicitPool } from '@/web/woke/price-insight/explicit-pools'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

const QUERIES = ['life', 'maximum life', '+# to max', 'energy shield', 'res', 'fire res', '% increased', 'attack speed', 'crit', 'armour', 'to all', 'movement', 'level of', 'rune', 'iron rune',
  'soul core', 'greater', 'adept', 'quality', 'rarity', 'pack size', 'monsters', 'reflect', 'minion', 'spirit', 'charm', 'flask', 'chance', 'x', 'zzz', 'ma li', 'adds # to # fire', '10%', '"', "can't", 'gem', 'leech', 'a']

export function writeAdd (game: 'poe1' | 'poe2') {
  const dirs = game === 'poe1' ? ['items', 'items-new-league'] : ['poe2']
  const pools = game === 'poe2' ? JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../renderer/public/data/poe2/explicit-pools.json'), 'utf-8')) : undefined
  const seen = new Set<string>()
  const lines: string[] = []
  const all = Array.from(STATS_ITERATOR('')).map(s => s.ref)
  let nth = 0
  for (const id of dirs.flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr()) continue
    const item = res.value
    const key = `${item.category}|${item.info.namespace}|${(item.uniqueBase as any ?? item.info as any).tags?.join()}`
    if (seen.has(key)) continue
    seen.add(key)
    const map = item.category === ItemCategory.Map
    const poe2 = !map && isPoe2Data()
    const index = sharedAddIndex(STATS_ITERATOR, map ? 'map' : 'item')
    const runes = poe2 ? runeLines(item) : []
    const off = poe2 ? augmentIdsOffItem(item) : undefined
    const pool = poe2 ? explicitPool(pools, item) : undefined
    // Two words of a few stats, so other texts come up on every item.
    const more = Array.from({ length: 12 }, () => all[(nth++ * 397) % all.length].split(' ').filter(w => !w.includes('\n')).slice(-2).join(' '))
    const asked = [...QUERIES, ...more].map(q => {
      const list = (k: any) => searchAddIndex(index, q, k, 12, runes, off, pool).map(h => {
        const ids = h.kind === 'rune' && off?.size ? h.entry.ids.rune?.filter(i => !off.has(i)) : undefined
        const e = ids?.length ? { ...h.entry, ids: { ...h.entry.ids, rune: ids } } : h.entry
        const mod = addedModFrom(e, h.kind, { group: STAT_BY_REF_V2(e.ref), category: item.category })
        return [h.entry.ref, h.kind, h.rune ? [h.rune.rune, h.rune.line, h.rune.value ?? null] : null, !!h.unusual, mod.tradeId]
      })
      const { all: total, ...counts } = kindCounts(index, q, runes, off)
      const kind = ADD_KINDS.map(k => k.kind).find((k, i) => counts[k] && i >= nth % 7)
      return { q, total, counts: ADD_KINDS.map(k => counts[k.kind]), all: list('all'), kind, one: kind && list(kind) }
    })
    lines.push(JSON.stringify({ id, text, map, asked }))
  }
  fs.writeFileSync(path.join(__dirname, `add-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} items`)
}

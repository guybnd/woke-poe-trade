// Everything Ctrl + Space finds for real typed searches, as the renderer's own
// palette test opens it: the game's data, a price for most items, saved lists.
//   line 1: the prices, the settings and the clock; then a line a search.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import { settle } from '../../../../renderer/test/helpers/mount-setup'
import { NOW, checked, hostAnswers, openPalette } from '../../../../renderer/test/helpers/palette'
import { queries } from './queries'

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: hostAnswers }))
vi.mock('@/web/woke/ui/tooltip/item-price-check', async (original) => ({ ...await original<object>(), openPriceCheck: checked }))

const game = process.env.GOLDEN_GAME as 'poe1' | 'poe2'

// A card without its functions: a number box as the two searches it writes.
function card (c: any): any {
  return JSON.parse(JSON.stringify(c, (k, v) => {
    if (k === 'fields' && Array.isArray(v)) return v.map((f: any) => ({ label: f.label, value: f.value, max: f.max, with: f.search(77777).replace('77777', '{n}'), without: f.search(null) }))
    return v
  }))
}
function entry (e: any, state: any): any {
  const base = { kind: e.kind, id: e.id, name: e.name, sub: e.sub, under: e.under, mod: e.mod, saved: e.saved }
  if (e.kind === 'price') return { ...base, type: e.group.type, prices: e.group.variants.map((v: any) => [v.variant, v.chaos]), labels: [...state.rowLabels?.(e.group)?.values?.() ?? []] }
  if (e.kind === 'item') return { ...base, ns: e.info.namespace, ref: e.info.refName }
  if (e.kind === 'lookup') return { ...base, icon: e.icon, card: card(e.card) }
  return { ...base, icon: e.icon, about: e.about, verb: e.verb, keys: e.keys, aliases: e.aliases }
}

it(`writes ${game}`, async () => {
  vi.useFakeTimers({ toFake: ['Date'], now: NOW })
  const palette = await openPalette(game)
  const { state } = palette
  const all = queries(game)
  const run = async (q: string) => { state.query = q; await settle(2) }
  // Each asks for the files it needs; they are in for the second time.
  for (const q of all) await run(q)
  await new Promise(resolve => setTimeout(resolve, 6000))
  for (const q of all) await run(q)
  await new Promise(resolve => setTimeout(resolve, 3000))
  const { lastWokePrices } = await import('@/web/woke/market/hook')
  const { AppConfig } = await import('@/web/Config')
  const { useLeagues } = await import('@/web/background/Leagues')
  const last = lastWokePrices()!
  const text = `{"overviews":[${last.chunks.map(c => c.lines.slice(0, c.lines.lastIndexOf(']}') + 2).replace(/\]\}\]\}\]\}$/, ']}]}').replace(/\]\}\]\}$/, ']}')).join(',')}]}`
  const out: any[] = [{ game, now: NOW, league: last.leagueId, start: useLeagues().startedAt.value, at: last.at, prices: text, settings: AppConfig(), divine: state.divine }]
  for (const q of all) {
    await run(q)
    out.push({
      q,
      found: state.rawSections.map((s: any) => ({ label: s.label, note: s.note, capped: s.capped, entries: s.entries.map((e: any) => entry(e, state)) })),
      shown: state.sections.map((s: any) => [s.label, s.entries.map((e: any) => e.id), s.hidden]),
      off: state.off, chips: state.chips?.map((c: any) => [c.id, c.count])
    })
  }
  fs.writeFileSync(path.join(__dirname, `found-${game}.ndjson.gz`), gzipSync(out.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${out.length} lines, ${out.reduce((n, l) => n + JSON.stringify(l).length, 0)} letters`)
  palette.unmount()
  vi.useRealTimers()
})

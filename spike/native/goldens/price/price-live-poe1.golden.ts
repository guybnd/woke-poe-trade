import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseItem, loadGameData } from '../../../../renderer/test/helpers/game-data'
import { loadWantedMods } from '@/web/price-check/filters/wanted-mods'
import { loadImplicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { bodyOf, build, plain, rowOrGroup } from './price-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

// The items a live check on Windows searched, byte for byte as they were read
// there: every filter with its tick and its numbers, and the search they make.
const ITEMS = path.join(__dirname, '../../tests-items/live-24-dec')

it('writes the PoE 1 items of the live check', async () => {
  await loadGameData()
  await loadWantedMods()
  await loadImplicitTable()
  const lines = fs.readdirSync(ITEMS).filter(f => f.endsWith('.txt')).sort().map(id => {
    const text = fs.readFileSync(path.join(ITEMS, id), 'utf-8')
    const made = build(parseItem(text), 'Covens')
    const presets = made.presets.map(p => ({ id: p.id, filters: plain(p.filters), stats: p.stats.map(rowOrGroup), body: bodyOf(p.filters, p.stats) }))
    return JSON.stringify({ id, text, leagues: [{ active: made.active, presets }] })
  })
  fs.writeFileSync(path.join(__dirname, 'live-poe1.ndjson.gz'), gzipSync(lines.join('\n') + '\n', { level: 9 }))
})

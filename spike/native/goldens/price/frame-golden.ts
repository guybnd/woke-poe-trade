// What an unidentified unique can be.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard, ItemInfluence } from '@/parser'
import { ITEMS_ITERATOR } from '@/assets/data'
import { narrowByInfluence } from '@/web/woke/shared/unique-influences'
import { PLACEHOLDER, rulesFrom } from '@/web/price-check/unidentified-resolver/poe2/rules'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

export function writeFrame (game: 'poe1' | 'poe2') {
  const lines: string[] = []
  const say = (kind: string, ask: unknown, answer: unknown) => { lines.push(JSON.stringify({ kind, ask, answer: answer ?? null })) }
  const data = path.join(__dirname, '../../../../renderer/public/data', game === 'poe2' ? 'poe2' : '')

  const wiki = game === 'poe2' ? JSON.parse(fs.readFileSync(path.join(data, 'uniques.json'), 'utf-8')).uniques : null
  const rules = rulesFrom(wiki && { get: (n: string) => wiki[n] })
  const sets = [[], [ItemInfluence.Shaper], [ItemInfluence.Elder], [ItemInfluence.Shaper, ItemInfluence.Elder], [ItemInfluence.Hunter]]
  for (const id of fixtureFiles(game === 'poe1' ? 'items' : 'poe2', '.txt')) {
    const res = parseClipboard(fixture(`${game === 'poe1' ? 'items' : 'poe2'}/${id}`))
    if (res.isErr()) continue
    const base = res.value.info.unique?.base ?? res.value.info.refName
    const names = [...new Set([...ITEMS_ITERATOR(JSON.stringify(base))]
      .filter(m => m.namespace === 'UNIQUE' && m.unique!.base === base && !(game === 'poe2' && PLACEHOLDER.test(m.refName))).map(m => m.refName))]
    if (!names.length) continue
    const list = names.map(refName => ({ refName }))
    const drops = game === 'poe2' ? list.filter(c => !rules.ruledOut(c.refName)) : list
    say('unid', { base }, [names, ...sets.map(s => narrowByInfluence(drops.length ? drops : list, s).map(c => c.refName))])
  }
  fs.writeFileSync(path.join(__dirname, `frame-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} answers`)
}

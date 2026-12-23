// What surrounds a check: where a dragged or resized window stands, quest
// items' cards, items the data doesn't know, and what an unidentified unique can be.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard, ItemInfluence } from '@/parser'
import { ITEMS_ITERATOR } from '@/assets/data'
import { floatingLayout, movedPosition, resizedPosition } from '@/web/price-check/window-position'
import { clampDrag } from '@/web/woke/ui/drag'
import { questSections, questItemName } from '@/web/woke/quest-items/quest-items'
import { newItemQuery, newItemNote, newItemNoteShort, newItemTradeBody } from '@/web/woke/new-item/query'
import { narrowByInfluence } from '@/web/woke/shared/unique-influences'
import { PLACEHOLDER, rulesFrom } from '@/web/price-check/unidentified-resolver/poe2/rules'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

export function writeFrame (game: 'poe1' | 'poe2') {
  const lines: string[] = []
  const say = (kind: string, ask: unknown, answer: unknown) => { lines.push(JSON.stringify({ kind, ask, answer: answer ?? null })) }
  const data = path.join(__dirname, '../../../../renderer/public/data', game === 'poe2' ? 'poe2' : '')

  for (const screen of [{ w: 1920, h: 1080 }, { w: 1280, h: 720 }, { w: 400, h: 300 }]) {
    for (const pos of [{ x: 0, y: 0 }, { x: 50, y: 10 }, { x: 99, y: 99, w: 640 }, { x: 30, y: 60, w: 500, h: 700 }, { x: 10, y: 5, w: 3000, h: 3000 }]) {
      const at = floatingLayout(pos, screen, 460)
      const height = at.height ?? Math.min(600, screen.h - at.top)
      const start = { left: at.left, top: at.top, width: at.width, height }
      const box = { ...start, right: at.left + at.width, bottom: at.top + height }
      say('stand', { screen, pos }, [at.left, at.top, at.width, at.height ?? null, at.side === 'inventory'])
      for (const [dx, dy] of [[0, 0], [37, -20], [-5000, -5000], [5000, 5000], [250.5, 80.25]]) {
        const c = clampDrag(box, dx, dy, screen.w, screen.h)
        say('move', { screen, pos, start, dx, dy }, [c.dx, c.dy, movedPosition(pos, start, c.dx, c.dy, screen)])
        for (const [w, h] of [[dx, null], [null, dy], [dx, dy]]) say('size', { screen, pos, start, dw: w, dh: h }, resizedPosition(pos, start, w, h, screen))
      }
    }
  }

  for (const q of JSON.parse(fs.readFileSync(path.join(data, 'quest-items.json'), 'utf-8')).items) {
    // Only what the card draws: a row's label and value, a part's label and lines. The item's own tooltip is drawn apart.
    say('quest', q.name, questSections(q).filter((s: any) => !s.tip).map((s: any) => ({
      label: s.label ?? null, rows: (s.rows ?? []).map((r: any) => [r.label, r.value]), text: [s.text ?? []].flat()
    })))
  }

  const dirs = [...(game === 'poe1' ? ['items'] : ['poe2']), 'items-new-league', 'quest-items']
  for (const id of dirs.flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const q = newItemQuery(text)
    say('text', text, { id, quest: questItemName(text), item: q && [newItemNote(q), newItemNoteShort(q), newItemTradeBody(q)] })
  }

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

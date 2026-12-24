// The art match on real Amethyst Ring icons, in both games: an unidentified Original
// Sin linked in chat was named Blackflame. Chat text and the tooltip beside the link
// must fit no unique; the same ring in a slot must still be found.
import fs from 'fs'
import path from 'path'
import { PNG } from 'pngjs'
import { describe, expect, it } from 'vitest'
import { CELL, cropSquare, finishGuess, makeTemplate, prepareShot, scoreCandidate } from '../../main/src/woke/unid-art-match'

const DIR = path.join(__dirname, '../fixtures/unid-art')
const png = (file: string) => {
  const p = PNG.sync.read(fs.readFileSync(path.join(DIR, file)))
  return { width: p.width, height: p.height, data: new Uint8Array(p.data) }
}
const { icons, shots } = JSON.parse(fs.readFileSync(path.join(DIR, 'shots.json'), 'utf8')) as {
  icons: Record<'poe1' | 'poe2', Array<{ name: string, file: string }>>
  shots: Array<{ file: string, game: 'poe1' | 'poe2', where: 'chat' | 'slot', name: string, height: number, mx: number, my: number }>
}

function match (shot: typeof shots[number]) {
  const screen = png(shot.file)
  // The game's screenshot is BGRA.
  for (let i = 0; i < screen.data.length; i += 4) {
    const r = screen.data[i]; screen.data[i] = screen.data[i + 2]; screen.data[i + 2] = r
  }
  const cellPx = shot.height * CELL
  const one = { w: 1, h: 1 }
  const prepared = prepareShot(cropSquare({ ...screen, cellPx, mx: shot.mx, my: shot.my }, one), cellPx)
  const cands = icons[shot.game].map(i => ({ name: i.name, art: i.file, template: makeTemplate(png(i.file), one) }))
  return finishGuess(cands, cands.map(c => scoreCandidate(prepared, c.template)))
}

describe('unid art match: a real Original Sin among the Amethyst Ring uniques', () => {
  it.each(shots.filter(s => s.where === 'chat').map(s => [s.file, s] as const))('a chat link fits no unique: %s', (_, shot) => {
    expect(match(shot).sure).toBe(false)
  })
  it.each(shots.filter(s => s.where === 'slot').map(s => [s.file, s] as const))('in a slot it is found: %s', (_, shot) => {
    const res = match(shot)
    expect(res.ranked[0].name).toBe('Original Sin')
    expect(res.sure).toBe(true)
  })
})

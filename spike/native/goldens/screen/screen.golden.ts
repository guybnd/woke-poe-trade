// What today's app reads off every test screenshot. Read by crates/screen/tests.
import fs from 'fs'
import path from 'path'
import { brotliCompressSync, constants } from 'zlib'
import { expect, it } from 'vitest'
import { answer, make, scenes, startReader, trees } from './scenes'

it('saves what today reads', async () => {
  await startReader()
  const t = trees()
  const all = scenes().map(s => ({ ...s, is: answer(s, make(s.img), t, true) }))
  const text = JSON.stringify({ trees: { atlas: t.atlas, tree: t.tree }, scenes: all }, (_, v) => ArrayBuffer.isView(v) ? [...v as Float32Array] : v)
  fs.writeFileSync(path.join(__dirname, 'today.json.br'), brotliCompressSync(text, { params: { [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_QUALITY]: 9 } }))
  expect(all.length).toBeGreaterThan(80)
})

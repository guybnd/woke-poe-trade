// node --test tools/parcel.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { pack, unpack } from './parcel.mjs'
import { Picture } from './test/png.mjs'

test('pictures arrive pixel for pixel, with and without alpha, and other files as they are, in far fewer bytes', t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'parcel-')), from = path.join(dir, 'a'), to = path.join(dir, 'b'); t.after(() => fs.rmSync(dir, { recursive: true, force: true }))
  const picture = (each, shift) => { const p = new Picture(300, 200, Buffer.from(Array.from({ length: 300 * 200 * each }, (_, i) => (i * i >> 7) + (i > 90000 ? shift : 0)))); p.each = each; return p }
  fs.mkdirSync(path.join(from, 'panel'), { recursive: true }); fs.mkdirSync(path.join(from, 'dock'))
  for (const [f, each, shift] of [['panel/p1-one.png', 4, 0], ['panel/p2-one.png', 4, 9], ['dock/p1-ä.png', 3, 5]]) picture(each, shift).write(path.join(from, f))
  fs.writeFileSync(path.join(from, 'check.json'), '{"code":0}'); fs.writeFileSync(path.join(from, 'panel/broken.png'), 'no picture')
  const parcel = pack(from), files = ['panel/p1-one.png', 'panel/p2-one.png', 'dock/p1-ä.png']; unpack(parcel, to)
  for (const f of files) { const [a, b] = [Picture.read(path.join(from, f)), Picture.read(path.join(to, f))]; assert.deepEqual([b.w, b.h, b.each], [a.w, a.h, a.each]); assert.ok(b.data.equals(a.data), f) }
  assert.equal(fs.readFileSync(path.join(to, 'check.json'), 'utf8'), '{"code":0}'); assert.equal(fs.readFileSync(path.join(to, 'panel/broken.png'), 'utf8'), 'no picture')
  assert.ok(parcel.length < files.reduce((n, f) => n + fs.statSync(path.join(from, f)).size, 0) * 0.8)
  fs.mkdirSync(path.join(dir, 'none')); assert.equal(pack(path.join(dir, 'none')).length, 0)
})

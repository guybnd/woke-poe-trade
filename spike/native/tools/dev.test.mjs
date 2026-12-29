import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { asked, home, put, spare } from './dev.mjs'
import { pick, settings } from './dev-start.mjs'

const [A, B, C, D] = [1, 2, 3, 4].map(n => `20270101-00000${n}`), FILES = 'files-0123456789ab'
const made = () => fs.mkdtempSync(path.join(os.tmpdir(), 'woke-dev-'))
const write = (f, text = '') => { fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, text) }
const comes = (d, id, files = false) => {
  write(path.join(d, 'incoming', id, 'woke-app.exe'))
  if (files) write(path.join(d, 'incoming', FILES, 'page/index.html'))
  write(path.join(d, 'incoming/new.json'), JSON.stringify({ id, title: id, files: FILES, has: [id] }))
}

test('what is asked', () => {
  assert.deepEqual(asked(['A  title', '--from', '~/work/native-lane-1', '--alone']), { title: 'A title', from: '~/work/native-lane-1', alone: true })
  for (const wrong of [[], ['one', 'two'], ['x'.repeat(61)], ['a', '--from', 'x; rm']]) assert.throws(() => asked(wrong))
})

test('versions come, open and go back, and only those in use stay', () => {
  const d = made()
  assert.equal(pick(d, false), null)
  comes(d, A, true); put(d)
  assert.equal(pick(d, false).id, A)
  comes(d, B); put(d)
  assert.equal(pick(d, false).id, B)
  assert.equal(pick(d, true).id, A)
  assert.equal(pick(d, false).id, B)
  write(path.join(d, 'data/config.json'))
  comes(d, C); put(d)
  assert.ok(fs.existsSync(path.join(d, A)), 'A is the way back, B runs, C waits')
  assert.equal(pick(d, false).id, C)
  comes(d, D); put(d)
  assert.deepEqual(spare(d), [])
  assert.ok(!fs.existsSync(path.join(d, A)) && fs.existsSync(path.join(d, B)) && fs.existsSync(path.join(d, 'data/config.json')))
  fs.rmSync(d, { recursive: true })
})

test('it goes to the dev copy that runs, then to the one that ran last', () => {
  const d = made(), [mine, other, note] = ['mine', 'other', 'note'].map(n => path.join(d, n))
  const installed = path.join(d, 'installed/woke-app.exe'), runs = path.join(other, A, 'woke-app.exe')
  assert.equal(home(mine, [installed], note), mine)
  write(path.join(other, 'current.json'), '{}'); write(path.join(d, 'current.json'), '{}')
  assert.equal(home(mine, [installed, runs], note), other)
  assert.equal(home(mine, [], note), other)
  fs.rmSync(other, { recursive: true })
  assert.equal(home(mine, [], note), mine)
  fs.rmSync(d, { recursive: true })
})

test('half a version changes nothing', () => {
  const d = made()
  comes(d, A, true); put(d)
  write(path.join(d, 'incoming/new.json'), JSON.stringify({ id: B, title: B, files: FILES }))
  assert.throws(() => put(d))
  assert.equal(JSON.parse(fs.readFileSync(path.join(d, 'queued.json'))).id, A)
  fs.rmSync(d, { recursive: true })
})

test('settings are copied once, without the sign-in', () => {
  const d = made(), from = path.join(d, 'installed')
  for (const f of ['config.json', 'login.bin', 'web/x', 'loot/web']) write(path.join(from, f), 'old')
  settings(d, from)
  assert.deepEqual(fs.readdirSync(path.join(d, 'data')).sort(), ['config.json', 'loot'])
  write(path.join(d, 'data/config.json'), 'mine')
  settings(d, from)
  assert.equal(fs.readFileSync(path.join(d, 'data/config.json'), 'utf8'), 'mine')
  fs.rmSync(d, { recursive: true })
})

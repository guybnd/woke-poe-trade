// The parts of parts/play-keys.mjs over a made-up app, with the player's real methods.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import areas, { bind, copies, copyThenPaste, every, heard, leaked, lines } from './parts/play-keys.mjs'
import { Player } from './player.mjs'

const repo = fileURLToPath(new URL('../../../../', import.meta.url))
const part = id => areas.flatMap(a => a.parts).find(p => p.id === id)
const chord = k => k.replaceAll(' ', '')

/** An app that hears each of its hotkeys: `held` are another program's. `wrong`: it hears them twice, or `copies` twice. */
function start (kept, game, held, wrong) {
  const c = JSON.parse(fs.readFileSync(path.join(kept, 'apt-data/config.json'), 'utf8'))
  const mine = every(repo, game, held.known), log = [], hear = new Set()
  const say = l => { log.push(`   1.00  ${l}`); for (const f of [...hear]) f(l) }
  const has = k => JSON.stringify(c).includes(JSON.stringify(k.key))
  let front = true, got = []
  const session = {
    log, over: false, kept,
    until: f => new Promise(resolve => { const one = l => { const r = f(l); if (r !== undefined) { hear.delete(one); resolve(r) } }; hear.add(one) }),
    send: line => {
      const [what, rest] = line.split(' ')
      let told = ''
      if (what === 'front') told = String(front)
      else if (what === 'got') { told = got.join(' '); got = [] } else if (what === 'key' && rest === 'Shift+Space') front = !front
      else if (what === 'key') {
        const k = mine.find(k => k.key && chord(k.key) === rest && has(k) && !held.includes(k.key))
        if (k) {
          for (let i = 0; i < (wrong === true ? 2 : 1); i++) say(`  app: hotkey ${k.key}`)
          if (['copy', 'similar'].includes(k.does)) got.push('Ctrl+C', ...(wrong === 'copies' ? ['Ctrl+C'] : []))
          if (k.does === 'similar') got.push('paste[Two-Stone Ring]')
          if (k.does === 'line') got.push(`paste[${k.command ?? k.line ?? '"test 1"'}]`)
          if (k.does === 'opens') front = false
        } else got.push(rest)
      }
      say(`did ${what} ${told}`)
    }
  }
  const lost = mine.filter(k => k.key && has(k) && held.includes(k.key)).map(k => k.key)
  if (lost.length) say(`  app: hotkeys taken: ${lost.join(', ')}`)
  return session
}

async function play (game, held, wrong) {
  const kept = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-play-keys-'))
  try {
    fs.mkdirSync(path.join(kept, 'apt-data'))
    const file = path.join(kept, 'apt-data/config.json')
    const c = JSON.parse(fs.readFileSync(path.join(repo, `spike/native/crates/settings/data/poe${game}.json`), 'utf8')).default
    bind(c, every(repo, game), game)
    fs.writeFileSync(file, JSON.stringify(c))
    const seen = [], finds = { bad: [], check: (name, ok, saw) => { if (!ok) finds.bad.push(`${name}: ${saw}`); return !!ok }, unproven: why => { finds.why = why } }
    const ctx = { repo, game, name: 'hotkeys' }
    const open = () => {
      // Told of those it met so far, as the part itself is.
      const known = Object.assign([...held], { known: [...seen] }), s = start(kept, game, known, wrong)
      for (const l of s.log) for (const k of /taken: (.*)/.exec(l)?.[1].split(', ') ?? []) seen.push(k)
      const p = new Player(s, 0, '', ctx)
      // No tools' page here, and no waiting for what a real one would do.
      p.tools = async () => []
      return p
    }
    ctx.again = async ({ before }) => { before(kept); finds.again = (finds.again ?? 0) + 1; return { player: open() } }
    const first = open()
    await part('hotkeys').run({ player: first }, finds, ctx)
    return finds
  } finally { fs.rmSync(kept, { recursive: true }) }
}

const long = { timeout: 200000, concurrency: true }
test('hotkeys', long, async t => {
  await Promise.all([1, 2].flatMap(game => [
    t.test(`PoE ${game}: each key heard once`, async () => { const f = await play(game, []); assert.deepEqual([f.bad, f.why, f.again], [[], undefined, undefined]) }),
    t.test(`PoE ${game}: another program's keys are left to it, and others are used`, async () => {
      const f = await play(game, ['Ctrl + Alt + M', 'Ctrl + Alt + R'])
      assert.deepEqual([f.bad, f.why, f.again], [[], undefined, 1])
    }),
    t.test(`PoE ${game}: an app that copies twice for one press fails`, async () => assert.match((await play(game, [], 'copies')).bad.join('; '), /wiki: heard once.*heard 1 times, the game got "Ctrl\+C Ctrl\+C"/)),
    t.test(`PoE ${game}: an app that hears a key twice fails`, async () => assert.ok((await play(game, [], true)).bad.length > 20))
  ]))
})

test('a hotkey with no free key is left without one, and only that one', () => {
  const all = every(repo, 1).length, held = ['Ctrl + Alt', 'Ctrl + Shift'].flatMap(h => [...'ABDEGHIJKLMNOPQRSTUWXYZ1234567890'].map(k => `${h} + ${k}`))
  const left = every(repo, 1, held.slice(0, held.length - all + 2))
  assert.deepEqual(left.filter(k => !k.key).length, 2)
  assert.equal(new Set(left.filter(k => k.key).map(k => k.key)).size, all - 2)
  for (const game of [1, 2]) bind(JSON.parse(fs.readFileSync(path.join(repo, `spike/native/crates/settings/data/poe${game}.json`), 'utf8')).default, every(repo, game, held), game)
})

test('no two tools of one start have the same key', () => {
  const text = fs.readFileSync(new URL('./parts/play-keys.mjs', import.meta.url), 'utf8')
  const keys = ['ITEM_KEYS', 'AT', 'FIXED'].flatMap(name => [...new RegExp(`^const ${name} = (.*)$`, 'm').exec(text)[1].matchAll(/'((?:Ctrl|Alt|Shift) \+ .+?)'/g)].map(m => m[1]))
  keys.push(...[...text.matchAll(/(?:STEP|BUSY|SKIP) = '(.+?)'/g)].map(m => m[1]))
  assert.equal(keys.length, 5 + 10 + 3 + 3)
  assert.deepEqual(keys.filter((k, i) => keys.indexOf(k) !== i), [])
})

/** A player over a log as the session stores it: `[seconds, line]` each. */
const after = said => {
  const p = new Player({ until: () => new Promise(() => {}), log: ['   0.10    app: hotkey Ctrl + Alt + N'] }, 0, '', {})
  p.mark()
  for (const [at, line] of said) p.session.log.push(`${at.toFixed(2).padStart(7)}  ${line}`)
  return p
}
test('a key is heard as often as the log has it, however long the app has run', () => {
  const N = '  app: hotkey Ctrl + Alt + N', other = '  app: hotkey Ctrl + Alt + NumpadAdd'
  assert.equal(after([[6.01, N]]).session.log[1], '   6.01    app: hotkey Ctrl + Alt + N', 'as in a real log')
  for (const at of [6.01, 60.5, 100.25, 999.99, 1000, 9999.99, 10000, 123456.78]) {
    assert.equal(heard(after([[at, N]]), 'Ctrl + Alt + N'), 1, `once at ${at} s`)
    assert.equal(heard(after([[at, N], [at + 0.01, other], [at + 0.02, N]]), 'Ctrl + Alt + N'), 2, `twice at ${at} s`)
    assert.equal(heard(after([[at, other], [at, 'did key true']]), 'Ctrl + Alt + N'), 0, `never at ${at} s, and what came before isn't counted`)
    assert.deepEqual(after([[at, 'did got 12.50  Ctrl+C']]).since(), ['did got 12.50  Ctrl+C'], 'only the time in front goes')
  }
})
test('copies are counted one by one, and before the paste', () => {
  const similar = 'Ctrl+C Ctrl+F paste["Two-Stone Ring"] Enter'
  assert.deepEqual([copies(similar), lines(similar), copyThenPaste(similar), leaked(similar, 'Ctrl + Alt + S')], [1, ['"Two-Stone Ring"'], true, false])
  for (const wrong of ['', 'Ctrl+C', 'Ctrl+F paste["Two-Stone Ring"] Enter', 'Ctrl+C Ctrl+C Ctrl+F paste["Two-Stone Ring"] Enter', 'Ctrl+F paste["Two-Stone Ring"] Enter Ctrl+C', 'Ctrl+C paste[a] paste[a]']) assert.ok(!copyThenPaste(wrong), wrong)
  assert.deepEqual(['', 'Ctrl+C', 'Ctrl+C Ctrl+C', 'paste[ Ctrl+C ] Enter', 'C'].map(copies), [0, 1, 2, 0, 0])
  assert.ok(leaked('Ctrl+C S', 'Ctrl + Alt + S'))
})
test('the stand-in game tells each copy as it is asked for it, before anything that can go wrong with it', () => {
  const rust = fs.readFileSync(path.join(repo, 'spike/native/crates/app/examples/press.rs'), 'utf8')
  const arm = rust.slice(rust.indexOf('WM_KEYDOWN if wp.0 == 0x43'), rust.indexOf('WM_LBUTTONDOWN | WM_RBUTTONDOWN'))
  assert.ok(arm.indexOf('push("Ctrl+C".into())') > 0 && arm.indexOf('push("Ctrl+C".into())') < arm.indexOf('OpenClipboard'))
})

// The runner itself: node --test tools/test/runner.test.mjs
// The tests by `linux` play it whole, with made-up programs in place of Windows' own, and are left out on Windows.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { after, describe, test as one } from 'node:test'
import { badFolder, badMoment, changed, hostRules, look, mayStart, real, sites } from './safe.mjs'
import { AREAS, badNames, main, newerCode, somebodys } from './run.mjs'
import { fileURLToPath } from 'node:url'
import { cross, grown } from './png.mjs'
import { begin, of, pc, play, results } from './fake/pc.mjs'
import { MOST, NotReached, play as run } from './runner.mjs'
import { Session } from './session.mjs'

const starts = root => (fs.existsSync(path.join(root, 'starts.txt')) ? fs.readFileSync(path.join(root, 'starts.txt'), 'utf8').trim().split('\n').map(l => JSON.parse(l)) : [])
const alive = root => fs.readdirSync('/proc').filter(p => /^\d+$/.test(p)).filter(p => { try { return fs.readFileSync(`/proc/${p}/cmdline`, 'utf8').includes(path.join(root, 'bin')) } catch { return false } })

// Side by side: they mostly wait for programs to start.
const all = [], test = (...a) => all.push(a)
const linux = (name, ...a) => { const f = a.pop(); all.push([name, { ...a[0], skip: process.platform === 'win32' }, f]) }
const made = []
after(() => { for (const d of made) fs.rmSync(d, { recursive: true, force: true }) })
const folder = () => { made.push(fs.mkdtempSync(path.join(os.tmpdir(), 'woke-runner-'))); return made.at(-1) }

test('the whole run ends at its time, both games together: the app is shut, the rest is not reached, and the slowest are named', async () => {
  const root = folder(), did = [], said = [], wait = ms => new Promise(resolve => setTimeout(resolve, ms).unref())
  const part = (id, ms) => ({ id, limit: 60000, proves: {}, run: async (s, f) => { f.check('a', true); await wait(ms); return true } })
  const go = (parts, more) => run({ areas: [{ name: 'x', open: async () => ({ log: [], close: async () => { did.push('shut') }, picture: async () => false }), parts }], games: [1, 2], wanted: () => true, dir: path.join(root, String(did.length)), ctx: {}, say: l => said.push(l), ...more })
  const late = await go([part('quick', 10), part('slow', 150), part('endless', 60000), part('after', 1)], { most: 6000 })
  assert.deepEqual(late.results.filter(r => r.game === 1).map(r => r.result), ['PASS', 'PASS', 'NOT REACHED', 'NOT REACHED'])
  assert.ok(late.results.filter(r => r.game === 2).every(r => r.result === 'NOT REACHED') && !late.fine)
  assert.match(late.run.stopped, /^it took longer than/)
  assert.deepEqual(did, ['shut'], 'one start, and it was shut')
  assert.match(said.join('\n'), /in all\. Slowest: endless poe1 \d\.\d s, .*slow poe1 \d\.\d s/)
  assert.match(fs.readFileSync(path.join(root, '0/summary.md'), 'utf8'), /THE RUN FAILED: it took longer than/)
  // What went before the first part counts too, and a part that is over its own time is a failure of that part alone.
  assert.ok((await go([part('quick', 10)], { since: Date.now() - 1000, most: 900 })).results.every(r => r.result === 'NOT REACHED'))
  const own = await go([{ ...part('hangs', 60000), limit: 50 }, part('quick', 10)], { most: 5000 })
  assert.deepEqual([own.run.stopped, ...own.results.filter(r => r.game === 1).map(r => r.result)], [null, 'FAIL', 'PASS'])
  assert.equal(MOST, 285000, 'with the 15 s to shut the app: five minutes')
})
test('on a PC where somebody works nothing starts, unless it is asked for by its switch', async () => {
  // Any look at this PC is an error: it has to end before.
  const said = [], pc = new Proxy({}, { get: (_, k) => { if (k === 'somebodys') return true; throw new Error(`looked at ${String(k)}`) } }), go = (...argv) => main(argv, pc, AREAS, l => said.push(l))
  for (const argv of [[], ['--only', 'item-keys'], ['--failed'], ['--game', '2']]) assert.equal(await go(...argv), 2)
  assert.ok(said.length === 4 && said.every(l => /^Not started: .*--on-this-pc/.test(l)))
  assert.equal(await go('--list'), 0)
  await assert.rejects(go('--on-this-pc'), /looked at out/, 'asked for by hand it goes on')
  const github = { GITHUB_ACTIONS: 'true', RUNNER_ENVIRONMENT: 'github-hosted' }
  assert.deepEqual([{}, { CI: 'true' }, { GITHUB_ACTIONS: 'true' }, { ...github, RUNNER_ENVIRONMENT: 'self-hosted' }, github].map(somebodys), [true, true, true, true, false], "Guy's laptop can be GitHub's too")
})
test('a part that hangs has its time, and a script that dies is a failure', async () => {
  const root = folder(), log = []
  const make = () => ({ log: [], close: async () => { log.push('closed') }, picture: async () => false })
  const parts = [
    { id: 'hangs', limit: 100, proves: {}, run: () => new Promise(() => {}) }, { id: 'nothing', proves: {}, run: async () => true },
    { id: 'half', proves: {}, run: async (s, f) => { f.check('a', true); f.unproven('only a picture shows it'); return true } }, { id: 'fine', proves: {}, run: async (s, f) => { s.log.push('   1.00  the clipboard was busy 12 ms, held by svchost.exe'); f.note('open in 7 ms'); f.check('a', true); return true } }
  ]
  const out = await run({ areas: [{ name: 'x', games: [1], open: async () => { log.push('open'); return make() }, parts }], games: [1], wanted: () => true, dir: path.join(root, 'r'), ctx: {}, say: () => {} })
  assert.deepEqual(out.results.map(r => r.result), ['FAIL', 'FAIL', 'UNPROVEN', 'PASS'])
  assert.match(out.results[0].why, /longer/)
  assert.deepEqual(out.results.map(r => r.notes), [[], [], [], ['open in 7 ms', 'the clipboard was busy 12 ms, held by svchost.exe']], 'a wait for the clipboard and a time are told, and fail nothing')
  assert.match(fs.readFileSync(path.join(root, 'r/summary.md'), 'utf8'), /- fine, PoE 1: open in 7 ms\n- fine, PoE 1: the clipboard was busy 12 ms/)
  assert.deepEqual(log, ['open', 'closed', 'open', 'closed', 'open', 'closed'])
})
test('repeated and stopped half way, the tries that never came are not passed', async () => {
  const root = folder(), ctx = {}
  let n = 0
  const open = async () => ({ log: [], close: async () => null, picture: async () => false })
  const done = await run({ areas: [{ name: 'a', open, parts: [{ id: 'one', run: async (s, finds) => { finds.check('it works', true); if (++n === 2) finds.stop('something else runs'); return true } }] }], games: [1], wanted: () => true, fresh: true, times: () => 4, dir: path.join(root, 'out/x'), ctx, say: () => {} })
  assert.deepEqual([done.fine, done.results[0].result, done.results[0].tries.map(t => t.result)], [false, 'NOT REACHED', ['PASS', 'PASS', 'NOT REACHED', 'NOT REACHED']])
  assert.match(done.results[0].why, /^2 of 4 passed; try 3: the run was stopped/)
})
test('a part ends the app and starts it again on its folder: one log, and what comes after its time is shut', async () => {
  const root = folder(), did = [], wait = ms => new Promise(resolve => setTimeout(resolve, ms))
  const make = (name, slow = 0) => ({ log: [name], close: async () => { did.push(`shut ${name}`) }, picture: async () => false, redo: async opened => { await wait(slow); const s = make(`${name}+`); opened(s); return s } })
  const go = (part, slow) => run({ areas: [{ name: 'x', games: [1], open: async () => make('one', slow), parts: [part] }], games: [1], wanted: () => true, dir: path.join(root, part.id), ctx: {}, say: () => {}, trouble: () => (part.id === 'touches' && did.length ? 'a real folder changed' : null) })
  const again = async (s, f, ctx) => { f.check('a', true); const now = await ctx.again(); f.check('b', now.log.join() === 'one,## the app is started again,one+', now.log.join()); return true }
  assert.equal((await go({ id: 'fine', proves: {}, run: again })).results[0].result, 'PASS')
  assert.deepEqual(did.splice(0), ['shut one', 'shut one+'])
  assert.match((await go({ id: 'late', limit: 60, proves: {}, run: again }, 300)).results[0].why, /longer/)
  await wait(400)
  assert.ok(did.includes('shut one+'))
  did.length = 0
  const { run: r, results: [t] } = await go({ id: 'touches', proves: {}, run: again })
  assert.deepEqual([r.stopped, t.result], ['a real folder changed', 'NOT REACHED'])
  assert.ok(!did.includes('shut one+'), 'nothing is started after that')
})
test("an app that doesn't quit is a failure, and a crash doesn't ask it to", async () => {
  const root = folder(), asked = []
  const go = async (id, how) => {
    const s = { log: [], close: async () => null, picture: async () => false, quit: async () => { asked.push(id); return false }, redo: async (opened, more) => { asked.push(more); opened(s); return s } }
    const out = await run({ areas: [{ name: 'x', games: [1], open: async () => s, parts: [{ id, proves: {}, run: async (_, f, ctx) => { f.check('a', true); await ctx.again(how); return true } }] }], games: [1], wanted: () => true, dir: path.join(root, id), ctx: {}, say: () => {} })
    return out.results[0]
  }
  assert.match((await go('stays')).why, /told to quit, and didn't/)
  assert.equal((await go('crash', { crash: true, saved: true })).result, 'PASS')
  assert.deepEqual(asked, ['stays', { saved: true }])
})
test('a part that was not reached keeps the last lines too, without what is on the clipboard', async () => {
  const root = folder(), s = new Session(process.execPath, '-e', ['for (const l of ["  app: up", "did clip my own words", "did clip true"]) console.log(l)'], process.env, root)
  await s.ended
  const heard = s.log.map(l => l.slice(9))
  assert.deepEqual(heard, ['  app: up', 'did clip (12 characters)', 'did clip true'])
  await run({ areas: [{ name: 'x', games: [1], open: async () => ({ log: s.log, close: async () => null, picture: async () => false }), parts: [{ id: 'gave-up', proves: {}, run: async () => { s.log.push('the last line'); throw new NotReached('no such icon') } }] }], games: [1], wanted: () => true, dir: path.join(root, 'out/x'), ctx: {}, say: () => {} })
  const said = fs.readFileSync(path.join(root, 'out/x/summary.md'), 'utf8')
  assert.match(said, /## gave-up, PoE 1: not reached\n\n```\n.*the last line\n```/s)
})
test('no other part without a PASS of guard-stops in the same run, for the same program', async () => {
  const root = folder(), ran = []
  const part = (id, f) => ({ name: id, games: [1], open: async () => ({ log: [], close: async () => null, picture: async () => false }), parts: [{ id, proves: {}, run: f }] })
  const other = part('other', async (s, f) => { ran.push('other'); f.check('a', true); return true })
  for (const [name, f, why] of [
    ['fails', async (s, f) => { f.check('a', false); return true }, /guard-stops didn't pass: a/], ['proves nothing', async (s, f) => { f.check('a', true); f.unproven('only half'); return true }, /only half/],
    ['checks nothing', async () => true, /without checking/], ['throws', async () => { throw new Error('no') }, /didn't pass: no/], ['is not there', null, /wasn't played/], ['comes after', async (s, f) => { f.check('a', true); return true }, /wasn't played/]
  ]) {
    const first = f && part('guard-stops', f), areas = name === 'comes after' ? [other, first] : [first, other].filter(Boolean)
    const out = await run({ areas, games: [1], first: { id: 'guard-stops', passed: () => ran.push('passed') }, wanted: () => true, dir: path.join(root, name), ctx: {}, say: () => {} })
    assert.match(out.run.stopped, why, name)
    assert.equal(out.results.find(r => r.id === 'other').result, 'NOT REACHED')
  }
  assert.deepEqual(ran, [])
})
linux('a program built again after the guard was tried is not started', { timeout: 180000 }, async () => {
  // Built again after the guard was tried: that PASS says nothing of the new one.
  const again = pc(), app = path.join(again, 'bin/woke-app'), old = fs.readFileSync(app, 'utf8')
  fs.unlinkSync(app); fs.writeFileSync(app, old, { mode: 0o755 })
  const p = begin(again, ['--only', 'item-keys', '--game', '1'], { FAKE_GROWS: app })
  const { code, said } = await p.done
  assert.equal(code, 1)
  assert.match(said, /THE RUN FAILED: the app was built again during the run/)
  assert.deepEqual(starts(again), [])
})
test("the keyboard's lights are as before the run, whatever became of the part that changed one", async () => {
  const WAS = 'CapsLock=off NumLock=on ScrollLock=off', ON = 'CapsLock=on NumLock=on ScrollLock=off'
  const go = async (run1, { stuck = false, stop = false } = {}) => {
    let lit = WAS, seen = null, ended = 0
    const ctx = {}, root = folder(), change = () => { lit = ON }
    const parts = [{ id: 'one', limit: 200, run: (s, f) => { f.check('a', true); return run1(change, f, ctx) } }, { id: 'two', run: async (s, f) => { seen = lit; f.check('b', true); return true } }]
    const done = await run({ areas: [{ name: 'x', games: [1], open: async () => ({ log: [], close: async () => { ended++ }, picture: async () => false }), parts }], games: [1], wanted: () => true, dir: path.join(root, 'r'), ctx, say: () => {}, lights: { read: () => lit, put: was => { if (stuck) return 'no front'; lit = was; return '' } } })
    return { lit, seen, ended, done, sum: fs.readFileSync(path.join(root, 'r/summary.md'), 'utf8') }
  }
  const ways = { passes: async c => { c(); return true }, fails: async (c, f) => { c(); f.check('no', false) }, throws: async c => { c(); throw new Error('the app is gone') }, 'gives up': async c => { c(); throw new NotReached('no') }, hangs: c => { c(); return new Promise(() => {}) } }
  for (const [how, part] of Object.entries(ways)) {
    const r = await go(part)
    assert.deepEqual([r.lit, r.seen, r.done.fine, r.ended], [WAS, WAS, false, 2], how)
    assert.deepEqual(r.done.run.left, ["one poe1 changed the keyboard's lights: CapsLock was off"], how)
    assert.match(r.sum, /one poe1 changed the keyboard's lights/)
  }
  const none = await go(async () => true)
  assert.deepEqual([none.done.fine, none.done.run.left, none.ended], [true, [], 1])
  const stopped = await go(async (c, f, ctx) => { c(); await ctx.stop('it was stopped by hand'); return true })
  assert.deepEqual([stopped.lit, stopped.seen], [WAS, null])
  // What can't be put back is said once, with what to press, and not blamed on the parts after it.
  const stuck = await go(ways.passes, { stuck: true })
  assert.equal(stuck.done.run.left.length, 2, stuck.done.run.left.join('; '))
  assert.match(stuck.done.run.left[1], /NOT as before the run: CapsLock was off\. Press it once by hand \(no front\)/)
})
test('every folder it is told of is compared, one that comes too', () => {
  const root = folder(), docs = path.join(root, 'docs'), at = (...p) => path.join(docs, ...p)
  fs.mkdirSync(at('Other'), { recursive: true })
  const folders = { building: { dir: docs, only: /^path ?of ?building/i }, own: path.join(root, 'own') }
  const before = look(folders)
  assert.deepEqual(changed(before, look(folders)), [])
  fs.writeFileSync(at('Other/new.txt'), 'of another program')
  assert.deepEqual(changed(before, look(folders)), [])
  fs.mkdirSync(at('Path of Building (PoE2)')); fs.mkdirSync(path.join(root, 'own'))
  assert.deepEqual(changed(before, look(folders)), ['new: building/Path of Building (PoE2)', 'new: own'], 'also empty')
  const there = look(folders)
  fs.mkdirSync(at('Path of Building (PoE2)/Builds')); fs.writeFileSync(at('Path of Building (PoE2)/Builds/a.xml'), 'a')
  assert.equal(changed(there, look(folders)).length, 2)
  assert.match(badFolder(at('Path of Building (PoE2)/test'), folders), /building/)
  assert.equal(badFolder(at('Other/test'), folders), null)
})
linux('a guard that lets a start through ends the run there', { timeout: 180000 }, async () => {
  for (const [loose, tries] of [['home', 1], ['both', 4]]) {
    const root = pc(), { code } = await play(root, ['--only', 'item-keys', '--game', '1'], { FAKE_LOOSE: loose })
    const r = results(root), g = of(r, 'guard-stops', 1)
    assert.equal(code, 1)
    assert.equal(g.result, 'FAIL')
    assert.equal(g.checks.length, tries * 3)
    assert.match(g.why, /the app stops itself/)
    assert.equal(starts(root).length, 1)
    assert.equal(of(r, 'item-keys', 1).result, 'NOT REACHED')
    assert.deepEqual(alive(root), [])
  }
})
linux('a build without the guard: nothing is started, and it says so', async () => {
  const root = pc(), app = path.join(root, 'bin/woke-app'), mark = path.join(root, 'it-ran')
  fs.unlinkSync(app)
  fs.writeFileSync(app, `#!/usr/bin/env node\nrequire('node:fs').writeFileSync(${JSON.stringify(mark)}, ''); console.log('ready'); setInterval(() => {}, 1000)`, { mode: 0o755 })
  for (const args of [[], ['--only', 'item-keys']]) {
    const { code, said } = await play(root, args)
    assert.equal(code, 2)
    assert.match(said, /Not started: this build has no guard, so nothing was started/)
  }
  assert.ok(!fs.existsSync(mark))
})
linux('stopped half way, by Ctrl+C or killed: what was done is there, and nothing runs on', { timeout: 180000 }, async () => {
  for (const how of ['SIGINT', 'SIGKILL']) {
    const root = pc(), p = begin(root, ['--game', '1', '--only', 'alt-see-through,item-keys,dock-places,dock-lines'], { FAKE_DO: '{"dock-places poe1":"hang"}' })
    while (!/PASS +item-keys/.test(p.said)) await new Promise(resolve => setTimeout(resolve, 50))
    // The next app, which hangs: up for a whole second, as the one before it can still be going. A busy machine takes its time.
    for (let i = 0, up = 0; i < 300 && up < 5; i++) { await new Promise(resolve => setTimeout(resolve, 200)); up = alive(root).length ? up + 1 : 0 }
    assert.ok(alive(root).length > 0)
    p.kill(how)
    await p.done
    await new Promise(resolve => setTimeout(resolve, 1500))
    const r = results(root)
    assert.deepEqual(['alt-see-through', 'item-keys', 'dock-lines'].map(id => of(r, id, 1).result), ['PASS', 'PASS', 'NOT REACHED'])
    assert.deepEqual(alive(root), [], how)
    if (how === 'SIGINT') assert.match(r.stopped, /by hand/)
  }
})
linux('a real folder that changed fails the whole run at once', async () => {
  const root = pc(), { code, said } = await play(root, ['--game', '1', '--only', 'item-keys,dock-places'], { FAKE_DO: '{"item-keys poe1":"touch"}' })
  assert.equal(code, 1)
  assert.match(said, /THE RUN FAILED: real folders changed during it\. new: a loot filter in Path of Exile's documents/)
  assert.ok(!said.includes('new.filter'), "a player's filter isn't named")
  assert.match(said, /Loot filters in the real game folders: 1, and something there CHANGED/)
  const r = results(root)
  assert.match(fs.readFileSync(path.join(r.dir, 'summary.md'), 'utf8'), /\*\*THE RUN FAILED/)
  assert.equal(of(r, 'dock-places', 1).result, 'NOT REACHED', 'nothing is played after it')
})
linux('a program opened half way ends the run there, and what passed stays', async () => {
  const root = pc(), dev = 'E:\\Git\\woke\\woke-poe-trade-dev\\electron.exe'
  // Looks: the start, the guard's seven, then one a start.
  const { code, said } = await play(root, ['--game', '1', '--only', 'item-keys,dock-places'], {}, { later: { from: 10, tasks: [{ name: 'electron.exe', path: dev }] } })
  assert.equal(code, 1)
  assert.ok(said.includes('THE RUN FAILED: A copy of today') && said.includes(dev))
  const r = results(root)
  assert.deepEqual(['guard-stops', 'item-keys', 'dock-places'].map(id => of(r, id, 1).result), ['PASS', 'PASS', 'NOT REACHED'])
  assert.deepEqual(alive(root), [])
})
linux('it never starts in a real folder, over the game, or with a bad word', async () => {
  const root = pc(), mine = path.join(root, 'real/roaming/woke-poe-trade')
  const none = async (args, more, why) => { const { code, said } = await play(root, args, {}, more); assert.equal(code, 2, said); assert.match(said, why); assert.deepEqual(starts(root), []) }
  await none([], { out: mine }, /Not started: .*real\/roaming/)
  await none([], { out: path.join(mine, 'test') }, /Not started/)
  await none([], { out: path.join(root, 'real') }, /Not started/)
  fs.symlinkSync(mine, path.join(root, 'link'))
  await none([], { out: path.join(root, 'link/test') }, /Not started/)
  await none([], { tasks: [{ name: 'explorer.exe' }, { name: 'PathOfExileSteam.exe', path: 'D:\\PoE\\PathOfExileSteam.exe' }] }, /Path of Exile is running \(D:\\PoE/)
  await none([], { tasks: [{ name: 'Woke PoE Trade.exe' }] }, /Today's app is running/)
  await none([], { tasks: [{ name: 'woke-app.exe' }] }, /native app is running/)
  await none(['--only', 'dock-mice'], {}, /no part "dock-mice"/)
  await none(['--failed'], {}, /no earlier run/)
  await none(['--fast'], {}, /What is --fast/)
  await none(['--repeat', '5'], {}, /--repeat goes with --only/)
  await none(['--only', 'dock-mouse', '--repeat', '0'], {}, /1 to 50/)
  assert.equal(badMoment([{ name: 'explorer.exe' }, { name: 'LogonUI.exe' }]), 'The screen is locked.')
})
linux("a part starts it as a player does by naming the run, and what goes wrong there ends all of it", { timeout: 120000 }, async () => {
  const parts = { FAKE_PARTS: fileURLToPath(new URL('fake/open.mjs', import.meta.url)), FAKE_DRIVE: fileURLToPath(new URL('fake/open-app.mjs', import.meta.url)) }
  const go = async (how, root = pc()) => { const r = await play(root, ['--game', '1'], { ...parts, FAKE_HOW: how }); return { ...r, root, results: results(root) } }
  const fine = await go('')
  assert.equal(fine.code, 0, fine.said)
  const s = starts(fine.root), untitled = s.filter(x => !x.args.includes('--title'))
  assert.equal(s.length, 7)
  assert.equal(untitled.length, 4)
  assert.ok(untitled.every(x => x.args.includes('--test') && x.title === 'Path of Exile' && !x.home.startsWith(x.kept) && [x.kept, x.home].every(f => f.startsWith(path.join(fine.root, 'out/data')))))
  assert.deepEqual(fs.readdirSync(path.join(fine.root, 'out/data')), [])
  assert.equal(of(fine.results, 'guard-stops', 1).checks.length, 7 * 3)
  for (const [how, why] of [['crash', /real folders changed during it/], ['alone', /without --test/]]) {
    const { code, said, results: r } = await go(how)
    assert.equal(code, 1, how)
    assert.match(r.stopped ?? '', why, said)
    assert.equal(of(r, 'after-it', 1).result, 'NOT REACHED', 'nothing is started after it')
  }
  // A build that doesn't know the word: none of those starts, and the rest goes on.
  const old = pc(), app = path.join(old, 'bin/woke-app'), text = fs.readFileSync(app, 'utf8')
  fs.unlinkSync(app); fs.writeFileSync(app, text.replace('[woke-home] --test', ''), { mode: 0o755 })
  const { code, said, results: r } = await go('', old)
  assert.equal(code, 1)
  assert.match(said, /This build lacks the text/)
  assert.deepEqual(['guard-stops', 'import-opens', 'desktop-opens', 'filter-in-game-opens', 'after-it'].map(id => of(r, id, 1).result), ['PASS', 'NOT REACHED', 'NOT REACHED', 'NOT REACHED', 'PASS'], said)
  assert.match(of(r, 'desktop-opens', 1).why, /this build lacks the text/)
  assert.equal(starts(old).length, 1)
})
test("today's app from its source is caught by where it runs, another program isn't", () => {
  const dev = 'E:\\Git\\woke\\woke-poe-trade-dev\\main\\node_modules\\electron\\dist\\electron.exe', other = 'C:\\Tools\\Notes\\electron.exe'
  const says = (t, own) => badMoment([{ name: 'explorer.exe', path: 'C:\\Windows\\explorer.exe', pid: 1 }, { pid: 9, parent: 1, ...t }], own)
  assert.ok(says({ name: 'electron.exe', path: dev }).includes(dev))
  assert.match(says({ name: 'electron.exe', path: other, cmd: `"${other}" E:\\Git\\woke\\woke-poe-trade-dev\\main` }), /from its source/)
  assert.equal(says({ name: 'electron.exe', path: other, cmd: `"${other}" --type=renderer` }), null)
  assert.match(says({ name: 'electron.exe', path: null, cmd: null }), /doesn't say from where \(number 9\)/)
  assert.match(says({ name: 'node.exe', path: 'C:\\node\\node.exe', cmd: 'node E:\\Git\\woke\\woke-poe-trade-dev\\node_modules\\electron\\cli.js .' }), /run by node/)
  assert.equal(says({ name: 'node.exe', path: 'C:\\node\\node.exe', cmd: 'node C:\\GitHub\\woke\\wt\\native-app\\spike\\native\\tools\\test\\run.mjs' }), null, 'this script itself')
  assert.equal(says({ name: 'node.exe', path: 'C:\\node\\node.exe', cmd: 'node C:\\Tools\\Notes\\node_modules\\electron\\cli.js' }), null)
  assert.match(says({ name: 'woke-app.exe', path: 'C:\\x\\woke-app.exe' }), /native app is running \(C:/)
  assert.equal(badMoment([{ name: 'node.exe', pid: 5, parent: 1 }, { name: 'guard.exe', pid: 6, parent: 5 }, { name: 'acts.exe', pid: 7, parent: 6 }, { name: 'woke-app.exe', pid: 8, parent: 7 }], 5), null, 'started by this run')
  assert.match(says({ name: 'Woke PoE Trade.exe', path: 'C:\\Apps\\Woke PoE Trade.exe' }), /Today's app is running \(C:/)
})
test('real sites only by name, never the game\'s or one with a sign-in, and only with --live', async () => {
  const good = ['poe.re', 'poe2.re', 'craniumviolence.github.io']
  assert.equal(hostRules([]), 'MAP * ~NOTFOUND , EXCLUDE 127.0.0.1')
  assert.equal(hostRules([...good, 'poe.re']), 'MAP * ~NOTFOUND , EXCLUDE 127.0.0.1, EXCLUDE poe.re, EXCLUDE poe2.re, EXCLUDE craniumviolence.github.io')
  for (const bad of ['*', '*.poe.re', 'poe.re/x', 'https://poe.re', 'poe.re:443', 'poe.re, EXCLUDE a.com', 'poe', 'Poe.re', '', null, '127.0.0.1', 'poe.re"']) assert.throws(() => sites([bad]), /plain host name/, String(bad))
  for (const bad of ['pathofexile.com', 'www.pathofexile.com', 'pathofexile2.com', 'poe.game.daum.net', 'poe.trade', 'accounts.google.com', 'store.steampowered.com', 'github.com', 'login.poe.re', 'discord.com', 'trade.example.com']) assert.throws(() => sites(['poe.re', bad]), /never reached/, bad)
  const { player } = await import('./player.mjs')
  const go = async (live, sites) => {
    const seen = [], part = (id, more) => ({ id, proves: {}, run: async (s, f) => { f.check('a', true); return true }, ...more })
    const { results: r } = await run({ areas: [{ name: 'x', games: [1], open: async ctx => { seen.push(ctx.sites); return { log: [], close: async () => null, picture: async () => false } }, parts: [part('real', { sites }), part('own')] }], games: [1], wanted: () => true, dir: path.join(folder(), 'r'), ctx: { live }, say: () => {} })
    return [r.map(r => r.result), seen]
  }
  assert.deepEqual(await go(false, good), [['NOT REACHED', 'PASS'], [[]]])
  assert.deepEqual(await go(true, good), [['PASS', 'PASS'], [good]])
  assert.deepEqual((await go(true, ['pathofexile.com']))[0], ['FAIL', 'PASS'])
  await assert.rejects(player({ live: false, game: 1 }, { run: 'tools', sites: good }), e => e.name === 'Error' && /only with --live/.test(e.message) && e.constructor.name === 'Shut')
  await assert.rejects(player({ live: true, game: 1 }, { run: 'tools', sites: ['www.pathofexile.com'] }), /never reached/)
})
test('the app only starts with a title, and in a folder of the run', () => {
  const home = path.join(folder(), 'data'), kept = path.join(home, 'a')
  fs.mkdirSync(path.join(kept, 'apt-data'), { recursive: true })
  const ask = (args, more = {}, run = 'game') => mayStart({ run, args, env: { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: kept, WOKE_NO_SEARCH: '1', ...more }, home })
  ask(['--log', '--title', 'Woke test 1'])
  for (const args of [['--log'], ['--title'], ['--title', '--log'], ['--log', '--test']]) assert.throws(() => ask(args), /without --title only import and desktop may start/, args.join(' '))
  assert.throws(() => ask(['--title', 'Path of Exile 2']), /real game/)
  for (const bad of [undefined, home, path.dirname(home), path.join(home, '../other'), 'data/a']) assert.throws(() => ask(['--title', 'x'], { WOKE_NATIVE_KEPT: bad }), /its folder/, String(bad))
  for (const bad of [undefined, 'data/a', path.dirname(home), path.join(home, 'missing')]) assert.throws(() => ask(['--title', 'x'], { WOKE_TEST_HOME: bad }), /WOKE_TEST_HOME/, String(bad))
  for (const run of ['import', 'filter-in-game', 'desktop']) assert.throws(() => ask(['--title', 'x', '--test'], {}, run), /checks of a whole run/)
})
test('a start that may search by itself needs --offline or saved answers, also with --live', () => {
  const root = folder(), home = path.join(root, 'data'), at = (...p) => path.join(home, ...p)
  for (const d of ['kept', 'web/http/www.pathofexile.com', 'bare/http', 'empty']) fs.mkdirSync(at(d), { recursive: true })
  fs.writeFileSync(at('file'), 'x')
  const ask = (env, ...args) => mayStart({ run: 'check', args: ['--log', '--title', 'Woke test 1', ...args], env: { WOKE_NATIVE_KEPT: at('kept'), WOKE_TEST_HOME: at('kept'), ...env }, home })
  ask({ WOKE_NO_SEARCH: '1' }); ask({ WOKE_SAVED_WEB: at('web') }); ask({}, '--offline')
  for (const none of [undefined, '']) assert.throws(() => ask({ WOKE_NO_SEARCH: none }), /no WOKE_NO_SEARCH.*it has neither.*real trade site/, String(none))
  for (const web of ['bare', 'empty', 'missing', 'file'].map(d => at(d))) assert.throws(() => ask({ WOKE_SAVED_WEB: web }), /may search by itself.*there are none in/, web)
  assert.throws(() => ask({ WOKE_SAVED_WEB: 'web' }), /there are none in web/)
  // What a page may reach with --live opens nothing for the app itself.
  assert.throws(() => ask({ WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: hostRules(['www.poewiki.net']) }), /may search by itself/)
})
test('of the real parts every start that may search by itself is on saved answers or offline', async () => {
  const native = fileURLToPath(new URL('../..', import.meta.url)), repo = path.join(native, '../..'), root = folder(), may = []
  let n = 0
  for (const area of AREAS.filter(a => a.page)) for (const game of area.games ?? [1, 2]) {
    let asked = null
    const ctx = {
      game, name: `a${++n}`, repo, native, live: true, sites: [], screen: { w: 2560, h: 1440, dpi: 96 }, opened: () => {}, tool: f => f, free: () => null, logged: () => {}, knows: true,
      folder: name => { const d = path.join(root, 'data', name); fs.mkdirSync(d, { recursive: true }); return d }, put: (user, fill = () => {}) => fill(),
      settings: (kept, no, change = () => {}) => {
        const c = JSON.parse(fs.readFileSync(path.join(native, `crates/settings/data/poe${no}.json`), 'utf8')).default
        c.woke = { ...c.woke, setupDone: true, poe2: c.woke?.poe2 ?? {} }
        change(c)
        fs.mkdirSync(path.join(kept, 'apt-data'), { recursive: true })
        fs.writeFileSync(path.join(kept, 'apt-data/config.json'), JSON.stringify(c))
      },
      start: s => { asked = s; throw new Error('looked at') }
    }
    await area.open(ctx, area.parts).catch(e => { if (!asked) throw new Error(`${area.name}, PoE ${game}: ${e.stack}`) })
    const env = { WOKE_NO_SEARCH: '1', ...asked.env, WOKE_NATIVE_KEPT: asked.kept, WOKE_TEST_HOME: asked.kept }
    if (env.WOKE_NO_SEARCH) continue
    may.push(area.name)
    mayStart({ run: 'check', args: asked.app.includes('--title') ? asked.app : [...asked.app, '--title', 'Woke test'], env, home: path.join(root, 'data') })
  }
  assert.ok(n > 0)
})
linux('a start as a player makes it needs every one of its conditions', () => {
  const root = pc(), home = path.join(root, 'data'), at = (...p) => path.join(home, ...p)
  const [kept, user, web] = [at('kept'), at('user'), at('web')]
  for (const d of [at('kept/user'), at('user/AppData/Roaming/woke-poe-trade'), at('user/kept'), at('web/http'), at('other')]) fs.mkdirSync(d, { recursive: true })
  fs.writeFileSync(at('user/AppData/Roaming/woke-poe-trade/config.json'), '{}')
  const made = new Set([kept, user].map(real)), put = look({ user })
  const all = { run: 'import', args: ['--log', '--test'], env: { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user, WOKE_SAVED_WEB: web, WOKE_NO_SEARCH: '1' }, home, open: { passed: 'abc', build: 'abc', knows: true, made, put, now: null } }
  const ask = (more = {}, open = {}, env = {}) => mayStart({ ...all, ...more, env: { ...all.env, ...env }, open: { ...all.open, ...open } })
  ask(); ask({ run: 'desktop' }); ask({ run: 'filter-in-game', args: ['--test', '--title', 'Woke filter 1'] })
  const no = (why, ...a) => assert.throws(() => ask(...a), why, String(why))
  no(/guard-stops hasn't passed/, {}, { passed: null })
  no(/guard-stops hasn't passed/, {}, { build: 'built again' })
  no(/lacks the text/, {}, { knows: false })
  no(/needs --test in its arguments/, { args: ['--log'] })
  no(/needs --test in its arguments/, { run: 'filter-in-game', args: ['--title', 'Woke filter 1'] })
  no(/"filter-in-game" needs --title/, { run: 'filter-in-game' })
  no(/isn't a folder this run made/, {}, { made: new Set([real(kept)]) })
  no(/isn't a folder this run made/, {}, { made: new Set([real(user)]) })
  no(/isn't a folder this run made/, {}, {}, { WOKE_TEST_HOME: at('other') })
  // Of the run by name, and somewhere else in truth.
  fs.symlinkSync(path.join(root, 'real'), at('linked'))
  no(/WOKE_TEST_HOME has to be/, {}, {}, { WOKE_TEST_HOME: at('linked/documents') })
  const both = new Set([...made, real(at('kept/user')), real(at('user/kept'))])
  no(/may not lie in each other/, {}, { made: both }, { WOKE_TEST_HOME: at('kept/user') })
  no(/may not lie in each other/, {}, { made: both }, { WOKE_NATIVE_KEPT: at('user/kept') })
  no(/may not lie in each other/, {}, { made: both }, { WOKE_NATIVE_KEPT: user })
  no(/in place of the internet/, {}, {}, { WOKE_SAVED_WEB: undefined })
  no(/in place of the internet/, {}, {}, { WOKE_SAVED_WEB: at('other') })
  no(/Path of Exile is running/, {}, { now: 'Path of Exile is running (x): close it first.' })
  no(/nothing says what was put/, {}, { put: undefined })
  fs.writeFileSync(at('user/AppData/Roaming/more.txt'), 'x')
  no(/isn't as the part left it: new: user\/AppData\/Roaming\/more\.txt/)
  fs.unlinkSync(at('user/AppData/Roaming/more.txt'))
  fs.symlinkSync(path.join(root, 'real/roaming/woke-poe-trade'), at('user/AppData/Roaming/awakened-poe-trade'))
  no(/has links that lead elsewhere: .*awakened/, {}, { put: look({ user }) })
})
linux('a program older than its code is not started', async () => {
  const root = pc(), exe = path.join(root, 'bin/woke-app'), at = (f, s) => fs.utimesSync(f, s, s)
  assert.equal(newerCode(exe), null, 'no list beside it: an installed app')
  const made = fs.statSync(exe).mtimeMs / 1000, files = ['a.rs', 'with a space.rs'].map(f => path.join(root, f))
  for (const f of files) { fs.writeFileSync(f, ''); at(f, made - 60) }
  fs.writeFileSync(exe + '.d', `${exe}: ${files.map(f => f.replaceAll(' ', '\\ ')).join(' ')}\n`)
  assert.deepEqual(newerCode(exe), [])
  at(files[1], made + 60)
  const { code, said } = await play(root, [])
  assert.equal(code, 2)
  assert.match(said, /Not started: the app is older than its code.*with a space\.rs/)
  assert.ok(!fs.existsSync(path.join(root, 'starts.txt')))
  at(files[1], made - 60)
  fs.rmSync(files[0])
  assert.deepEqual(newerCode(exe), [files[0]])
})
test('a tool may wait for two stand-ins, never for the game', () => {
  const home = path.join(folder(), 'data'), kept = path.join(home, 'a')
  fs.mkdirSync(kept, { recursive: true })
  const ask = title => mayStart({ run: 'tools', args: ['--title', title], env: { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: kept, WOKE_NO_SEARCH: '1' }, home })
  ask('Woke windows 1|Woke windows 2')
  assert.throws(() => ask('Woke windows 1|Path of Exile'), /real game/)
  assert.throws(() => ask('Woke windows 1|'), /titles is empty/)
  assert.deepEqual([cross([0, 0, 10, 10], [5, 5, 10, 10]), grown([5, 5, 10, 10], -2)], [[5, 5, 5, 5], [7, 7, 6, 6]])
})
test('each part has a name of its own and a time, and says what it shows', () => {
  const area = (name, ...ids) => ({ name, parts: ids.map(id => ({ id })) })
  assert.deepEqual(badNames(AREAS), [])
  assert.match(badNames([area('x', 'a'), area('y', 'b', 'a')]).join(), /two parts are called "a": one in the area x, one in y/)
  for (const p of AREAS.flatMap(a => a.parts)) assert.ok(p.id && p.proves.shows && p.limit > 0, p.id)
})
describe('the runner', { concurrency: 8 }, () => { for (const a of all) one(...a) })

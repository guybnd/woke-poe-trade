// The game log, in both apps on the same files: node log.mjs <today.js> <serve> <folder>
// Rotation, half lines, odd bytes, a big file, a missing file, and the clock.
import { execFileSync, spawn } from 'child_process'
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { Side, today as startToday, Tally, middle, sleep } from './sides.mjs'

const [todayJs, serve, outDir] = process.argv.slice(2)
const fixtures = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../../testing/fixtures/client-logs')
const FILES = {
  poe1: ['campaign-act1', 'lab-merciless', 'mapping-session', 'trade-hideout', 'version-lines'],
  poe2: ['poe2-lines', 'poe2-real-nights']
}
const FOLDER = { poe1: 'Path of Exile', poe2: 'Path of Exile 2' }
const win = process.platform === 'win32'
const tally = new Tally()
const speed = []
const root = path.resolve(outDir)
fs.rmSync(root, { recursive: true, force: true })

const stampTime = (l) => {
  const m = /^(\d{4})\/(\d\d)\/(\d\d) (\d\d):(\d\d):(\d\d) /.exec(l)
  return m && new Date(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], +m[6]).getTime()
}
const two = (n) => String(n).padStart(2, '0')
const stamp = (t) => { const d = new Date(t); return `${d.getFullYear()}/${two(d.getMonth() + 1)}/${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())} ` }

for (const game of ['poe1', 'poe2']) {
  console.log(`== ${game}`)
  const dir = path.join(root, game)
  const kept = path.join(dir, 'kept')
  fs.mkdirSync(path.join(kept, 'home'), { recursive: true })
  const sides = [startToday(todayJs), new Side('native', serve, [], { HOME: path.join(kept, 'home') })]
  const [today, native] = sides
  for (const s of sides) await s.start(kept, game)
  const both = async (fn) => await Promise.all(sides.map(fn))
  const forget = () => { for (const s of sides) s.take() }
  const follow = async (clientLog) => {
    forget()
    await both(async s => { s.send({ config: { clientLog } }) })
    await both(async s => { const end = Date.now() + 15000; while (!s.messages.some(m => m.name.endsWith('opened')) && Date.now() < end) await sleep(20) })
  }
  // The same question, one side at a time so the clock is fair.
  const ask = async (area, op, args, times = 1) => {
    const ms = [[], []]
    let got
    for (let i = 0; i < times; i++) {
      got = []
      for (const [k, s] of sides.entries()) { const r = await s.ask(op, args); got.push(r.payload); ms[k].push(r.ms) }
    }
    tally.same(`${game} ${area}`, `${op} ${JSON.stringify(args)}`, { ...got[0], id: 0 }, { ...got[1], id: 0 })
    if (times > 1) speed.push([game, area, middle(ms[0]), middle(ms[1])])
    return got[0].data
  }

  // Before any log is known.
  await ask('no log', 'game-log-tail', null)
  await ask('no log', 'game-log-range', { from: 0, to: 9e12 })

  const base = path.join(dir, FOLDER[game], 'logs')
  fs.mkdirSync(base, { recursive: true })
  const pool = []
  const odd = []
  for (const name of FILES[game]) {
    const text = fs.readFileSync(path.join(fixtures, `${name}.txt`), 'utf8')
    pool.push(...text.split(/\r?\n/).filter(l => stampTime(l)))
    odd.push([name, text], [`${name}-crlf`, text.replace(/\r?\n/g, '\r\n')])
  }
  const sample = pool.slice(0, 40)
  const chat = (l, said) => l.slice(0, 20) + '1 abc [INFO Client 1] ' + said
  // Real lines around odd ones: names in other alphabets, broken bytes, a BOM,
  // Unicode's own line ends, a cut-off end.
  odd.push(['names', Buffer.from([...sample, chat(sample[0], ': Érïk (Witch) is now level 5'), chat(sample[0], ': Стрелок has been slain.'), chat(sample[0], '#한국어: 안녕 👋'), ...sample].join('\n') + '\n')])
  odd.push(['bom', Buffer.from('\ufeff' + sample.join('\n') + '\n')])
  odd.push(['line-ends', Buffer.from([sample[0], `${sample[1]}\u2028${sample[2]}\r${sample[3]}`, '\r\r', '', sample[4]].join('\n') + '\n')])
  odd.push(['broken-bytes', Buffer.concat([Buffer.from(sample.slice(0, 5).join('\n') + '\n'), Buffer.from(sample[5].slice(0, 20)), Buffer.from([0xff, 0xfe, 0xe2, 0x80, 0x41, 0xf0, 0x9f, 0x0a]), Buffer.from([...sample, chat(sample[0], ': x')].join('\n')), Buffer.from([0xe2, 0x80])])])
  odd.push(['utf16', Buffer.from('\ufeff' + sample.join('\r\n') + '\r\n', 'utf16le')])
  odd.push(['no-end', sample.join('\n')], ['empty', ''], ['one-byte', 'x'], ['only-line-ends', '\n\r\n\n'])

  for (const [name, text] of odd) {
    const file = path.join(base, `${name}.txt`)
    fs.writeFileSync(file, text)
    await follow(file)
    const times = String(text).split(/\r?\n/).map(stampTime).filter(Boolean)
    const [a, z] = [Math.min(...times, 1e12), Math.max(...times, 1e12)]
    for (const args of [null, {}, { bytes: 1 }, { bytes: 1500 }, { bytes: 4096 }, { bytes: 1e9 }, { since: a }, { since: (a + z) / 2 }, { since: z }, { since: z + 1e6 }, { since: 0 }, { since: 'x' }, { bytes: 1024, since: (a + z) / 2 }]) await ask('read the end', 'game-log-tail', args)
    const cuts = [a - 1000, a, ...times.filter((_, i) => i % Math.ceil(times.length / 6) === 0), z, z + 1000]
    for (const sessions of [false, true]) for (const from of cuts) for (const to of [from, from + 60_000, from + 3_600_000, z]) await ask('read a time range', 'game-log-range', { from, to, sessions })
  }
  for (const args of [{}, null, { from: 'x', to: 1 }, { from: null, to: null }, { from: 5, to: 1 }]) await ask('read a time range', 'game-log-range', args)

  // Clocks going forward and back, on the PC's own zone.
  const year = []
  for (let t = Date.UTC(2025, 0, 1); t < Date.UTC(2026, 11, 31); t += 1_700_000) year.push(`${stamp(t)}1 abc [INFO Client 1] : Someone has been slain.`)
  // Times that a clock change skips, too.
  for (let m = 1; m <= 12; m++) for (let d = 1; d <= 28; d++) for (const at of ['00:30', '01:45', '02:10', '02:45', '03:15']) year.push(`2027/${two(m)}/${two(d)} ${at}:00 1 abc [INFO Client 1] : Someone has been slain.`)
  const clockFile = path.join(base, 'clock.txt')
  fs.writeFileSync(clockFile, year.join('\n') + '\n')
  await follow(clockFile)
  for (let i = 0; i < year.length; i += 211) { const t = stampTime(year[i]); await ask('clock changes', 'game-log-range', { from: t, to: t + 4 * 3_600_000 }) }
  for (let t = Date.UTC(2027, 0, 1); t < Date.UTC(2027, 11, 28); t += 3 * 86_400_000) await ask('clock changes', 'game-log-range', { from: t, to: t + 86_400_000 })

  // A big log: the game's own lines over and over with the clock moved on.
  const big = path.join(base, 'big.txt')
  const MB = Number(process.env.BIG_MB ?? 250)
  {
    const out = fs.openSync(big, 'w')
    const noise = Array.from({ length: 12 }, (_, i) => `1 abc [INFO Client 1] #Someone${i}: ${'selling things and buying others '.repeat(3)}`)
    let t = new Date(2026, 0, 1).getTime()
    for (let size = 0, i = 0; size < MB * 1048576;) {
      const part = []
      for (let k = 0; k < 2000; k++, i++) {
        part.push(stamp(t) + pool[i % pool.length].slice(20))
        for (const n of noise) { t += 1500; part.push(stamp(t) + n) }
      }
      const text = part.join('\r\n') + '\r\n'
      fs.writeSync(out, text)
      size += Buffer.byteLength(text)
    }
    fs.closeSync(out)
    await follow(big)
    const end = t
    const H = 3_600_000
    await ask('big log: the end', 'game-log-tail', {}, 15)
    await ask('big log: since an hour ago', 'game-log-tail', { since: end - H }, 15)
    await ask('big log: since three days ago', 'game-log-tail', { since: end - 72 * H }, 7)
    await ask('big log: a 10-minute run', 'game-log-range', { from: end - 40 * H, to: end - 40 * H + H / 6 }, 15)
    await ask('big log: a 6-hour session', 'game-log-range', { from: end - 40 * H, to: end - 34 * H, sessions: true }, 9)
    await ask('big log: a week', 'game-log-range', { from: end - 168 * H, to: end, sessions: true }, 5)
    await ask('big log: all of it', 'game-log-range', { from: 0, to: end, sessions: true }, 1)
  }

  // Following: each side has a folder of its own, so deleting and swapping is theirs alone.
  const own = sides.map(s => { const d = path.join(dir, `live-${s.name}`, FOLDER[game], 'logs'); fs.mkdirSync(d, { recursive: true }); return d })
  const at = (i, name = 'Client.txt') => path.join(own[i], name)
  const each = async (fn) => await both(async (s) => { const i = sides.indexOf(s); await fn(i) })
  // Windows refuses a name until everyone has let go of a deleted file.
  const again = async (fn) => { for (let n = 0; ; n++) { try { return fn() } catch (e) { if (n > 100) throw e; await sleep(100) } } }
  const step = async (what, fn) => {
    forget()
    await each(fn)
    await both(s => s.quiet())
    // Pieces depend on when each looked; the order and the lines don't.
    const seen = sides.map((s, i) => {
      const out = []
      for (const m of s.take()) {
        if (m.name.endsWith('::game-log')) out.push(...m.payload.lines)
        else out.push({ ...m, payload: { path: path.relative(own[i], m.payload.path) } })
      }
      return out
    })
    tally.same(`${game} follow`, what, ...seen)
    if (process.env.SHOW) console.log(what, JSON.stringify(seen[1]).slice(0, 200))
  }
  const configs = async (cfg) => { await both(async (s) => { s.send({ config: cfg(sides.indexOf(s)) }) }) }
  const add = (text) => (i) => { fs.appendFileSync(at(i), text) }
  // Today's app misses a change made before its first look, so it gets a second first.
  const settle = () => sleep(1500)

  await each(i => fs.writeFileSync(at(i), pool.slice(0, 200).join('\n') + '\n'))
  await step('opens at the end, old lines not sent', async i => { sides[i].send({ config: { clientLog: at(i) } }); await sleep(1500) })
  await step('each line of the game', add(sample.join('\r\n') + '\r\n'))
  await step('every line there is', add(pool.join('\n') + '\n'))
  await step('half a line waits', add(sample[0].slice(0, 30)))
  await step('and its other half', add(sample[0].slice(30) + '\r\n'))
  const emoji = Buffer.from(chat(sample[0], '#한국어: 안녕 👋') + '\n')
  await step('cut inside a letter', i => fs.appendFileSync(at(i), emoji.subarray(0, emoji.length - 3)))
  await step('and the rest of it', i => fs.appendFileSync(at(i), emoji.subarray(emoji.length - 3)))
  await step('broken bytes', i => fs.appendFileSync(at(i), Buffer.from([0x41, 0xff, 0xe2, 0x80, 0x0a, 0xf0, 0x9f, 0x0a])))
  await step('empty lines', add('\n\r\n  \n'))
  await step('a line longer than one read', add('y'.repeat(150_000) + 'z\nafter\n'))
  await step('a long half line', add('w'.repeat(70_000)))
  await step('and its end', add('end\n'))
  await step('a burst', add(Array.from({ length: 6000 }, (_, i) => `${sample[i % sample.length]} ${i}`).join('\n') + '\n'))
  await step('cleared, with less in it', i => fs.writeFileSync(at(i), 'fresh\n'))
  await step('and written on', add('more\n'))
  await step('cleared to nothing', i => fs.truncateSync(at(i), 0))
  await step('and written on again', add('again\n'))
  // The new one is there before the old one goes: Linux may give a file made
  // after it the same id, and both apps then read on from the old place.
  await step('deleted', i => { fs.writeFileSync(at(i, 'next'), 'new file\n'); fs.rmSync(at(i)) })
  await step('made again', async i => await again(() => fs.renameSync(at(i, 'next'), at(i))))
  await step('and written on after that', add('newer\n'))
  await step('swapped for a small file', async i => { fs.writeFileSync(at(i, 'swap'), 'swapped in, and long enough to pass the size it had\n'); await again(() => fs.renameSync(at(i), at(i, 'old1.txt'))); await again(() => fs.renameSync(at(i, 'swap'), at(i))) })
  await step('and written on after the swap', add('after swap\n'))
  await step('swapped for a big file', async i => { fs.writeFileSync(at(i, 'swap'), 'months of old lines\n'.repeat(100_000)); await again(() => fs.renameSync(at(i), at(i, 'old2.txt'))); await again(() => fs.renameSync(at(i, 'swap'), at(i))) })
  await step('and only what comes after', add('after big\n'))
  await step('stopped', async i => { sides[i].send({ config: { wokeGameLog: false } }); await sleep(300); add('while stopped\n')(i) })
  await step('started again', async i => { sides[i].send({ config: { clientLog: at(i) } }) })
  await settle()
  await step('and following', add('on again\n'))
  await step('the same settings sent twice', async i => { sides[i].send({ config: { clientLog: at(i) } }); await sleep(300); add('still on\n')(i) })
  await step('a log that is not there yet', async i => { sides[i].send({ config: { clientLog: at(i, 'later.txt') } }); await sleep(1500) })
  await step('appears with lines in it', i => fs.writeFileSync(at(i, 'later.txt'), 'old when found\n'))
  await step('and grows', i => fs.appendFileSync(at(i, 'later.txt'), 'first new\n'))
  await step('a folder of the other game', async i => {
    const other = path.join(dir, `live-${sides[i].name}`, FOLDER[game === 'poe1' ? 'poe2' : 'poe1'], 'logs')
    fs.mkdirSync(other, { recursive: true })
    fs.writeFileSync(path.join(other, 'Client.txt'), 'x\n')
    sides[i].send({ config: { clientLog: path.join(other, 'Client.txt') } })
    await sleep(1500)
    fs.appendFileSync(path.join(other, 'Client.txt'), 'not ours\n')
  })

  // Finding it by itself.
  const make = (p, text, when) => { fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, text); fs.utimesSync(p, when / 1000, when / 1000) }
  const T = Date.now() - 86_400_000
  let undo = []
  if (win && process.env.CI) {
    // A throwaway machine: installs of both games, as the installers note them.
    const reg = (key, value, data) => { execFileSync('reg', ['add', key, '/v', value, '/t', 'REG_SZ', '/d', data, '/f'], { stdio: 'ignore' }); undo.push(() => execFileSync('reg', ['delete', key, '/v', value, '/f'], { stdio: 'ignore' })) }
    const steam = path.join(dir, 'Steam')
    const lib = path.join(dir, 'Library two')
    fs.mkdirSync(path.join(steam, 'steamapps'), { recursive: true })
    fs.writeFileSync(path.join(steam, 'steamapps', 'libraryfolders.vdf'), `"libraryfolders"\n{\n\t"0"\n\t{\n\t\t"path"\t\t"${lib.replace(/\\/g, '\\\\')}"\n\t}\n}\n`)
    reg('HKCU\\Software\\Valve\\Steam', 'SteamPath', steam.replace(/\\/g, '/').toLowerCase())
    for (const g of ['poe1', 'poe2']) {
      reg(`HKCU\\Software\\GrindingGearGames\\${FOLDER[g]}`, 'InstallLocation', path.join(dir, 'GGG', FOLDER[g]) + '\\')
      make(path.join(dir, 'GGG', FOLDER[g], 'logs', 'Client.txt'), `${g} own\n`, T - 5000)
      make(path.join(steam, 'steamapps', 'common', FOLDER[g], 'logs', 'Client.txt'), `${g} steam\n`, T - 9000)
      make(path.join(lib, 'steamapps', 'common', FOLDER[g], 'logs', 'Client.txt'), `${g} library\n`, T - 1234.567)
      make(`C:\\Games\\${FOLDER[g]}\\logs\\Client.txt`, `${g} by hand\n`, T - 70_000)
      make(`D:\\${FOLDER[g]}\\logs\\Client.txt`, `${g} by hand\n`, T - 80_000)
    }
  } else if (!win) {
    for (const g of ['poe1', 'poe2']) {
      make(path.join(kept, `home/.wine/drive_c/Program Files (x86)/Grinding Gear Games/${FOLDER[g]}/logs/Client.txt`), `${g} wine\n`, T - 5000)
      make(path.join(kept, `home/.local/share/Steam/steamapps/common/${FOLDER[g]}/logs/Client.txt`), `${g} steam\n`, T - 1234.567)
    }
  }
  if (!win || process.env.CI) {
    const looks = async (area) => { for (const args of [null, { quick: true }, { game: 'poe1' }, { game: 'poe2' }, { game: 'poe2', quick: true }, { game: 'x' }]) await ask(area, 'setup-game-logs', args) }
    const auto = async (what) => {
      forget()
      await both(async s => { s.send({ config: { wokeGameLog: false } }); s.send({ config: { clientLog: '' } }) })
      await both(async s => { const end = Date.now() + 15000; while (!s.messages.length && Date.now() < end) await sleep(20) })
      await both(s => s.quiet(500))
      tally.same(`${game} finds the log`, what, today.take(), native.take())
    }
    await looks('finds the log')
    await ask('finds the log: every drive', 'setup-game-logs', null, 5)
    await ask('finds the log: quick', 'setup-game-logs', { quick: true }, 5)
    await auto('follows the newest one')
    if (win) {
      // A program with the game's name, running from a folder nobody listed.
      const run = (where) => {
        const exe = path.join(dir, where, 'PathOfExile_x64Steam.exe')
        fs.mkdirSync(path.join(dir, where, 'logs'), { recursive: true })
        fs.copyFileSync(process.execPath, exe)
        fs.writeFileSync(path.join(dir, where, 'logs', 'Client.txt'), 'running\n')
        const p = spawn(exe, ['-e', 'setTimeout(() => {}, 600000)'], { stdio: 'ignore' })
        return async () => { p.kill(); await new Promise(resolve => p.once('exit', resolve)) }
      }
      const other = run(`else\\${FOLDER[game === 'poe1' ? 'poe2' : 'poe1']}`)
      await sleep(1000)
      await looks('the other game running')
      const mine = run(`where\\${FOLDER[game]}`)
      await sleep(1000)
      await looks('the game running')
      await ask('finds the running game', 'setup-game-logs', null, 5)
      forget()
      await both(async s => { s.send({ gameStarted: true }) })
      await both(async s => { const end = Date.now() + 15000; while (!s.messages.length && Date.now() < end) await sleep(20) })
      tally.same(`${game} finds the log`, 'the game starts: its log takes over', today.take(), native.take())
      forget()
      await both(async s => { s.send({ gameStarted: true }) })
      await sleep(4000)
      tally.same(`${game} finds the log`, 'again changes nothing', today.take(), native.take())
      await auto('app started after the game')
      await mine(); await other()
      const own = run('My own folder')
      await sleep(1000)
      await looks('a folder of the player\'s own naming')
      await own()
    }
    for (const u of undo) u()
    if (win) for (const g of ['poe1', 'poe2']) { fs.rmSync(`C:\\Games\\${FOLDER[g]}`, { recursive: true, force: true }); fs.rmSync(`D:\\${FOLDER[g]}`, { recursive: true, force: true }) }
  }

  // From the game writing a line to the page's message, one side at a time.
  await configs(i => ({ clientLog: at(i) }))
  await settle()
  const late = []
  for (const [i, s] of sides.entries()) {
    const took = []
    for (let n = 0; n < 40; n++) {
      await sleep(130 + (n * 137) % 450)
      const from = performance.now()
      const got = new Promise(resolve => { s.on = () => resolve(performance.now()) })
      add(`timed ${n}\n`)(i)
      took.push(await got - from)
      s.on = null
    }
    late.push(took)
  }
  speed.push([game, 'a new line reaches the page', middle(late[0]), middle(late[1])], [game, 'a new line, the slowest of 40', Math.max(...late[0]), Math.max(...late[1])])

  // Work done while nothing happens, following the log.
  const cpu = (s) => {
    // Every thread's, in nanoseconds.
    if (!win) return fs.readdirSync(`/proc/${s.proc.pid}/task`).reduce((ms, t) => ms + Number(fs.readFileSync(`/proc/${s.proc.pid}/task/${t}/schedstat`, 'utf8').split(' ')[0]) / 1e6, 0)
    return Number(execFileSync('powershell', ['-NoProfile', '-Command', `(Get-Process -Id ${s.proc.pid}).TotalProcessorTime.TotalMilliseconds`], { encoding: 'utf8' }))
  }
  const was = sides.map(cpu)
  await sleep(20_000)
  speed.push([game, 'processor time in 20 s of quiet', ...sides.map((s, i) => cpu(s) - was[i])])
  for (const s of sides) await s.end()
  fs.rmSync(big)
}

console.log('\nms (middle of several)                      today    native')
for (const [game, what, a, b] of speed) console.log(`  ${game} ${what.padEnd(36)} ${a.toFixed(2).padStart(8)}  ${b.toFixed(2).padStart(8)}${b > a ? '  SLOWER' : ''}`)
tally.report()
process.exit(tally.bad ? 1 : 0)

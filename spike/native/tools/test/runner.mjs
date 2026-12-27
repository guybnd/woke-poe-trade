// Plays the parts of a test, one after the other, and writes down what came of each.
// Nothing about Windows or the app in here: see run.mjs, safe.mjs and parts/.
import fs from 'node:fs'
import path from 'node:path'
import { sites } from './safe.mjs'
import { sleep } from './session.mjs'

/** Thrown by a part that can't get to what it tests. */
export class NotReached extends Error {}
/** Thrown when nothing more may be played: something runs that must not be disturbed. */
export class Halt extends NotReached {}
/** Thrown when this build can't do a start: nothing is wrong with the others. */
export class Shut extends NotReached {}
export const WORDS = ['PASS', 'FAIL', 'REFUSED', 'UNPROVEN', 'NOT REACHED']
/** A whole run is over after this, both games together, whatever is played. The rest of the five minutes is for shutting the app. */
export const MOST = 285000
const CLEAN = /^keys=\[\] clipboard=(untouched|put back)$/
const key = (id, game) => `${id} poe${game}`

/**
 * One result of all tries of a part: it passes only if each did. All of them stay in `tries`,
 * and what they checked is beside each other with the number of its try.
 */
function together (r) {
  const all = r.tries, worst = ['REFUSED', 'FAIL', 'NOT REACHED', 'UNPROVEN', 'PASS'].find(w => all.some(t => t.result === w))
  const good = all.filter(t => t.result === 'PASS').length, first = all.findIndex(t => t.result === worst), each = f => all.flatMap((t, i) => f(t, i + 1))
  return Object.assign(r, {
    result: worst, why: `${good} of ${all.length} passed${worst === 'PASS' ? '' : `; try ${first + 1}: ${all[first].why}`}`, seconds: Math.round(all.reduce((n, t) => n + (t.seconds ?? 0), 0) * 10) / 10,
    checks: each((t, i) => t.checks.map(c => ({ ...c, name: `try ${i}: ${c.name}` }))), pictures: each(t => t.pictures ?? []), noPicture: each(t => t.noPicture ?? []), notes: each((t, i) => (t.notes ?? []).map(n => `try ${i}: ${n}`)),
    lines: all.find(t => t.result === 'FAIL')?.lines, log: all.map(t => t.log).filter(Boolean).join(', ') || null
  })
}

/** What took longest, the first the slowest: `dock-mouse poe1 6.4 s`. */
export const slowest = (all, many = 5) => all.filter(r => r.seconds && !r.from).toSorted((a, b) => b.seconds - a.seconds).slice(0, many).map(r => `${key(r.id, r.game)} ${r.seconds.toFixed(1)} s`).join(', ')

/** What one part finds out. The first failure takes a picture at once. */
class Finds {
  checks = []; why = null; pictures = []; notes = []
  constructor (shot) { this.shot = shot; this.shots = Promise.resolve() }
  check (name, ok, saw = '') {
    this.checks.push({ name, ok: !!ok, saw: String(saw) })
    if (!ok && this.pictures.length < 3) this.shots = this.shots.then(this.shot).then(p => { if (p) this.pictures.push(p) }, () => {})
    return !!ok
  }
  /** It ran, but this doesn't show that the thing works. */
  /** Goes into the summary, passed or not: a time to keep an eye on. */
  note (text) { this.notes.push(text) }
  unproven (why) { this.why = why }
  /** Nothing may be played after this. */
  stop (why) { this.end = why }
}

/**
 * @param {object} o
 * @param {Array<object>} o.areas  each `{ name, games, open(ctx, parts), parts: [{ id, games, limit, run(session, finds, ctx) }] }`.
 *   `open` gives a session with `close()`, `log` and `picture(file)`. A part's `run` answers `rested` (or true) if
 *   the next one can go on in the same session; anything else says why not.
 * @param {(part, game) => boolean} o.wanted
 * @param {{ id: string, passed: () => void }} [o.first]  the part that has to PASS before any other is played
 * @param {boolean} o.fresh    a start of its own for each part
 * @param {string} o.dir       where the results go
 * @param {(part, game) => number} [o.times]  how often it's played, each time with a start of its own; needs `fresh`
 * @param {(part, game) => object} [o.past]  its result in the last run, if that wasn't a pass; `same`: with this very build
 * @param {object} o.earlier   results of the last run, for the parts that aren't wanted now
 * @param {number} [o.since]  when the run began, by Date.now(); `most`: how many ms after that it ends, wherever it is
 * @param {() => string | null} o.trouble  asked after each session: why the whole run has to stop
 * @param {{ read: () => string, put: (was: string) => string }} [o.lights]  the keyboard's: "CapsLock=off NumLock=on ScrollLock=off".
 *   `put` answers why it couldn't. They're looked at after each part, and are as before the first one when the run ends.
 */
export async function play ({ areas, games, wanted, fresh, first: gate, dir, ctx, times = () => 1, past = () => null, earlier = [], since = Date.now(), most = MOST, trouble = () => null, lights = null, say = console.log, about = {} }) {
  fs.mkdirSync(dir, { recursive: true })
  ctx.results = dir
  const plan = []
  for (const game of games) for (const area of areas) for (const part of area.parts) {
    if ((part.games ?? area.games ?? [1, 2]).includes(game) && wanted(part, game)) for (let turn = 1; turn <= times(part, game); turn++) plan.push({ area, part, game, turn })
  }
  const results = new Map(earlier.filter(r => !plan.some(p => key(p.part.id, p.game) === key(r.id, r.game))).map(r => [key(r.id, r.game), { ...r, from: r.from ?? about.last }]))
  const unplayed = () => ({ result: 'NOT REACHED', why: 'the run was stopped before it', checks: [] })
  for (const p of plan) {
    if (p.turn > 1) continue
    const r = { id: p.part.id, game: p.game, area: p.area.name, proves: p.part.proves, ...unplayed() }, n = times(p.part, p.game), was = past(p.part, p.game)
    // What went wrong before is told beside what comes now.
    if (was) r.before = [...(was.before ?? []), { run: was.from ?? about.last, build: was.build, result: was.result, why: was.why }]
    if (n > 1) {
      // The same program again: a pass now doesn't undo a failure then.
      const old = was?.same ? (was.tries ?? []).filter(t => t.log !== undefined).map(t => ({ ...t, from: t.from ?? about.last })) : []
      r.old = old.length
      r.tries = [...old, ...Array.from({ length: n }, unplayed)]
      together(r)
    }
    results.set(key(p.part.id, p.game), r)
  }
  const { filters, ...said } = about
  const run = { ...said, started: new Date().toISOString(), ended: null, stopped: null, left: [] }
  const write = () => {
    const all = [...results.values()]
    for (const [name, text] of [['results.json', JSON.stringify({ ...run, results: all }, null, 1)], ['summary.md', summary(run, all)]]) {
      fs.writeFileSync(path.join(dir, `${name}.tmp`), text)
      fs.renameSync(path.join(dir, `${name}.tmp`), path.join(dir, name))
    }
  }
  write()

  let session = null, held = null, n = 0, bad = 0
  const lit = lights?.read(), changedLights = now => lit.split(' ').filter(w => !now?.split(' ').includes(w)).map(w => w.split('=')).map(([k, was]) => `${k} was ${was}`).join(', ')
  let lamps = lit
  const relight = (who = null, last = false) => {
    const now = lights?.read()
    if (now === lit) return lamps = lit
    if (now !== lamps) run.left.push(`${who ?? 'something'} changed the keyboard's lights: ${changedLights(now)}`)
    const why = lights.put(lit)
    lamps = lights.read()
    if (last && lamps !== lit) run.left.push(`the keyboard's lights are NOT as before the run: ${changedLights(lamps)}. Press it once by hand${why ? ` (${why})` : ''}`)
  }
  const shut = async () => {
    if (!session) return
    const [s, h] = [session, held]
    session = held = null
    const left = await s.close()
    if (left && !CLEAN.test(left)) run.left.push(`${h}: ${left}`)
    s.save?.(path.join(dir, 'logs', `${h}.txt`))
    s.after?.()
    relight(h)
    run.stopped ??= s.halt ?? trouble()
  }
  ctx.stop = async why => { run.stopped ??= why; await shut(); relight(null, true); run.ended = new Date().toISOString(); write() }

  const left = () => since + most - Date.now(), over5 = () => `it took longer than ${Math.round((most + 15000) / 60000)} minutes, so it ends here`
  let open = !gate
  for (const [at, { area, part, game, turn }] of plan.entries()) {
    if (!open && part.id !== gate.id) run.stopped ??= `${gate.id} comes first, and wasn't played. Nothing else is started.`
    if (left() <= 0) run.stopped ??= over5()
    if (run.stopped) break
    const own = `${area.name}-poe${game}`
    if (held && !held.startsWith(`${own}-`)) await shut()
    if (run.stopped) break
    const whole = results.get(key(part.id, game)), r = whole.tries ? whole.tries[whole.old + turn - 1] : whole, from = Date.now(), nth = whole.tries ? `-try-${whole.old + turn}` : ''
    r.why = null
    const finds = new Finds(async () => { const file = path.join(dir, 'pictures', `${part.id}-poe${game}${nth}-${finds.pictures.length + 1}.png`); fs.mkdirSync(path.dirname(file), { recursive: true }); return await session?.picture(file) ? path.relative(dir, file) : null })
    let first = 0, rested = null
    const limited = async (what, ms, f) => {
      let clock
      // The run's own end comes first when that is nearer: no fault of the part.
      const end = left(), late = new Promise((resolve, reject) => { clock = setTimeout(() => reject(end < ms ? new Halt(over5()) : new Error(`${what} took longer than ${Math.round(ms / 1000)} s`)), Math.max(0, Math.min(ms, end))) })
      try { return await Promise.race([f(), late]) } finally { clearTimeout(clock) }
    }
    try {
      if (bad >= 2 && held === null) throw new NotReached(`the last ${bad} starts of the app failed`)
      // A mistake in the part is one with and without --live.
      if (sites(part.sites ?? []).length && !ctx.live) throw new NotReached(`it needs ${part.sites.join(', ')}: only with --live`)
      if (!session) {
        held = `${own}-${++n}`
        const parts = fresh ? [part] : plan.slice(at).filter(p => p.area === area && p.game === game).map(p => p.part)
        try { session = await limited('starting the app', area.start ?? 120000, () => area.open({ ...ctx, game, name: held, sites: ctx.live ? parts.flatMap(p => p.sites ?? []) : [], opened: s => { session = s } }, parts)); bad = 0 } catch (e) { if (!(e instanceof Shut)) bad++; throw e }
      }
      first = session.log.length
      let over = false
      // Ends the app and starts it on the same folder: one part, two programs, one log.
      const again = async ({ crash = false, started = () => {}, ...more } = {}) => {
        const old = session
        if (!old?.redo) throw new Error("this area's app can't be started again on its folder")
        const quit = crash || !old.quit || await old.quit()
        const left = await old.close()
        if (left && !CLEAN.test(left)) run.left.push(`${held}: ${left}`)
        run.stopped ??= old.halt ?? trouble()
        const late = () => { if (over || run.stopped) throw new Halt(run.stopped ?? 'its time was over') }
        late()
        if (!quit) throw new Error("the app was told to quit, and didn't")
        return await old.redo(s => {
          s.log.unshift(...old.log, '## the app is started again')
          // Nobody else would shut one that came after the part's time.
          if (over || run.stopped) s.close()
          late()
          session = s
          started(s)
        }, more)
      }
      try { rested = await limited('it', part.limit ?? 60000, () => part.run(session, finds, { ...ctx, game, again })) } finally { over = true }
    } catch (e) {
      if (e instanceof Halt) run.stopped = e.message
      if (e instanceof NotReached) { r.result = 'NOT REACHED'; r.why = e.message } else finds.check(e.message, false)
    }
    await finds.shots
    r.checks = finds.checks
    r.pictures = finds.pictures
    // Whoever was to take one says why there's none.
    r.noPicture = (session?.log.slice(first) ?? []).flatMap(l => /no picture (.+)/.exec(l)?.[1] ?? [])
    // It fails nothing, but a game that tries only once would have pasted nothing there.
    r.notes = [...finds.notes, ...new Set((session?.log.slice(first) ?? []).flatMap(l => /the clipboard was busy \d+ ms, held by .+/.exec(l)?.[0] ?? []))]
    r.log = held ? `logs/${held}.txt` : null
    const wrong = finds.checks.filter(c => !c.ok)
    if (wrong.length) {
      r.result = 'FAIL'
      r.why = wrong.length === 1 ? wrong[0].name : `${wrong[0].name} (and ${wrong.length - 1} more)`
      r.lines = around(session?.log.slice(first) ?? [], wrong)
    } else if (r.why === null) {
      if (!finds.checks.length) [r.result, r.why] = ['FAIL', 'it ended without checking anything']
      else if (finds.why) [r.result, r.why] = ['UNPROVEN', finds.why]
      else r.result = 'PASS'
    }
    if (r.result === 'NOT REACHED' && session) r.lines = around(session.log.slice(first), [{ name: `NOT REACHED ${r.why}` }])
    if (finds.end) run.stopped = finds.end
    if (session?.halt) run.stopped ??= session.halt
    if (session?.refused) {
      [r.result, r.why] = ['REFUSED', `the app stopped itself: ${session.refused}`]
      run.stopped = `a mistake in this script, not in the app: it was started without folders of the test's own for ${key(part.id, game)}.`
    }
    if (gate?.id === part.id) if (r.result === 'PASS' && !run.stopped) { open = true; gate.passed() } else run.stopped ??= `${gate.id} didn't pass: ${r.why ?? r.result}. Nothing else is started.`
    r.seconds = Math.round((Date.now() - from) / 100) / 10
    r.fresh = rested === true || rested === 'rested' ? undefined : rested ?? undefined
    // By who left it, before the end of its program puts it right. Whatever the result: the next part starts anew.
    const now = lights?.read(), dark = lights && now !== lamps && now !== lit
    if (dark) lamps = now
    if (dark) run.left.push(`${key(part.id, game)}${nth.replaceAll('-', ' ')} changed the keyboard's lights: ${changedLights(now)}`)
    if (whole.tries) together(whole)
    say(`${r.result.padEnd(11)} ${`${key(part.id, game)}${nth.replaceAll('-', ' ')}`.padEnd(28)} ${r.seconds.toFixed(1).padStart(6)} s  ${finds.checks.length - wrong.length} of ${finds.checks.length} checks${r.why ? `. ${r.why}` : ''}${r.notes.length ? ` [${r.notes.join('; ')}]` : ''}`)
    if (r.result === 'FAIL' || !(rested === true || rested === 'rested') || fresh || dark || r.result === 'NOT REACHED') await shut()
    if (dark) relight()
    write()
  }
  await shut()
  relight(null, true)
  run.filters = filters?.()
  run.ended = new Date().toISOString()
  write()
  const all = [...results.values()]
  const count = w => all.filter(r => r.result === w).length
  if (run.stopped) say(`\n!!! THE RUN FAILED: ${run.stopped}\n`)
  const took = Math.round((Date.now() - since) / 1000)
  say(`${Math.floor(took / 60)} min ${took % 60} s in all. Slowest: ${slowest(all)}.`)
  if (run.filters) say(run.filters)
  for (const r of all) if (r.tries && !r.from) say(`${r.result.padEnd(11)} ${key(r.id, r.game).padEnd(28)} ${r.why}`)
  for (const l of run.left) say(`!!! left behind: ${l}`)
  say(`\n${WORDS.filter(count).map(w => `${count(w)} ${w}`).join(', ')}. Results: ${dir}`)
  return { run, results: all, fine: !run.stopped && !run.left.length && !all.some(r => ['FAIL', 'REFUSED', 'NOT REACHED'].includes(r.result)) }
}

/** The log lines before each failure, as it was written. */
function around (log, wrong) {
  const out = new Set()
  for (const w of wrong) {
    const i = log.findLastIndex(l => l.includes(w.name))
    for (let k = Math.max(0, (i < 0 ? log.length : i + 3) - 20); k < Math.min(log.length, i < 0 ? log.length : i + 3); k++) out.add(k)
  }
  return [...out].sort((a, b) => a - b).slice(-60).map(k => log[k].slice(0, 600))
}

export function summary (run, all) {
  const of = w => all.filter(r => r.result === w)
  const line = r => `| ${r.id} | PoE ${r.game} | ${r.result} | ${r.seconds ?? ''} | ${r.checks.filter(c => c.ok).length} of ${r.checks.length} | ${(r.why ?? '').replaceAll('|', '/').slice(0, 300)}${r.from ? ` (from ${r.from})` : ''}${(r.before ?? []).map(b => ` Before, in ${b.run}${b.build && b.build !== run.build ? ` with build ${b.build}` : ''}: ${b.result}, ${(b.why ?? '').replaceAll('|', '/').slice(0, 120)}.`).join('')} |`
  const out = [`# Test of the native app, ${run.started.slice(0, 16).replace('T', ' ')} UTC`, '']
  if (run.stopped) out.push(`**THE RUN FAILED: ${run.stopped}**`, '')
  if (!run.ended) out.push('**It was still going, or stopped half way.**', '')
  for (const l of run.left) out.push(`**Left behind: ${l}**`, '')
  out.push(`Build ${run.build ?? '?'}, screen ${run.screen ?? '?'}. ${WORDS.filter(w => of(w).length).map(w => `${of(w).length} ${w}`).join(', ')}.`, '')
  if (run.filters) out.push(run.filters, '')
  out.push(`Slowest: ${slowest(all)}.`, '')
  const done = all
  out.push('| Part | Game | Result | Seconds | Checks | Why |', '|---|---|---|---|---|---|', ...done.map(line), '')
  for (const r of of('FAIL')) {
    out.push(`## ${r.id}, PoE ${r.game}`, '', ...r.checks.filter(c => !c.ok).map(c => `- ${c.name}${c.saw ? `: ${c.saw.slice(0, 900)}` : ''}`), '')
    for (const p of r.pictures ?? []) out.push(`![](${p.replaceAll('\\', '/')})`, '')
    if (r.lines?.length) out.push('```', ...r.lines, '```', '')
  }
  // What it was doing when it gave up: the reason alone has often left the cause open.
  for (const r of of('NOT REACHED')) if (r.lines?.length && !r.from) out.push(`## ${r.id}, PoE ${r.game}: not reached`, '', '```', ...r.lines, '```', '')
  const missing = done.filter(r => !r.from && r.noPicture?.length)
  if (missing.length) out.push('## Pictures not taken', '', 'A picture holds only the stand-in game, so there is none while something else is in front or over it.', '', ...missing.flatMap(r => r.noPicture.map(p => `- ${r.id}, PoE ${r.game}: ${p}`)), '')
  const noted = done.filter(r => !r.from && r.notes?.length)
  if (noted.length) out.push('## Seen on the way', '', ...noted.flatMap(r => r.notes.map(n => `- ${r.id}, PoE ${r.game}: ${n}`)), '')
  const limits = done.filter((r, i) => r.proves?.not && done.findIndex(o => o.id === r.id) === i)
  if (limits.length) out.push("## What a PASS doesn't show", '', ...limits.map(r => `- ${r.id}: ${r.proves.not}`), '')
  return out.join('\n')
}

/** What a script of its own prints: `PASS what: saw`, one a line. */
export function checked (line, finds) {
  const m = /^(PASS|FAIL) (.*)$/.exec(line)
  if (!m) return
  const cut = m[2].indexOf(': ')
  // A colon in the name itself comes with a small letter after it: what was seen starts after the last such.
  finds.check(cut < 0 ? m[2] : m[2].slice(0, cut), m[1] === 'PASS', cut < 0 ? '' : m[2].slice(cut + 2))
}
export { sleep }

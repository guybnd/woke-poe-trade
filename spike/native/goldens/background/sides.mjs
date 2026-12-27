// Starts today's code and the native code side by side and speaks to both.
import { spawn } from 'child_process'
import { createHash } from 'crypto'
import fs from 'fs'
import { createRequire } from 'module'
import readline from 'readline'

export const sleep = (ms) => new Promise(resolve => setTimeout(resolve, ms))

// Today's code runs in the app's own Electron: its Node cuts lines, for one,
// where another version doesn't.
export function today (js, env = {}) {
  let electron
  try { electron = createRequire(new URL('../../../../main/package.json', import.meta.url))('electron') } catch {}
  if (!electron || !fs.existsSync(electron)) throw new Error("main's Electron isn't installed")
  return new Side('today', electron, [js], { ...env, ELECTRON_RUN_AS_NODE: '1' })
}

export class Side {
  constructor (name, cmd, args, env = {}) {
    this.name = name
    this.messages = []
    this.waiting = new Map()
    this.n = 0
    this.heard = 0
    this.proc = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'inherit'], env: { ...process.env, ...env } })
    this.proc.on('exit', (code) => { if (!this.over) { console.error(`${name} ended with ${code}`); process.exit(1) } })
    readline.createInterface({ input: this.proc.stdout, crlfDelay: Infinity }).on('line', (l) => this.hear(l))
  }

  hear (line) {
    const m = JSON.parse(line)
    this.heard = performance.now()
    if (m.name === 'MAIN->CLIENT::woke-response') {
      const done = this.waiting.get(m.payload.id)
      this.waiting.delete(m.payload.id)
      done(m)
    } else {
      this.messages.push(m)
      this.on?.(m)
    }
  }

  // Electron's readline would cut a message at these two.
  send (m) { this.proc.stdin.write(JSON.stringify(m).replace(/[\u2028\u2029]/g, (c) => `\\u${c.charCodeAt(0).toString(16)}`) + '\n') }
  async start (kept, game) {
    this.send({ start: { kept, game } })
    while (!this.messages.some(m => m.name === 'ready')) await sleep(5)
    this.messages = []
  }

  // { payload, ms }
  async ask (op, args) {
    const id = ++this.n
    const got = new Promise(resolve => this.waiting.set(id, resolve))
    this.send({ ask: { id, op, args } })
    return await got
  }

  async quiet (ms = 1200) {
    const from = performance.now()
    while (performance.now() - Math.max(from, this.heard) < ms) await sleep(Math.min(50, ms))
  }

  take () { const m = this.messages; this.messages = []; return m }
  async end () { this.over = true; this.proc.stdin.end(); await new Promise(resolve => this.proc.once('exit', resolve)) }
}

export class Tally {
  constructor () { this.rows = []; this.bad = 0; this.kinds = {} }
  // Both as JSON text: same values, same order.
  same (area, what, today, native) {
    // Half an emoji (a text cut in two) is no character to Rust: it keeps "\ufffd",
    // which looks the same on screen. See the README.
    const [a, b] = [today, native].map(v => JSON.stringify(v)?.replace(/\\+u(d[89a-f][0-9a-f]{2}|fffd)/gi, '\ufffd'))
    this.rows.push(area)
    // The same thing asked (in whatever scene) with the same answer is one kind of case.
    const game = area.split(' ')[0]
    const kinds = this.kinds[game] ??= { cases: 0, different: new Set(), asked: new Set() }
    kinds.cases++
    kinds.asked.add(what)
    kinds.different.add(createHash('sha1').update(`${what}\n${a}`).digest('base64'))
    if (a === b) return
    this.bad++
    let i = 0
    while (a?.[i] === b?.[i]) i++
    console.log(`DIFFERENT ${area}: ${what}\n  today  ...${a?.slice(Math.max(0, i - 80), i + 160)}\n  native ...${b?.slice(Math.max(0, i - 80), i + 160)}`)
  }

  report () {
    const by = {}
    for (const r of this.rows) by[r] = (by[r] ?? 0) + 1
    for (const [area, n] of Object.entries(by)) console.log(`  ${area}: ${n} cases`)
    for (const [game, k] of Object.entries(this.kinds)) console.log(`${game}: ${k.cases} cases, ${k.different.size} distinct (${k.asked.size} things asked)`)
    console.log(`${this.rows.length} cases, ${this.bad} differences`)
  }
}

export const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)]

// The two took turns: the middle of each, and from the quickest to the slowest.
export function clocks (speed) {
  console.log('\nms, asked in turns: middle (quickest to slowest)          today                      native')
  const said = (ms) => `${middle(ms).toFixed(2).padStart(8)} (${Math.min(...ms).toFixed(2)} to ${Math.max(...ms).toFixed(2)})`.padEnd(28)
  for (const [game, what, a, b] of speed) console.log(`  ${game} ${what.padEnd(42)} ${said(a)} ${said(b)}${middle(b) > middle(a) ? '  SLOWER' : ''}`)
}

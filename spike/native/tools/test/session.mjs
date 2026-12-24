// One program of a test, held by guard.exe: whatever it starts ends with it, and
// the clipboard and the keys are put right, also when this script is killed.
import fs from 'node:fs'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
import { STOPS } from './safe.mjs'

export const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))
/** What it answers, or undefined after `ms`. The clock isn't left running: the script would wait for it at its end. */
export const within = (what, ms) => { let clock; return Promise.race([what, new Promise(resolve => { clock = setTimeout(resolve, ms) })]).finally(() => clearTimeout(clock)) }

export class Session {
  /** @type {string[]} */ log = []
  /** The app's own guard stopped it: this script gave it a wrong folder. */ refused = null
  over = false; code = null; left = null
  /** Why nothing more may be started: the real game, or a process of the app that is no test. */ halt = null
  /** Told of each process of the app, whoever started it. */ onApp = null
  #hear = new Set()
  constructor (guard, program, args, env, folder) {
    this.from = Date.now()
    this.child = spawn(guard, [program, ...args], { env, cwd: folder, stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true })
    this.child.stdin.on('error', () => {})
    const line = l => {
      // What is on the clipboard may be the player's own: in the log it's as long as it was, no more.
      const kept = /^did clip (?!true$|false$)/.test(l) ? `did clip (${l.length - 9} characters)` : l
      this.log.push(`${((Date.now() - this.from) / 1000).toFixed(2).padStart(7)}  ${kept}`)
      if (l.startsWith('## left ')) this.left = l.slice(8)
      if (l.startsWith('## stopped: ')) this.halt ??= l.slice(12)
      if (l.startsWith('## app ')) this.onApp?.(l.slice(7))
      // It ends by itself with code 78, which only the program that started it sees: this line is the sign.
      // Ended here at once, a slow PC would lose the code.
      const no = l.indexOf(STOPS)
      if (no >= 0) { this.refused = l.slice(no); setTimeout(() => this.over || this.child.stdin.end(), 1500).unref(); setTimeout(() => this.over || this.child.kill('SIGKILL'), 5000).unref() }
      for (const f of [...this.#hear]) f(l)
    }
    const all = [this.child.stdout, this.child.stderr].map(s => { const r = createInterface({ input: s }); r.on('line', line); return new Promise(resolve => r.on('close', resolve)) })
    this.ended = new Promise(resolve => {
      const end = code => { if (!this.over) within(Promise.all(all), 1000).then(() => { this.over = true; this.code = code; for (const f of [...this.#hear]) f(null); resolve() }) }
      this.child.on('error', e => { line(`## failed: ${e.message}`); end(3) })
      this.child.on('exit', code => end(code ?? 1))
    })
  }
  /** At once, and nothing more is started. */
  end (why) { this.halt ??= why; this.child.kill('SIGKILL') }
  send (line) { if (!this.over) this.child.stdin.write(line + '\n') }
  /** Every line goes to `f`, and null at the end, until it answers other than undefined. */
  until (f) {
    return new Promise(resolve => {
      const one = l => { const r = f(l); if (r !== undefined) { this.#hear.delete(one); resolve(r) } }
      if (this.over) return one(null)
      this.#hear.add(one)
    })
  }
  async picture (file) {
    const none = why => { this.log.push(`no picture ${path.basename(file)}: ${why}`); return false }
    if (this.over) return none('the test program had ended')
    const taken = this.until(l => (l === null ? none('the test program ended') : l.startsWith('## no picture ') ? false : l === '## picture taken' ? true : undefined))
    this.send(`guard picture ${file}`)
    const got = await within(taken, 5000)
    return got === undefined ? none('no answer in 5 s') : got && fs.existsSync(file)
  }
  async close () {
    if (!this.over) {
      this.child.stdin.end()
      await within(this.ended, 12000)
      // Windows ends all it held when the guard goes.
      if (!this.over) { this.child.kill('SIGKILL'); await within(this.ended, 5000) }
    }
    return this.left
  }
  save (file) { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, this.log.join('\n') + '\n') }
}

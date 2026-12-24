// A made-up app for parts/import.mjs. What a start does with the old folder is the app's own code
// (crates/setup/examples/first_start.rs, built before); the overlay and the price check here are made up.
// `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'

const { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user, FAKE_HOW: how = '' } = process.env
export const STEP = path.join(process.env.CARGO_TARGET_DIR ?? path.join(path.dirname(fileURLToPath(import.meta.url)), '../../../target'), `debug/examples/first_start${process.platform === 'win32' ? '.exe' : ''}`)
const at = (...p) => path.join(kept, ...p), roaming = kept && path.join(user, 'AppData/Roaming'), old = kept && path.join(roaming, 'woke-poe-trade')
const read = f => { try { return JSON.parse(fs.readFileSync(f, 'utf8')) } catch { return null } }
const write = (f, v) => { fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, JSON.stringify(v)) }
const CONFIG = 'apt-data/config.json', CHECKS = 'woke-docs/price-log/checks.json'

/** One start. Answers its log and what the overlay has to say. */
async function begin () {
  const second = read(at('caught-up.json'))?.done === true
  if (how === 'keeps-half' && fs.existsSync(at('catch-up-copy'))) return { log: [], says: {} }
  const loot = g => at(`loot/poe${g}/settings.json`), mine = read(at('apt-data/woke-app.json'))?.game === 'poe2' ? 2 : 1, had = read(loot(mine))
  const p = spawn(STEP, [kept, roaming], { stdio: ['ignore', 'pipe', 'inherit'] }), lines = []
  // The guard went: Windows would end all of it at once.
  const parent = process.ppid, look = setInterval(() => { if (process.ppid !== parent) { p.kill('SIGKILL'); process.exit(1) } }, 2)
  createInterface({ input: p.stdout }).on('line', l => lines.push(l))
  await new Promise(resolve => p.on('close', resolve))
  clearInterval(look)
  const says = JSON.parse(lines.pop())
  let log = lines
  const config = f => { const c = read(at(CONFIG)); if (c) { f(c, t => c.widgets.find(w => w.wmType === t)); write(at(CONFIG), c) } }
  const searches = f => config((c, w) => { const s = w('woke-trade-searches'); if (s) for (const e of [s, s.poe2]) e.entries = f(e.entries) })
  // A start for PoE 2 puts its fields on top, as the page does.
  if (read(at('apt-data/woke-app.json'))?.game === 'poe2') config((c, w) => {
    const b = w('woke-pob-builds')
    if (!b?.byGame?.poe2 || b.fieldsGame === 'poe2') return
    const { buildsDir, pinned, myNotes } = b
    Object.assign(b, b.byGame.poe2, { fieldsGame: 'poe2', byGame: { poe1: { buildsDir, pinned, myNotes } } })
  })
  if (how === 'silent') { log = []; says.note = says.problem = null }
  if (how === 'touches' && fs.existsSync(old)) fs.utimesSync(path.join(old, 'woke-trades/Made up.json'), 1, 1)
  if (how === 'login') fs.appendFileSync(at('web/EBWebView/Local State'), ' ')
  if (how === 'login-goes') fs.rmSync(at('login.bin'))
  if (how === 'loses-native') searches(l => l.filter(e => !/native/.test(e.name)))
  if (how === 'no-newer') searches(l => l.filter(e => !/today/.test(e.name)))
  if (how === 'one-game') config((c, w) => { w('woke-pob-builds').byGame.poe2.pinned = ['two.xml'] })
  if (how === 'their-size') config(c => { c.fontSize = 18 })
  if (how === 'no-copy') for (const f of fs.readdirSync(kept)) if (f.startsWith('before-import-')) fs.rmSync(at(f), { recursive: true })
  if (how === 'adds-again' && second) searches(l => [...l, { ...l[0], id: 99 }])
  if (how === 'says-again' && second) says.note = 'Added 5 saved things from the app you had. 3 settings you have different here stayed.'
  if (how === 'loses-list') fs.rmSync(at('woke-death-recap'), { recursive: true, force: true })
  if (how === 'no-looks') fs.rmSync(at('apt-data/page-storage.json'), { force: true })
  if (how === 'one-site') fs.rmSync(at('poe2-re.json'), { force: true })
  if (how === 'keeps-filter') write(loot(mine), had)
  if (how === 'takes-changed') fs.copyFileSync(loot(mine), loot(3 - mine))
  if (how === 'filter-gone') for (const f of fs.readdirSync(kept)) if (f.startsWith('before-import-')) fs.rmSync(at(f, 'loot'), { recursive: true, force: true })
  if (how === 'writes-filter') fs.writeFileSync(path.join(user, 'Documents/My Games/Path of Exile/Filter of one.filter'), '# new')
  if (how === 'filter-again' && second) write(loot(mine), { ...had, again: 1 })
  if (how === 'takes-login') { fs.mkdirSync(at('Network'), { recursive: true }); fs.copyFileSync(path.join(old, 'Network/Cookies'), at('Network/Cookies')) }
  if (how === 'loses-check' && read(at(CHECKS))) write(at(CHECKS), read(at(CHECKS)).slice(0, 1))
  if (how === 'takes-old' && says.problem) { write(at('woke-trades/Made up.json'), []) }
  return { log, says }
}
// Before it's up, as the app does it.
let now = kept ? await begin() : null

export default ({ how, say, where }) => {
  let open = false, up = false, searched = false, chart = false, closed = false
  const start = () => { for (const l of now.log) say(l) }
  start()
  const draw = () => {
    const a = {}, w = {}, put = (n, y) => { a[n] = [500, y, 60, 20] }
    if (open) {
      put('all-tools', 100)
      if (now.says.note && !closed) { put('notice-joined', 200); put('joined-folder', 230); put('joined-dismiss', 260); w[now.says.note] = [500, 200, 60, 20] }
      if (now.says.problem) { put('notice-takeover', 300); put('takeover-again', 330); w[now.says.problem.partly ? "Some of your old settings didn't come over" : "Your old settings didn't come over"] = [500, 300, 60, 20] }
    }
    if (up) for (const [i, n] of ['name', 'filters', ...(searched ? ['listing-0', 'ninja-mark'] : ['search']), ...(chart ? ['price-chart'] : [])].entries()) put(n, 500 + i * 30)
    where(a, w)
  }
  const app = {
    front: true,
    overlay: true,
    heard (what, rest, at_) {
      if (what === 'key' && rest === 'Shift+Space') { open = !open; app.front = !open }
      if (what === 'key' && rest === 'Escape') up = chart = false
      if (what === 'key' && rest === 'Ctrl+D') {
        up = true
        searched = false
      }
      if (what === 'click' && at_('search')) {
        // A rare waits for it, and is only then written down.
        searched = true
        if (how !== 'no-list') write(at(CHECKS), [...(read(at(CHECKS)) ?? []), { ts: Date.now(), key: how === 'other-key' ? `k${Date.now()}` : 'made', label: 'Ring', fair: 10 }])
      }
      if (what === 'click') {
        if (at_('ninja-mark')) chart = true
        if (at_('joined-dismiss')) { closed = true; write(at('caught-up.json'), { ...read(at('caught-up.json')), closed: true }) }
        if (at_('takeover-again') && how !== 'dead-button') {
          write(at('takeover.json'), { ...read(at('takeover.json')), again: true })
          begin().then(n => { now = n; open = false; app.front = true; start(); draw(); say('ready') })
          return ''
        }
      }
      draw()
      return ''
    }
  }
  setTimeout(draw, 50)
  return app
}

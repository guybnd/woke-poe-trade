// A made-up app for parts/old-settings.mjs. What it does with the settings file is the app's own code
// (crates/setup/examples/old_settings.rs, built before); the overlay and the price check here are made up.
// `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'

const { WOKE_NATIVE_KEPT: kept, FAKE_HOW: how = '' } = process.env
export const STEP = path.join(process.env.CARGO_TARGET_DIR ?? path.join(path.dirname(fileURLToPath(import.meta.url)), '../../../target'), `debug/examples/old_settings${process.platform === 'win32' ? '.exe' : ''}`)
const GAMES = { 1: 'Path of Exile', 2: 'Path of Exile 2' }
const SAYS = {
  reset: 'Your settings file was damaged and there was no backup, so settings were reset. The old file is in the config folder.',
  restored: 'Your settings file was damaged, so settings came back from a backup. Recent changes may be missing.',
  newer: "These settings come from a newer version, so changes won't be kept. Update the app to use them.",
  'upgrade-failed': "Your settings couldn't be upgraded, so defaults are on for now and changes won't be kept. Your file is untouched."
}
const at = f => path.join(kept, 'apt-data', f), CONFIG = kept && at('config.json')
const like = begin => fs.readdirSync(path.join(kept, 'apt-data')).filter(f => f.startsWith(begin))

export default ({ game, say, where }) => {
  const waits = [], p = spawn(STEP, [kept, `poe${game}`], { stdio: ['pipe', 'pipe', 'inherit'] })
  const next = () => new Promise(resolve => waits.push(resolve))
  createInterface({ input: p.stdout }).on('line', l => waits.shift()?.(l))
  const tell = line => { const done = next(); p.stdin.write(line + '\n'); return done }
  let open = false, up = false, menu = false, notice = null
  const seen = how === 'copies-again' && fs.existsSync(at('seen'))
  const edit = f => { try { const c = JSON.parse(fs.readFileSync(CONFIG, 'utf8')); f(c); fs.writeFileSync(CONFIG, JSON.stringify(c)) } catch {} }
  const draw = () => {
    const a = {}, w = {}, put = (n, x, y) => { a[n] = [x, y, 60, 20] }
    if (open) { put('all-tools', 500, 100); if (notice) { put('notice-config', 500, 200); w[SAYS[notice]] = [500, 200, 60, 20] } }
    if (up) { put('name', 500, 500); put('filters', 500, 530); put('row-1', 500, 560); w['+50 to maximum Life'] = [510, 562, 40, 10] }
    if (menu) { put('menu', 700, 560); put('Never', 700, 600) }
    where(a, w)
  }
  /** After each save, what a wrong one would have done. */
  const spoil = () => {
    if (how === 'no-copy') for (const f of like('config.before-upgrade-')) fs.rmSync(at(f))
    if (how === 'loses') edit(c => { delete c.ofLater })
    if (how === 'loses-regex') edit(c => { c.widgets.find(w => w.wmType === 'woke-regex-library').entries.pop() })
    if (how === 'not-upgraded') edit(c => { c.woke.version = 3 })
    if (how === 'decks-off') edit(c => { c.woke.off.push('stacked-decks') })
    if (how === 'one-game') edit(c => { c.widgets = c.widgets.filter(w => w.wmType !== 'woke-runeshape-scan') })
    if (how === 'twice') edit(c => { c.widgets.push(c.widgets.find(w => w.wmType === 'woke-runeshape-scan')) })
    if (how === 'covers' && fs.existsSync(at('config.json.tmp'))) fs.copyFileSync(at('config.json.tmp'), CONFIG)
  }
  next().then(l => {
    notice = how === 'silent' ? null : JSON.parse(l)
    if (how === 'loses-broken') for (const f of like('config.broken-')) fs.rmSync(at(f))
    if (how === 'covers-unsure' && notice === 'upgrade-failed') fs.writeFileSync(CONFIG, '{}')
    if (seen) fs.writeFileSync(at('config.before-upgrade-1.json'), '{}')
    if (how === 'copies-again') fs.writeFileSync(at('seen'), '')
    draw()
  })
  say(`game: ${GAMES[game]}`)
  return {
    front: true,
    overlay: true,
    heard (what, rest, on) {
      if (what === 'leave') { this.front = false; return 'true' }
      if (what === 'enter') { this.front = true; say(`game: ${rest}`); tell(rest.endsWith('2') ? 'poe2' : 'poe1').then(() => { spoil(); say('ready') }); return 'true' }
      if (what === 'key') {
        if (rest === 'Shift+Space') { open = !open; this.front = !open }
        if (rest === 'Escape') { if (menu) menu = false; else up = false }
        if (rest === 'Ctrl+Alt+D') up = true
      }
      if (what === 'right' && on('row-1')) menu = true
      if (what === 'click' && on('Never')) { menu = false; if (how !== 'dead') tell('tick').then(spoil) }
      draw()
      return ''
    }
  }
}

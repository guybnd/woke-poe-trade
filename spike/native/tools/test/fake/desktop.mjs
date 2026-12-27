// A made-up app for the parts of parts/desktop.mjs that need no page. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user } = process.env
const at = (...p) => path.join(kept, ...p), read = f => { try { return JSON.parse(fs.readFileSync(f, 'utf8')) } catch { return null } }
const ORB = 'Woke Test Orb', GAMES = { 1: 'Path of Exile', 2: 'Path of Exile 2' }

export default ({ game, how, say, where }) => {
  let open = false, note = 0, warned = false, settings = '', item = '', up = false, version = read(at('used.json'))
  const clock = title => say(`by the clock: ${title}`)
  const notices = {}
  const draw = () => {
    const a = {}, w = {}, put = (n, y) => { a[n] = [500, y, 60, 20] }
    if (open) { put('all-tools', 100); Object.entries(notices).forEach(([n, l], i) => { const y = 200 + i * 90; put(n, y); if (l[1]) put(l[1], y + 30); put(l[2], y + 60); w[l[0]] = a[n] }) }
    if (up) for (const [i, n] of ['name', 'filters'].entries()) put(n, 500 + i * 30)
    where(a, w)
  }
  const ready = () => { say('ready'); note = Date.now(); setTimeout(() => { if (how !== 'stays') note = 0 }, 3000) }
  const begins = () => {
    if (version) say(`data: version ${version}`)
    const one = read(at('takeover.json'))
    if (one?.why && (!one.closed || how === 'comes-back')) notices['notice-takeover'] = ["Your old settings didn't come over", 'takeover-again', 'takeover-dismiss']
    const config = at('apt-data/config.json')
    if (!read(config)) {
      if (how !== 'no-word') notices['notice-config'] = ['Your settings file was damaged, so settings came back from a backup. Recent changes may be missing.', null, 'config-dismiss']
      fs.copyFileSync(at('apt-data/config.backup.json'), config)
    }
    if (read(at('broke.json'))) notices['notice-crash'] = ['The app closed unexpectedly last time', 'crash-report', 'crash-dismiss']
  }
  const starts = () => {
    say(`game: ${GAMES[game]}`)
    // Where the settings say it is, as the app: never looked for in Documents.
    const c = read(at('apt-data/config.json')), ini = how === 'other-file' ? path.join(user, 'none.ini') : game === 2 ? c.woke.poe2.gameConfig : c.gameConfig
    const text = how === 'reads-once' && settings ? settings : settings = fs.existsSync(ini) ? fs.readFileSync(ini, 'utf8') : ''
    if (/^fullscreen=true/m.test(text) && (/^borderless_windowed_fullscreen=false/m.test(text) || how === 'always-warns') && (!warned || how === 'warns-twice') && how !== 'no-warning') { warned = true; clock("The overlay can't show over this game") }
  }
  begins(); starts()
  setTimeout(draw, 50)
  // What was downloaded, a moment after the start.
  const sheet = read(at('live-data', game === 2 ? 'poe2' : 'en', 'sheet.json'))
  if (sheet && sheet.version !== version) setTimeout(() => {
    const text = fs.readFileSync(at('live-data', game === 2 ? 'poe2' : 'en', 'items.ndjson'), 'utf8')
    if (!text.trimEnd().endsWith('}') && how !== 'takes-damaged') return say('new data: the download is given up: items.ndjson is damaged or missing')
    if (how === 'never') return
    version = sheet.version
    if (how !== 'forgets') fs.writeFileSync(at('used.json'), String(version))
    say(`data: version ${version}`)
  }, 600)
  return {
    front: true,
    overlay: true,
    // The note is all there is to see.
    picture: () => (note && how !== 'no-note' ? [200, 170, 90] : [10, 10, 10]),
    heard (what, rest, on) {
      if (what === 'leave') { this.front = false; return 'true' }
      if (what === 'enter') { this.front = true; starts(); setTimeout(ready, 100); return 'true' }
      if (what === 'second') { if (how !== 'silent') clock('Woke PoE Trade is already running'); return how === 'both-run' ? 'still runs' : 'ended after 300 ms' }
      if (what === 'crash') {
        if (how === 'stays-down') return 'true'
        fs.mkdirSync(at('crash-reports'), { recursive: true })
        if (how !== 'no-report') fs.writeFileSync(at('crash-reports/a.json'), JSON.stringify({ id: 'a', kind: 'process-gone', game: how === 'other-game' ? 'poe2' : `poe${game}` }))
        fs.writeFileSync(at('broke.json'), '1')
        setTimeout(() => { if (how !== 'not-offered') begins(); draw(); ready() }, 100)
        return 'true'
      }
      if (what === 'item') item = fs.readFileSync(rest, 'utf8')
      if (what === 'key') {
        if (rest === 'Shift+Space') { open = !open; this.front = !open; if (!open && how === 'greets-again') note = Date.now() }
        if (rest === 'Escape') up = false
        if (rest === 'Ctrl+D') { if (item.includes(ORB) && (!version || how === 'not-known')) say('not priced: item.unknown'); else up = true }
      }
      if (what === 'click') for (const [n, l] of Object.entries(notices)) if (on(l[2])) { if (how !== 'dead') delete notices[n]; if (n === 'notice-takeover') fs.writeFileSync(at('takeover.json'), JSON.stringify({ ...read(at('takeover.json')), closed: true })) }
      draw()
      return ''
    }
  }
}

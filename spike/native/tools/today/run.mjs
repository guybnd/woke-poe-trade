// Runs today's released app through the same key presses as the native one, on
// a throwaway GitHub machine only: it writes that machine's own app folder.
import fs from 'node:fs'
import path from 'node:path'
import { spawn, spawnSync } from 'node:child_process'

if (!process.env.GITHUB_ACTIONS) throw new Error('Only on a GitHub machine: this would write over a real profile.')
const app = path.resolve(process.argv[2])
const dir = path.join(process.env.APPDATA, 'woke-poe-trade', 'apt-data')
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
const stop = () => { spawnSync('taskkill', ['/F', '/T', '/IM', path.basename(app)]); return wait(2500) }
const prefs = game => {
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'woke-app.json'), JSON.stringify({ wizardShown: true, autoUpdate: false, crashPrompt: false, game, gameChosen: true }))
}
// Nothing answers outside this machine, like the native app's --offline.
const OFFLINE = ['--no-updates', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE 127.0.0.1']

for (const [game, title, n] of [['poe2', 'Path of Exile 2', 2], ['poe1', 'Path of Exile', 1]]) {
  prefs(game)
  // A first start, online: it writes its settings and reads the leagues.
  const first = spawn(app, ['--no-updates'], { stdio: 'ignore' })
  await wait(40000)
  await stop()
  first.unref()
  const file = path.join(dir, 'config.json')
  if (!fs.existsSync(file)) { console.log(`${game}: no settings written; the folder has ${fs.readdirSync(dir).join(', ')}`); continue }
  const config = JSON.parse(fs.readFileSync(file, 'utf8'))
  console.log(`${game}: league ${config.leagueId}, poe2 ${JSON.stringify(config.woke?.poe2?.leagueId)}, leagues ${JSON.stringify(config.woke?.leagues?.list)} ${JSON.stringify(config.woke?.poe2?.leagues?.list)}`)
  const maps = config.widgets?.find(w => w.wmType === 'woke-map-mods')
  console.log(`${game}: tools off ${JSON.stringify(config.woke?.off)}, map mods ${maps ? JSON.stringify({ flags: maps.wmFlags, strip: maps.stripOnPriceCheck, profiles: maps.profiles?.length }) : 'not there'}`)
  // The league list can be refused to a GitHub machine: Standard is always there.
  config.woke ??= {}
  if (game === 'poe1' && !config.woke.leagues?.list?.length) { config.woke.leagues = { list: ['Standard'], known: ['Standard'] }; config.leagueId = 'Standard' }
  if (game === 'poe2' && !config.woke.poe2?.leagues?.list?.length) config.woke.poe2 = { ...config.woke.poe2, leagueId: 'Standard', leagues: { list: ['Standard'], known: ['Standard'] } }
  fs.writeFileSync(file, JSON.stringify(config))
  const press = (word, ms) => {
    const r = spawnSync('target/release/examples/press.exe', [title, `out/i${n}`, `out/shots-today${n}`, word, String(ms), '--', app, ...OFFLINE], { encoding: 'utf8', timeout: 240000 })
    for (const line of (r.stdout + r.stderr).split('\n')) if (line.trim() && !line.startsWith('  app:')) console.log(`today ${game}: ${line.trim()}`)
  }
  press('no such line', 25000)
  await stop()
  for (let i = 0; i < 3; i++) { press('launch', 60000); await stop() }
}

// Made-up players and what today's run-as-admin.ts shows, saves and starts.
import { EventEmitter } from 'events'
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'

const now = vi.hoisted(() => ({
  whoami: '', can: true, always: false, answer: { response: 1, checkboxChecked: false }, exit: 0 as number | 'error', did: [] as unknown[]
}))
vi.mock('electron', () => ({
  app: { quit: () => { now.did.push(['quit']) } },
  dialog: {
    showErrorBox: (title: string, words: string) => { now.did.push(['tell', title, words]) },
    showMessageBox: async (o: any) => {
      now.did.push(['ask', o.title, o.message, o.detail, ...o.buttons, o.checkboxLabel, o.checkboxChecked])
      return now.answer
    }
  }
}))
vi.mock('child_process', async (real) => ({
  ...(await real() as object),
  execFile: (_f: string, _a: string[], _o: unknown, done: (e: Error | null, out: string) => void) => { done(now.whoami === 'error' ? new Error('no') : null, now.whoami) },
  spawn: () => {
    now.did.push(['start'])
    const ps = new EventEmitter()
    const exit = now.exit
    setTimeout(() => { if (exit === 'error') ps.emit('error', new Error('no')); else ps.emit('exit', exit) }, 0)
    return ps
  }
}))
vi.mock('../../../../main/src/woke/app-prefs', () => ({
  appPrefs: () => ({ alwaysAdmin: now.always }),
  appPrefsRead: async () => {},
  canRestartApp: () => now.can,
  preparePlainQuit: () => {},
  setAppPrefs: (p: { alwaysAdmin: boolean }) => { now.always = p.alwaysAdmin; now.did.push(['always', p.alwaysAdmin]) }
}))

let seed = 9
// The products stay whole numbers: rounded ones come round again after a few hundred.
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const LEVELS = ['S-1-16-4096', 'S-1-16-8192', 'S-1-16-8448', 'S-1-16-12288', 'S-1-16-16384', 'S-1-16-122880']
const GROUPS = ['S-1-1-0', 'S-1-5-32-545', 'S-1-5-32-544', 'S-1-5-32-5440', 'S-1-5-114', 'S-1-5-11']

it('writes the admin golden', async () => {
  Object.defineProperty(process, 'platform', { value: 'win32' })
  const argv = [...process.argv]
  const lines: unknown[] = []
  for (let run = 0; run < 1500; run++) {
    vi.resetModules()
    const m = await import('../../../../main/src/woke/run-as-admin')
    // Most of them are the player it is for.
    const ids = rnd() < 0.6 ? ['S-1-1-0', 'S-1-5-32-544', 'S-1-16-8192'] : [...GROUPS.filter(() => rnd() < 0.5), ...(rnd() < 0.9 ? [one(LEVELS)] : [])]
    now.whoami = ids.map(id => `Some name  Group  ${id}  Mandatory group`).join('\r\n')
    now.can = rnd() < 0.85
    now.always = rnd() < 0.5
    const again = rnd() < 0.2
    const first = { ids, can: now.can, always: now.always, again, rights: m.readRights(now.whoami) }
    process.argv = again ? [...argv, '--woke-after-pid=12'] : argv
    const steps = []
    for (let n = 0; n < 6; n++) {
      now.answer = { response: rnd() < 0.75 ? 0 : 1, checkboxChecked: rnd() < 0.5 }
      now.exit = one([0, 2, 2, 3, 3, 'error'])
      now.did = []
      const offered = m.canOffer(m.knownRights())
      const what = n ? one(offered ? ['no access', 'picked'] : ['no access']) : 'start'
      let ends = null
      if (what === 'start') ends = await m.startElevatedIfChosen()
      if (what === 'no access') await m.showNeedsAdmin()
      if (what === 'picked') await m.restartAsAdmin()
      steps.push({ what, answer: { restart: now.answer.response === 0, always: now.answer.checkboxChecked }, exit: now.exit, ends, did: now.did })
    }
    lines.push({ ...first, steps })
  }
  process.argv = argv
  fs.writeFileSync(path.join(__dirname, 'admin.ndjson.gz'), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
})

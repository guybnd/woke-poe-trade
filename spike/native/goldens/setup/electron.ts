// Electron for today's side of the comparison: says what the app asks of the
// desktop, in the words crates/setup's Desk has for it.
import path from 'path'
import { EventEmitter } from 'events'

export const say = (name: string, payload: unknown) => { process.stdout.write(JSON.stringify({ name, payload: payload ?? null }) + '\n') }
export const fake = { packaged: false, restarts: false, answers: [] as Array<string | null> }
const at = (...p: string[]) => path.join(process.env.WOKE_FAKE_USER_DATA!, ...p)

export const app: any = Object.assign(new EventEmitter(), {
  getPath: (name: string) => name === 'userData' ? at() : name === 'documents' ? at('Documents') : at(name),
  getVersion: () => '0.0.0-test',
  getAppPath: () => at(),
  relaunch () { fake.restarts = true; say('desk', 'restart') },
  // A restart quits too: said once.
  quit () { if (!fake.restarts) say('quit', null) },
  setPath () {},
  getLoginItemSettings: () => ({ openAtLogin: false }),
  setLoginItemSettings () {}
})
// Object.assign would take its value once.
Object.defineProperty(app, 'isPackaged', { get: () => fake.packaged })

export const windows: BrowserWindow[] = []
export class BrowserWindow extends EventEmitter {
  webContents = Object.assign(new EventEmitter(), { setWindowOpenHandler () {} })
  gone = false
  constructor () { super(); windows.push(this); say('desk', 'open setup') }
  isDestroyed () { return this.gone }
  isMinimized () { return false }
  focus () { say('desk', 'focus setup') }
  setMenu () {}
  setIcon () {}
  show () {}
  loadURL () {}
  // The window says it has gone when the comparison asks for it.
  close () { say('desk', 'close setup') }
}

type Opts = Electron.OpenDialogOptions & Electron.SaveDialogOptions
function pick (what: string, opts: Opts) {
  const kind = opts.filters?.[0]
  say('desk', { pick: what, title: opts.title ?? null, start: opts.defaultPath ?? null, kinds: kind ? [kind.name, kind.extensions] : null })
  return fake.answers.shift() ?? null
}
export const dialog = {
  async showOpenDialog (...a: unknown[]) {
    const opts = a[a.length - 1] as Opts
    const p = pick(opts.properties?.includes('openDirectory') ? 'folder' : 'file', opts)
    return { canceled: p == null, filePaths: p == null ? [] : [p] }
  },
  async showSaveDialog (opts: Opts) {
    const p = pick('save', opts)
    return { canceled: p == null, filePath: p ?? '' }
  }
}
export const shell = { async openExternal () {}, async openPath () { return '' }, showItemInFolder () {} }
export const clipboard = { writeText () {}, readText: () => '' }
export const crashReporter = { start () {} }
export const nativeImage = { createFromPath: () => ({}) }
export default { app, BrowserWindow, dialog, shell, clipboard, crashReporter, nativeImage }

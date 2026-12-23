// App-level preferences the main process owns (the overlay owns config.json).
// Small and read once at start.
import { app } from 'electron'
import path from 'path'
import { readJsonStrictSync, writeAtomicSync } from './data-files'
import { relaunchArgs } from './update-install'
import { isGame, isGameChoice, type Game, type GameChoice } from './game'

export interface AppPrefs {
  // The setup window has been shown once (finished or closed).
  wizardShown: boolean
  // Download updates in the background and install them on quit.
  autoUpdate: boolean
  // Install a downloaded update while Path of Exile runs, once the overlay
  // has sat unused a few minutes (the overlay restarts; the game doesn't).
  // Off by default: without it, updates install on opening the app, when
  // the game is closed, or on quit.
  updateWhilePlaying: boolean
  // After a crash, offer to report it on the next launch.
  crashPrompt: boolean
  // Settings › Modules shows experimental rows (unlocked by clicking the
  // Economy heading 5 times).
  experimental: boolean
  // The player turned the stash reader on (personal/index.ts). Off by default.
  stashReader: boolean
  // PoE 2 stash sync (personal/poe2-stash-sync.ts), inside the stash reader. Off by default.
  poe2StashSync: boolean
  // Trade site categories PoE 2 stash sync leaves out (poe2-stash-sync.ts CATEGORIES).
  poe2StashExclude: string[]
  // The player changed poe2StashExclude. Until then it is the default (rare
  // and magic gear left out), so a new default reaches it; a non-empty list
  // in a file saved before this flag existed was a choice.
  poe2StashExcludeChosen: boolean
  // The Claude link (claude-link/index.ts) listens on 127.0.0.1. Off by default.
  claudeLink: boolean
  // Draw the overlay with the graphics card (needs a restart). Off by default
  // again since 22 Dec 2026: with the game holding the graphics card, every
  // GPU-drawn overlay frame waited ~31 ms to be shown (Guy's RTX 3090 at
  // 2560x1440: 28 fps drags); drawn without it, the same drag ran at the
  // monitor's 200 Hz for ~1 CPU core while moving, nothing when still. On
  // between 1.330.10 and then; some systems also turned the whole game screen
  // black with it (upstream issue #818). The tray icon's checkbox switches it.
  gpuDrawing: boolean
  // The player set gpuDrawing themselves. Older files saved every key, so a
  // saved value there (true or false) is an old default, not a choice, and
  // reads as the current one.
  gpuDrawingChosen: boolean
  // Start elevated (a UAC prompt each launch). Offered only when Path of Exile
  // runs as admin (run-as-admin.ts). Off by default.
  alwaysAdmin: boolean
  // Which game the overlay is for (game.ts): auto, PoE 1 or PoE 2. Read once
  // at start; a change restarts the app. Auto by default.
  game: GameChoice
  // The player picked game themselves. Files saved before auto was the
  // default hold the old default ('poe1'), not a choice, and read as auto;
  // a saved 'poe2' was always a pick.
  gameChosen: boolean
  // The game the last start picked, for auto when no game is running.
  lastGame: Game | null
}

type BoolKey = { [K in keyof AppPrefs]: AppPrefs[K] extends boolean ? K : never }[keyof AppPrefs]
const BOOL_KEYS = (): BoolKey[] => (Object.keys(DEFAULTS) as Array<keyof AppPrefs>).filter((k): k is BoolKey => typeof DEFAULTS[k] === 'boolean')

const DEFAULTS: AppPrefs = { wizardShown: false, autoUpdate: true, updateWhilePlaying: false, crashPrompt: true, experimental: false, stashReader: false, poe2StashSync: false, poe2StashExclude: ['nonunique'], poe2StashExcludeChosen: false, claudeLink: false, gpuDrawing: false, gpuDrawingChosen: false, alwaysAdmin: false, game: 'auto', gameChosen: false, lastGame: null }

const file = () => path.join(app.getPath('userData'), 'apt-data', 'woke-app.json')

let prefs: AppPrefs | null = null
// Changes made while the file couldn't be read. This run then plays on the
// defaults, which must never replace the player's choices: each change tries
// the file again, and they all go on top of it once it reads.
let unsaved: Array<Partial<AppPrefs>> | null = null
const listeners: Array<(p: AppPrefs) => void> = []

// Called after every change, wherever it came from (the tray's checkbox
// follows a change made in Settings).
export function onAppPrefsChange (fn: (p: AppPrefs) => void) { listeners.push(fn) }

// Throws when the file is there but can't be read, or is damaged and can't be
// moved aside.
function readPrefs (waits?: number[]): AppPrefs {
  const saved = readJsonStrictSync<Record<string, unknown> | null>(file(), null, waits)
  if (!saved) return { ...DEFAULTS }
  const prefs = { ...DEFAULTS }
  // Booleans only: a hand-edited "false" string would read as on.
  for (const key of BOOL_KEYS()) {
    if (typeof saved[key] === 'boolean') prefs[key] = saved[key] as boolean
  }
  if (isGameChoice(saved.game)) prefs.game = saved.game
  if (isGame(saved.lastGame)) prefs.lastGame = saved.lastGame
  if (Array.isArray(saved.poe2StashExclude)) prefs.poe2StashExclude = saved.poe2StashExclude.filter((x): x is string => typeof x === 'string')
  if (!prefs.gpuDrawingChosen) prefs.gpuDrawing = DEFAULTS.gpuDrawing
  if (!prefs.poe2StashExcludeChosen) {
    const beforeFlag = typeof saved.poe2StashExcludeChosen !== 'boolean'
    if (beforeFlag && prefs.poe2StashExclude.length) prefs.poe2StashExcludeChosen = true
    else prefs.poe2StashExclude = [...DEFAULTS.poe2StashExclude]
  }
  // PoE 2 was never the default, so a saved 'poe2' is a pick.
  if (prefs.game === 'poe2') prefs.gameChosen = true
  if (!prefs.gameChosen) prefs.game = DEFAULTS.game
  return prefs
}

export function appPrefs (): AppPrefs {
  if (!prefs) {
    try {
      prefs = readPrefs()
    } catch {
      prefs = { ...DEFAULTS }
      unsaved = []
    }
  }
  return prefs
}

function withPatch (from: AppPrefs, patch: Partial<AppPrefs>): AppPrefs {
  const next = { ...from }
  for (const key of BOOL_KEYS()) {
    if (typeof patch[key] === 'boolean') next[key] = patch[key] as boolean
  }
  if (isGameChoice(patch.game)) next.game = patch.game
  if (isGame(patch.lastGame)) next.lastGame = patch.lastGame
  if (Array.isArray(patch.poe2StashExclude)) {
    next.poe2StashExclude = patch.poe2StashExclude.filter((x): x is string => typeof x === 'string')
    next.poe2StashExcludeChosen = true
  }
  if (typeof patch.gpuDrawing === 'boolean') next.gpuDrawingChosen = true
  if (isGameChoice(patch.game)) next.gameChosen = true
  return next
}

// The file with the held back changes on top, once it reads.
function readAgain (): AppPrefs | null {
  if (!unsaved) return null
  try {
    const next = unsaved.reduce(withPatch, readPrefs([]))
    unsaved = null
    return next
  } catch {
    return null
  }
}

function apply (next: AppPrefs): AppPrefs {
  prefs = next
  for (const fn of listeners) fn(next)
  if (!unsaved) {
    try { writeAtomicSync(file(), JSON.stringify(next, null, 2)) } catch {}
  }
  return next
}

// Waits a little for a file that couldn't be read at start (~3 s at most).
export async function appPrefsRead (): Promise<void> {
  appPrefs()
  for (const wait of [100, 250, 500, 1000, 1000]) {
    if (!unsaved) return
    await new Promise(resolve => setTimeout(resolve, wait))
    const next = readAgain()
    if (next) apply(next)
  }
}

export function setAppPrefs (patch: Partial<AppPrefs>): AppPrefs {
  const next = withPatch(appPrefs(), patch)
  // The last game was picked without the player's choices: not one to keep.
  unsaved?.push({ ...patch, lastGame: undefined })
  return apply(readAgain() ?? next)
}

// The app can start itself again: not a dev build (its launcher restarts it)
// and not the portable exe (its wrapper deletes the unpacked app on exit).
export function canRestartApp () {
  return app.isPackaged && !process.env.PORTABLE_EXECUTABLE_DIR
}

// With an update downloaded, quitting runs the installer; relaunching on top
// would race it. The updater registers how to install and start again instead.
let installAndRestart: (() => boolean) | null = null
export function onRestartWithUpdate (fn: () => boolean) { installAndRestart = fn }

// Quitting for another copy to take over (run-as-admin.ts): a downloaded update
// must not install under it. The updater turns install-on-quit off.
let plainQuit: (() => void) | null = null
export function onPlainQuit (fn: () => void) { plainQuit = fn }
export function preparePlainQuit () { plainQuit?.() }

// extra: one-run flags for the next start only (setup's --setup).
export function restartApp (extra: string[] = []) {
  if (!canRestartApp()) return
  // A restart with its own flags skips installing a downloaded update, which
  // would start again without them (it installs on the next quit instead).
  if (!extra.length && installAndRestart?.()) return
  // Without a one-run flag (update-install.ts), or it would stick for good.
  const args = relaunchArgs(process.argv, false)
  app.relaunch({ args: [...args, ...extra] })
  app.quit()
}

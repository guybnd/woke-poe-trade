// Which game the overlay is for: Path of Exile 1 or 2 (WOKEPOET-730).
//
// Chosen once at start (the overlay attaches to one window title for good)
// from Settings › Install: PoE 1, PoE 2, or auto (the running game, else the
// last one played). In auto, a start that finds the other game running
// restarts the app for it. Everything that names a game folder, window or
// file asks here.
import { execFile } from 'child_process'
import path from 'path'

export type Game = 'poe1' | 'poe2'
export type GameChoice = 'auto' | Game

export const GAMES: Record<Game, {
  // Install folder, and the folder under Documents\My Games.
  folder: string
  // The game window's exact title (the overlay matches it as is).
  title: string
  // production_Config.ini's names, newest first.
  configFiles: string[]
  steamId: number
}> = {
  poe1: { folder: 'Path of Exile', title: 'Path of Exile', configFiles: ['production_Config.ini'], steamId: 238960 },
  poe2: { folder: 'Path of Exile 2', title: 'Path of Exile 2', configFiles: ['poe2_production_Config.ini', 'production_Config.ini'], steamId: 2694490 }
}

export const isGame = (v: unknown): v is Game => v === 'poe1' || v === 'poe2'
export const isGameChoice = (v: unknown): v is GameChoice => v === 'auto' || isGame(v)

let active: Game = 'poe1'
export const activeGame = (): Game => active
export const gameInfo = () => GAMES[active]
export function setActiveGame (game: Game) { active = game }

// The game a window title belongs to, if it is one.
export function gameOfTitle (title: string): Game | null {
  const t = title.trim()
  if (t === GAMES.poe2.title) return 'poe2'
  if (t === GAMES.poe1.title) return 'poe1'
  return null
}

// The game a file or folder path belongs to, by a "Path of Exile 2" or
// "Path of Exile" folder in it. null: a folder of the player's own naming.
export function gameOfPath (p: string): Game | null {
  const parts = p.split(/[\\/]/).map(part => part.toLowerCase())
  if (parts.includes(GAMES.poe2.folder.toLowerCase())) return 'poe2'
  if (parts.includes(GAMES.poe1.folder.toLowerCase())) return 'poe1'
  return null
}

// Plainly the other game's (a folder of the player's own naming isn't).
export function isOtherGamePath (p: string): boolean {
  const g = gameOfPath(p)
  return g != null && g !== active
}

// A path saved in config for the other game reads as "find it" here, so a
// Client.txt picked while playing PoE 1 isn't tailed while playing PoE 2.
export function pathForActiveGame (p: string | null | undefined): string {
  if (!p) return ''
  return isOtherGamePath(p) ? '' : p
}

// The overlay's window title. The PoE 1 default becomes PoE 2's; a title the
// player typed (a regional client) stays.
export function windowTitleFor (configured: string, game: Game = active): string {
  const t = configured.trim()
  if (!t || gameOfTitle(t)) return GAMES[game].title
  return t
}

// One line per PathOfExile* process: "<exe path>\t<window title>". Both games
// ship a PathOfExileSteam.exe, so the image name can't tell them apart. The
// exact window title decides first (a PoE 2 install under a folder named
// "Path of Exile" is still PoE 2); the exe's folder covers a game still
// loading, with no window yet.
export const PROCESS_LIST_COMMAND = 'Get-Process PathOfExile* -ErrorAction SilentlyContinue | ForEach-Object { [string]$_.Path + [char]9 + $_.MainWindowTitle }'

export function gamesInProcessList (out: string): Game[] {
  const found = new Set<Game>()
  for (const line of out.split(/\r?\n/)) {
    const tab = line.indexOf('\t')
    if (tab < 0) continue
    const game = gameOfTitle(line.slice(tab + 1)) ?? gameOfPath(line.slice(0, tab).trim())
    if (game) found.add(game)
  }
  return [...found]
}

// Games running now. Windows only; empty elsewhere or on error. Was
// `tasklist /V`, which reads every window's title and took minutes on some
// PCs, so auto never saw the game in time and stayed on the last one.
export function runningGames (timeoutMs = 10_000): Promise<Game[]> {
  if (process.platform !== 'win32') return Promise.resolve([])
  return new Promise((resolve) => {
    execFile('powershell', ['-NoProfile', '-NonInteractive', '-Command', PROCESS_LIST_COMMAND],
      { windowsHide: true, timeout: timeoutMs }, (err, stdout) => {
        resolve(err ? [] : gamesInProcessList(stdout))
      })
  })
}

// The same with each process's start time (ISO, UTC) after a second tab.
export const PROCESS_START_COMMAND = 'Get-Process PathOfExile* -ErrorAction SilentlyContinue | ForEach-Object { [string]$_.Path + [char]9 + $_.MainWindowTitle + [char]9 + $(if ($_.StartTime) { $_.StartTime.ToUniversalTime().ToString(\'o\') }) }'

// When the active game started. null: it isn't running. NaN: it is, but
// Windows won't say since when (a game run as admin).
export function gameStartIn (out: string, game: Game = active): number | null {
  for (const line of out.split(/\r?\n/)) {
    const [exe, title, at] = line.split('\t')
    if (at === undefined) continue
    if ((gameOfTitle(title) ?? gameOfPath(exe.trim())) === game) return Date.parse(at)
  }
  return null
}

// Rejects when the list can't be read.
export function activeGameStart (timeoutMs = 10_000): Promise<number | null> {
  if (process.platform !== 'win32') return Promise.resolve(null)
  return new Promise((resolve, reject) => {
    execFile('powershell', ['-NoProfile', '-NonInteractive', '-Command', PROCESS_START_COMMAND],
      { windowsHide: true, timeout: timeoutMs }, (err, stdout) => {
        if (err) reject(err)
        else resolve(gameStartIn(stdout))
      })
  })
}

// The game for this start. A fixed choice wins; auto takes the running game
// (the last one played when both or neither are running).
export function pickGame (choice: GameChoice, running: Game[], last: Game | null): Game {
  if (choice !== 'auto') return choice
  if (running.length === 1) return running[0]
  return last ?? 'poe1'
}

// Setup is done or closed: the game to start again for, if the app isn't on it.
// "finished" is the game Finish was pressed on; closed before that, a fixed
// choice counts and Automatic stays put.
export function gameAfterSetup (finished: Game | null, choice: GameChoice, now: Game = active): Game | null {
  const game = finished ?? (choice === 'auto' ? now : choice)
  return game === now ? null : game
}

// While the overlay's game isn't running, check now and then whether the
// other one is, and call onOther once if so (auto restarts the app for it).
// Never runs while attached: a game in front costs nothing. wanted() is read
// on every tick, so switching to or from auto needs no restart.
export function watchForOtherGame (opts: {
  wanted: () => boolean
  onAttach: (cb: () => void) => void
  onDetach: (cb: () => void) => void
  onOther: (game: Game) => void
  everyMs?: number
}) {
  let timer: ReturnType<typeof setInterval> | null = null
  let done = false
  const stop = () => { if (timer) clearInterval(timer); timer = null }
  const check = async () => {
    if (!opts.wanted()) return
    const running = await runningGames()
    const other = running.find(g => g !== active)
    if (other && !running.includes(active) && !done) {
      done = true
      stop()
      opts.onOther(other)
    }
  }
  const start = () => {
    if (timer || done) return
    timer = setInterval(() => { void check() }, opts.everyMs ?? 10_000)
  }
  opts.onAttach(stop)
  opts.onDetach(start)
  start()
}

// Where a running game keeps Client.txt, from one of its exe paths.
export function logOfExe (exe: string): string {
  return path.join(path.dirname(exe), 'logs', 'Client.txt')
}

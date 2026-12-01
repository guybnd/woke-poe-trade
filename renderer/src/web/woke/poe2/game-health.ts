// Toolkit health in PoE 2: says so on the dock's health icon when PoE 2's
// Client.txt (while a tool reads it) or its settings file isn't found, and
// clears it once they are. Its own chunk, loaded by game.ts in PoE 2 only.
import { AppConfig } from '@/web/Config'
import { hostRequest } from '../shared/host'
import { reportProblem } from '../dock/health'
import { gameFileProblems } from './game-files'
import type { GameFiles } from './game-files'
import { needsGameLog } from '../modules'

// The log watcher starts once the overlay sends its config: give it time.
const FIRST_LOOK_MS = 30_000
// While something is missing, look again (the game started, a path was set).
const AGAIN_MS = 60_000

let started = false
export function watchPoe2Files (): void {
  if (started) return
  started = true
  const look = async () => {
    let files: GameFiles
    try {
      files = await hostRequest('game-files', null, 5000)
    } catch {
      setTimeout(look, AGAIN_MS)
      return
    }
    const p = gameFileProblems(files, needsGameLog(AppConfig()))
    reportProblem('client-log', p.log)
    reportProblem('game-settings', p.config)
    if (p.log || p.config) setTimeout(look, AGAIN_MS)
  }
  setTimeout(look, FIRST_LOOK_MS)
}

import type { UpdateInfo } from '../../ipc/types'
import type { WokeRollbackState, WokeUpdateCheck } from '../../ipc/woke-ops'

// What the pages ask of an updater. The old app's own went with it; the page
// tests bring a stand-in (testing/fake-host/app.ts).
export interface AppUpdater {
  readonly info: UpdateInfo
  setAutoDownload: (on: boolean) => void
  refreshDownloaded: () => void
  checkNow: () => Promise<WokeUpdateCheck>
  rollbackState: () => Promise<WokeRollbackState>
  startRollback: () => WokeRollbackState
  cancelRollback: () => WokeRollbackState
  undoSkip: () => WokeRollbackState
}

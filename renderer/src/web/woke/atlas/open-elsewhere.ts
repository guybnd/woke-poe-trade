// The loadout's buttons into other tools (pick atlresults A): Net worth's past
// runs, the strategy's folder in the Regex library, and turning the Regex
// library on.
import type { WidgetManager } from '@/web/overlay/interfaces'
import { AppConfig, pushHostConfig, saveConfig } from '@/web/Config'
import { showWithOverlay } from '../dock/dock'
import { requestGoto } from '../tab-bar/goto'
import { ensureWokeConfig, isWidgetTypeOn, setModuleOn } from '../modules'
import { REGEX_LIBRARY_TYPE } from '../regex-library/widget'
import type { RegexLibraryWidget } from '../regex-library/widget'
import { gameList } from '../regex-library/game-list'
import { joinFolder } from '../regex-library/folder-names'

const NET_WORTH_TYPE = 'woke-net-worth'

export function netWorthOn (): boolean {
  return isWidgetTypeOn(AppConfig(), NET_WORTH_TYPE) && AppConfig().widgets.some(w => w.wmType === NET_WORTH_TYPE)
}

// Net worth on its Runs view, at the past runs (where "By strategy" groups
// runs by the name a strategy matches).
export function openNetWorthRuns (wm: WidgetManager): boolean {
  const w = AppConfig().widgets.find(w => w.wmType === NET_WORTH_TYPE)
  if (!w || !isWidgetTypeOn(AppConfig(), NET_WORTH_TYPE)) return false
  requestGoto(w.wmId, 'runs', 'past-runs')
  showWithOverlay(wm, w.wmId)
  wm.bringToTop(w.wmId)
  return true
}

// The folder and the folders above it, as the library's closed list names them.
export function folderAndParents (folder: string): string[] {
  const parts = joinFolder(folder).split('/').filter(Boolean)
  return parts.map((_, i) => parts.slice(0, i + 1).join('/'))
}

// The Regex library, with the strategy's folder unfolded.
export function openRegexFolder (wm: WidgetManager, folder: string): boolean {
  const config = AppConfig()
  const lib = config.widgets.find(w => w.wmType === REGEX_LIBRARY_TYPE) as RegexLibraryWidget | undefined
  if (!lib || !isWidgetTypeOn(config, REGEX_LIBRARY_TYPE)) return false
  const list = gameList(lib, undefined, config.widgets)
  const open = new Set(folderAndParents(folder))
  if (list.closedFolders?.some(f => open.has(joinFolder(f)))) list.closedFolders = list.closedFolders.filter(f => !open.has(joinFolder(f)))
  showWithOverlay(wm, lib.wmId)
  wm.bringToTop(lib.wmId)
  return true
}

// Switches the Regex library module on (as the dock's menu does), and back off for Undo.
export function setRegexLibraryOn (on: boolean): void {
  setModuleOn(ensureWokeConfig(AppConfig()), 'regex-library', on)
  saveConfig()
  pushHostConfig()
}

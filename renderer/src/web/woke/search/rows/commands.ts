// Ctrl+Space's "Do it now" rows: what a tool does on a hotkey, and the app's
// own (updates, UI size, report an issue, Discord).
import { isPoe2Data } from '@/assets/data'
import { AppConfig } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import type { WidgetManager } from '@/web/overlay/interfaces'
import type { Widget } from '@/web/overlay/widgets'
import { openDiscord, openReportDialog } from '../../app/report'
import { RUN_TIMER_TYPE, hotkeyTarget as timerTarget, parseHotkeyTarget } from '../../campaign/run-timer'
import { ESSENCE_SCAN_TYPE, essenceHotkeyTarget, essenceOnceTarget } from '../../essence-scan/widget'
import { LOOT_FILTER_TYPE, levelsOn, parseReloadHotkeyTarget, parseStrictnessTarget, reloadHotkeyTarget, strictnessHotkeyTarget } from '../../loot-filter/widget'
import { isWidgetTypeOn } from '../../modules'
import { RUNESHAPE_SCAN_TYPE, runeshapeHotkeyTarget } from '../../runeshape/widget'
import { runUpdateCheck } from '../../settings/update-check'
import { drawnNatively, filterKeyNatively, toolKeyNatively } from '../../shared/native'
import { toast } from '../../ui'
import { nudgeUiSize, uiSize } from '../../ui/ui-size'
import type { ActionEntry } from '../entries'
import type { SearchCommand, SearchProvider } from '../provider'
import { openSettings } from './settings'
import { namedRows } from './tools'

// The hotkeys of the windows both games' tools have.
export function windowCommands (widgets: readonly Widget[]): SearchCommand[] {
  const out: SearchCommand[] = []
  for (const w of widgets as Array<Widget & Record<string, unknown>>) {
    if (!isWidgetTypeOn(AppConfig(), w.wmType)) continue
    const add = (name: string, prop: string, target: string) => { out.push({ name, keys: (w[prop] as string | null | undefined) ?? null, target }) }
    if (w.wmType === LOOT_FILTER_TYPE && w.reloadViaChat) {
      add('Reload the saved loot filter in game', 'reloadHotkey', reloadHotkeyTarget(w.wmId))
    }
    if (w.wmType === LOOT_FILTER_TYPE && (drawnNatively('woke-loot-filter') || levelsOn(w as { ownBase?: boolean }))) {
      add('Make the loot filter stricter', 'stricterHotkey', strictnessHotkeyTarget(w.wmId, 'stricter'))
      add('Make the loot filter looser', 'looserHotkey', strictnessHotkeyTarget(w.wmId, 'looser'))
    } else if (w.wmType === RUNESHAPE_SCAN_TYPE && isPoe2Data()) {
      add('Expedition mode on or off', 'hotkey', runeshapeHotkeyTarget(w.wmId, 'scan'))
      add('Read the screen once: rune chart or island', 'scanHotkey', runeshapeHotkeyTarget(w.wmId, 'read'))
      add('Expedition Solver: new run', 'resetHotkey', runeshapeHotkeyTarget(w.wmId, 'reset'))
    } else if (w.wmType === ESSENCE_SCAN_TYPE && !isPoe2Data()) {
      add('Essence scan on or off', 'hotkey', essenceHotkeyTarget(w.wmId))
      add('Read every essence once', 'onceHotkey', essenceOnceTarget(w.wmId))
    } else if (w.wmType === RUN_TIMER_TYPE) {
      add('Pause or resume the run timer', 'hotkeyPause', timerTarget(w.wmId, 'pause'))
    }
  }
  return out
}

// `more`: the game's providers' own (provider.ts commands). `close`: back to
// the game. `hide`: the palette steps aside, the overlay stays open.
export function commandRows (wm: WidgetManager, more: () => SearchCommand[], close: () => void, hide: () => void): SearchProvider {
  const hotkeyRow = ({ name, keys, target }: SearchCommand): ActionEntry => ({
    kind: 'command',
    id: `c:${target}`,
    name,
    sub: 'Do it now',
    icon: 'fas fa-bolt',
    keys,
    about: `${name}, then back to the game.`,
    verb: 'Do it',
    action: () => {
      const filterKey = parseStrictnessTarget(target)?.dir ?? (parseReloadHotkeyTarget(target) != null ? 'reload' : null)
      const native = filterKey ? filterKeyNatively(filterKey) : parseHotkeyTarget(target) != null && toolKeyNatively(RUN_TIMER_TYPE, target)
      if (!native) Host.selfDispatch({ name: 'MAIN->CLIENT::widget-action', payload: { target } })
      close()
    }
  })
  // UI size, one step at a time. The palette stays open: it grows with the
  // rest, so the next step is one Enter away.
  const sizeRow = (dir: 'bigger' | 'smaller', steps: 1 | -1): ActionEntry => ({
    kind: 'command',
    id: `c:ui-size-${dir}`,
    name: `Make everything ${dir} (UI size)`,
    sub: `UI size ${uiSize.value}%`,
    icon: dir === 'bigger' ? 'fas fa-search-plus' : 'fas fa-search-minus',
    about: `UI size one step ${dir}: panels, the price check, pinned things, menus and tooltips. Fine-tune in Settings > Look & icon row.`,
    verb: 'Do it',
    action: () => {
      nudgeUiSize(steps)
      toast(`UI size ${uiSize.value}%`, { ms: 1800 })
    }
  })
  const all = (): ActionEntry[] => [
    ...windowCommands(wm.widgets.value).map(hotkeyRow),
    ...more().map(hotkeyRow),
    // The Install & updates page shows the answer on its row.
    {
      kind: 'command',
      id: 'c:check-updates',
      name: 'Check for updates',
      sub: `Version ${Host.version.value}`,
      icon: 'fas fa-download',
      about: 'Asks for a new version now and opens Settings > Install & updates with the answer.',
      verb: 'Check now',
      action: () => {
        runUpdateCheck().catch(() => {})
        openSettings(wm, 'install', 'Check for updates')
      }
    },
    sizeRow('bigger', 1),
    sizeRow('smaller', -1),
    {
      kind: 'command',
      id: 'c:report-issue',
      name: 'Report an issue',
      sub: 'Bug or idea, on GitHub',
      icon: 'fas fa-bug',
      aliases: ['report', 'bug', 'issue', 'feedback', 'github', 'idea'],
      about: 'Write up a bug or an idea. Opens a pre-filled GitHub issue in your browser; nothing is sent by itself.',
      verb: 'Open',
      action: () => { hide(); openReportDialog() }
    },
    {
      kind: 'command',
      id: 'c:discord',
      name: 'Join the Discord',
      sub: 'Questions and ideas, with other players',
      icon: 'fab fa-discord',
      aliases: ['discord', 'community', 'chat', 'help', 'support', 'server'],
      about: 'The Woke PoE Trade Discord server. Opens the invite in your browser.',
      verb: 'Open',
      action: () => { hide(); openDiscord() }
    }
  ]
  return { id: 'commands', rows: q => ({ rest: [{ label: 'Do it now', entries: namedRows(all(), q) }] }) }
}

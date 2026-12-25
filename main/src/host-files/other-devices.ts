// What a page on another device may ask for, with --listen: what the tools show
// and keep. The files, programs, sign-in and setup of this PC are for a page on
// this PC.
import type { IpcEvent, IpcEventPayload } from '../../../ipc/types'
import { mergeSettingsText } from '../../../ipc/merge-settings'

const OPS = new Set([
  'game', 'game-binds', 'game-files', 'game-filter', 'game-log-tail', 'game-log-range', 'hotkey-failures', 'personal-flag', 'draw-mode',
  'setup-prefs', 'config-fresh', 'perf-stats', 'ocr-check', 'live-data-cached', 'live-data-check', 'update-check', 'rollback-state',
  'crash-pending', 'renderer-error', 'ui-trace', 'lab-layout-image', 'unid-art-guess', 'area-mods-read',
  'pob-list', 'pob-read', 'pob-timeless',
  'sessions-list', 'sessions-save', 'sessions-save-many', 'sessions-delete',
  'stash-auth-status', 'stash-reader-status', 'stash-reader-read', 'stash-cache', 'stash-tab-list', 'character-sync', 'trade-history',
  'poe2-stash', 'poe2-stash-history', 'trade-allowance', 'poe2-sync-exclusions',
  'doc-get', 'doc-get-strict', 'doc-list', 'doc-exists', 'doc-put', 'doc-delete',
  'deck-sessions-list', 'deck-sessions-save', 'deck-sessions-delete', 'trades-list', 'trades-add', 'trades-delete',
  'offer-history-list', 'offer-history-add', 'offer-history-delete', 'death-recap-read', 'death-recap-write',
  'market-save', 'market-latest', 'market-at', 'market-series', 'market-daily-date', 'market-daily-item',
  'market-daily-prices', 'market-daily-all', 'market-import-status',
  'stash-tab-choice', 'stash-tab-set-save', 'stash-tab-set-delete',
  'essence-scan-once', 'essence-scan-start', 'essence-scan-stop', 'essence-scan-auto-start', 'essence-scan-auto-stop',
  'essence-scan-reread', 'essence-scan-status',
  'runeshape-scan-start', 'runeshape-scan-stop', 'runeshape-scan-status', 'runeshape-scan-reread', 'runeshape-scan-area',
  'runeshape-scan-cursor', 'runeshape-scan-tooltip',
  'tree-overlay-fit', 'tree-overlay-points', 'tree-overlay-stop', 'tree-overlay-tip',
  'atlas-overlay-fit', 'atlas-overlay-points', 'atlas-overlay-stop', 'atlas-shot-read', 'atlas-shot-points'
])
const EVENTS = new Set<IpcEvent['name']>([
  'CLIENT->MAIN::used-recently', 'CLIENT->MAIN::update-host-config', 'CLIENT->MAIN::save-config', 'CLIENT->MAIN::config-flushed',
  'CLIENT->MAIN::user-action', 'CLIENT->MAIN::woke-request'
])

export function mayAskFromAfar (op: unknown): boolean {
  return typeof op === 'string' && OPS.has(op)
}

// A file, a folder or a program. A tool's search text isn't.
function isPath (text: string): boolean {
  const t = text.trim()
  return /^[a-z]:[\\/]/i.test(t) || /^[\\/]{2}/.test(t) || /\.(exe|com|bat|cmd|ps1|vbs|lnk|scr|msi)$/i.test(t)
}
// Settings that hold one, whatever is written in them.
const PATH_KEYS = new Set(['clientLog', 'gameConfig', 'pobExe', 'buildsDir'])

// Every path in a value, with the setting it's for. The loot filter's folder is
// one, an atlas strategy's is only a heading.
function pathsIn (value: unknown, into = new Set<string>(), key = '', inFilter = false): Set<string> {
  if (typeof value === 'string') {
    if (value && (PATH_KEYS.has(key) || (inFilter && key === 'folder') || isPath(value))) into.add(`${key} ${value}`)
  } else if (Array.isArray(value)) {
    for (const v of value) pathsIn(v, into, key, inFilter)
  } else if (value && typeof value === 'object') {
    const filter = inFilter || (value as { wmType?: unknown }).wmType === 'woke-loot-filter'
    for (const [k, v] of Object.entries(value)) pathsIn(v, into, k, filter)
  }
  return into
}

// `value` gives a setting a file or program that it doesn't have now.
function namesNewPath (value: unknown, settings: unknown): boolean {
  const known = pathsIn(settings)
  return [...pathsIn(value)].some(p => !known.has(p))
}

const parsed = (text: unknown): unknown => { try { return JSON.parse(String(text)) } catch { return null } }

// 'path': it would have this PC use another file or program.
export function refusedFromAfar (event: IpcEvent, settings: string | null): 'not-here' | 'path' | null {
  if (!EVENTS.has(event.name)) return 'not-here'
  if (event.name === 'CLIENT->MAIN::woke-request') {
    const { op, args } = (event.payload ?? {}) as Partial<IpcEventPayload<'CLIENT->MAIN::woke-request'>>
    if (!mayAskFromAfar(op)) return 'not-here'
    // Only builds are read from a folder that the page names.
    const dir = op!.startsWith('pob-') ? (args as { dir?: unknown } | null)?.dir : undefined
    return dir && namesNewPath({ buildsDir: String(dir) }, parsed(settings)) ? 'path' : null
  }
  if (event.name === 'CLIENT->MAIN::user-action') {
    const action = event.payload?.action
    return action === 'quit' || action === 'update-and-restart' ? 'not-here' : null
  }
  if (event.name === 'CLIENT->MAIN::save-config') {
    const { contents, isTemporary, had, from } = (event.payload ?? {}) as Partial<IpcEventPayload<'CLIENT->MAIN::save-config'>>
    // A temporary save would send this PC's own saves elsewhere too.
    if (!Array.isArray((parsed(contents) as { widgets?: unknown } | null)?.widgets) || isTemporary) return 'not-here'
    // What would be saved (ConfigStore): a path that changed here since that
    // page last heard is still in its copy, and isn't its own change.
    const next = had != null && settings != null && had !== settings ? mergeSettingsText(from ?? had, contents!, settings) : contents
    return namesNewPath(parsed(next), parsed(settings)) ? 'path' : null
  }
  if (event.name === 'CLIENT->MAIN::update-host-config') return namesNewPath(event.payload, parsed(settings)) ? 'path' : null
  return null
}

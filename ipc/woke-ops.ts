// Every op on the CLIENT->MAIN::woke-request channel, with its arguments and
// what main answers. The renderer's hostRequest and main's handler table are
// both typed from this map, so a wrong op name or argument shape fails
// typecheck. Main still checks args at run time: they come over a socket.

// Records the overlay owns (sessions, trades, market snapshots, docs...):
// main stores and returns them as written, so their shape lives with the
// overlay code that reads them. Also used for large answers whose type lives
// with the code that builds it (PoB details, stash reader status).
export type Json = unknown

// An op that takes nothing. Callers pass null or {}.
export type NoArgs = null | undefined | Record<string, never>

import type { ClaudeLinkState, ClaudeSuggestion } from './claude-link'

interface Op<A, R> { args: A, result: R }

// Expedition Solver's scan area, as fractions of the game window.
export interface ScanArea { x: number, y: number, width: number, height: number }

type Ok = boolean
type ScanStatus = { running: boolean, paused?: boolean, rolling?: boolean, auto?: boolean }
type PobArgs = { dir?: string, relPath: string }
type FilterDir = { dir?: string }
type DocKey = { collection: string, key: string }
type League = { league: string }

export interface WokePersonalState {
  on: boolean
  // personal.flag: can't be turned off.
  forced: boolean
  unlocked: boolean
}

export interface WokeAuthStatus {
  signedIn: boolean
  account: string | null
}

export interface WokePathStat {
  exists: boolean
  isDir: boolean
  modified: number | null
}

// "Check for updates" (main/src/woke/update-check.ts). An installed build
// reports what electron-updater did; a portable or development build compares
// with GitHub's latest release and links to its page.
export type WokeUpdateCheck =
  // skipped: a newer version automatic updates skip (gone back from it).
  { kind: 'up-to-date', current: string, skipped?: string } |
  { kind: 'available', current: string, version: string, url: string } |
  { kind: 'downloading', current: string, version: string } |
  // blocked: waits while going back to the previous version.
  { kind: 'downloaded', current: string, version: string, whenClosed: boolean, blocked?: boolean } |
  { kind: 'error', current: string, message: string }

// Going back to the previous release (main/src/woke/rollback.ts).
export interface WokeRollbackState {
  // An installed build: the portable exe and dev builds can't go back.
  offered: boolean
  current: string
  // The release before this one, once the release list has loaded.
  previous: string | null
  phase: 'idle' | 'downloading' | 'ready' | 'installing' | 'failed'
  // The version being gone back to.
  target: string | null
  // Download progress, 0 to 1, when the size is known.
  progress: number | null
  error: string | null
  // Automatic updates skip this version and older.
  skip: string | null
}

export interface WokeIssueRequest {
  kind: 'bug' | 'idea'
  title: string
  text: string
  includeInfo: boolean
  includeLog: boolean
  // Modules on, league.
  info?: string[]
  // Account and character names to hide.
  names?: string[]
  open: boolean
}

export interface WokeIssue {
  url: string
  title: string
  body: string
  labels: string
  // The whole log, put on the clipboard when only its end fits in the link.
  clipboard: string | null
  logLines: number
  logLinesShown: number
}

export interface WokePendingCrash {
  id: string
  at: number
  title: string
  count: number
}

export interface WokeFoundLog {
  path: string
  source: 'running' | 'standalone' | 'steam' | 'folder'
  modified: number
  size: number
}

export interface WokeTimelessAsk {
  pobExe?: string
  jewels: Array<{ mods: string[], nodes: Array<{ id: number, kind: 'small' | 'notable' | 'key', name: string }> }>
}

// The trade site's allowance from its own reply headers (main/src/woke/
// trade-allowance.ts): op 'trade-allowance', woke-event topic 'trade-allowance'.
export interface WokeTradeAllowanceWindow {
  // The site's rule ("Ip", "Account").
  rule: string
  max: number
  // Seconds.
  period: number
  penalty: number
  // Used at the last reply; 0 once the window's period passed with no reply since.
  hits: number
  // hits / max.
  share: number
}
export interface WokeTradeAllowanceKind {
  // X-Rate-Limit-Policy, e.g. "trade-search-request-limit".
  policy: string | null
  // When the last reply came.
  readAt: number
  windows: WokeTradeAllowanceWindow[]
  // The window most used (the longest of equals); null: no windows.
  fullest: WokeTradeAllowanceWindow | null
  // A 429 or an active penalty: no calls until then.
  blockedUntil: number | null
}
// Calls this app made inside one window length, counted by who made them and,
// for the stash sync, by item type (its top trade category).
export interface WokeTradeCalls { searches: number, fetches: number }
export interface WokeTradeUsage {
  // Seconds: each window length the site announces (both kinds together).
  period: number
  // 'overlay': price checks and trade searches; 'stash-sync': PoE 2 stash sync.
  bySource: Record<'overlay' | 'stash-sync', WokeTradeCalls>
  // Stash sync calls by category ('all': its first search over everything;
  // 'other': items of a kind outside the trade site's categories).
  byCategory: Record<string, WokeTradeCalls>
  // By tool: price checks, the stash sync, anything else (Net worth's
  // Faustus read, Forbidden jewels, harvest swaps, the Claude link...).
  byTool: Record<'price-check' | 'stash-sync' | 'other', WokeTradeCalls>
  // By item type, most calls first: the stash sync's category key
  // ('gem', 'currency'...) or the price check's item type ("Rare belts").
  byType: Array<WokeTradeCalls & { tool: 'price-check' | 'stash-sync', key: string }>
}
export interface WokeTradeAllowance {
  at: number
  // Null until a reply of that kind came this run.
  search: WokeTradeAllowanceKind | null
  fetch: WokeTradeAllowanceKind | null
  // Our own calls over each current window, shortest first.
  usage: WokeTradeUsage[]
}

export interface WokeOps {
  // PoB builds
  'pob-list': Op<{ dir?: string }, { dir: string, builds: Json[] }>
  'pob-read': Op<PobArgs, Json>
  'pob-open': Op<PobArgs & { pobExe?: string }, void>
  'pob-show': Op<PobArgs, void>
  'pob-import': Op<{ dir?: string, input: string, name?: string }, { relPath: string }>
  'pob-rename': Op<PobArgs & { name: string }, { relPath: string }>
  'pob-move': Op<PobArgs & { folder: string }, { relPath: string }>
  'pob-move-folder': Op<{ dir?: string, from: string, to: string }, { to: string }>
  'pob-duplicate': Op<PobArgs, { relPath: string }>
  'pob-delete': Op<PobArgs, { xml: string }>
  'pob-restore': Op<PobArgs & { xml: string }, void>
  'pob-live-save': Op<{ dir?: string, name: string, xml: string }, { relPath: string }>
  'pob-timeless': Op<WokeTimelessAsk, Json>

  // Loot filter files and sounds
  'filter-list': Op<FilterDir, { dir: string, files: Json[] }>
  'filter-read': Op<FilterDir & { name: string, online?: boolean }, { text: string, mtime: number }>
  'filter-write': Op<FilterDir & { name: string, text: string }, { path: string, created: boolean }>
  'filter-folder': Op<FilterDir, void>
  'filter-sounds': Op<FilterDir, { files: Array<{ name: string, size: number }> }>
  'filter-sound-read': Op<FilterDir & { name: string }, { data: string, mime: string }>
  'filter-sound-install': Op<FilterDir & { name: string, data: string }, { written: boolean }>
  // The game's master x item filter volume (0-1), for previews.
  'filter-sound-gain': Op<NoArgs, { gain: number }>
  'game-filter': Op<NoArgs, { name: string | null, loaded: boolean | null }>

  // NeverSink filter downloads
  // NeverSink's PoE 2 filter (its own repo and cache)
  'ns2-latest': Op<NoArgs, { version: string, changes: string }>
  // spare: a failed download may answer with an older copy, and says so.
  'ns2-download': Op<{ style?: string, spare?: boolean }, { version: string, spare?: true }>
  'ns2-read': Op<{ version: string, style?: string, level: number }, { text: string }>
  'ns2-prune': Op<{ keep?: number }, void>

  // App and settings
  'perf-stats': Op<NoArgs, Json>
  'ocr-check': Op<NoArgs, { ok: boolean, message: string | null }>
  'hotkey-failures': Op<NoArgs, { failed: string[] }>
  'game-binds': Op<NoArgs, Json[]>
  // Which game this start is for (main/src/woke/game.ts), and the Settings choice.
  'game': Op<NoArgs, { game: 'poe1' | 'poe2', choice: 'auto' | 'poe1' | 'poe2' }>
  // The game's Client.txt and settings file in use now (null: not found), for toolkit health.
  'game-files': Op<NoArgs, { log: string | null, config: string | null }>
  'lab-layout-image': Op<{ url: string }, string | null>
  'path-stat': Op<{ path?: string | null }, WokePathStat>
  'browse-path': Op<{ kind?: 'file' | 'dir', title?: string, defaultPath?: string, extensions?: string[] }, string | null>
  // A small text file saved where the player picks, or read from one (share codes).
  'text-file-save': Op<{ name?: string, text?: string, title?: string, extensions?: string[] }, string | null>
  'text-file-open': Op<{ title?: string, extensions?: string[] }, { path: string, text: string } | null>
  'live-data-cached': Op<{ language: unknown, bundled: number, game?: unknown }, number | null>
  'live-data-check': Op<{ language: unknown, bundled: number, bundledShared?: unknown, bundledFiles?: unknown, game?: unknown }, number | null>
  'game-log-tail': Op<{ bytes?: number, since?: number } | NoArgs, { path: string | null, lines: string[] }>
  // Zone, level-up and death lines written between two times (ms). sessions:
  // also game start and AFK on/off lines.
  'game-log-range': Op<{ from: number, to: number, sessions?: boolean }, { path: string | null, lines: string[] }>
  'personal-flag': Op<NoArgs, WokePersonalState>
  'personal-set': Op<{ on: boolean }, WokePersonalState>
  'experimental-set': Op<{ unlocked: boolean }, WokePersonalState>

  // Setup window and crash reports
  // game: whose logs; this start's game when not given. quick: no drive sweep.
  'setup-game-logs': Op<{ game?: 'poe1' | 'poe2', quick?: boolean } | NoArgs, WokeFoundLog[]>
  'setup-browse-log': Op<NoArgs, string | null>
  'setup-prefs': Op<NoArgs, Json>
  // Whether this start draws with the graphics card (renderer ui/draw-mode.ts).
  'draw-mode': Op<NoArgs, { gpu: boolean }>
  'setup-prefs-set': Op<Record<string, unknown>, Json>
  'setup-open': Op<NoArgs, Ok>
  'app-restart': Op<NoArgs, Ok>
  'update-check': Op<NoArgs, WokeUpdateCheck>
  'rollback-state': Op<NoArgs, WokeRollbackState>
  'rollback-start': Op<NoArgs, WokeRollbackState>
  'rollback-cancel': Op<NoArgs, WokeRollbackState>
  'rollback-undo-skip': Op<NoArgs, WokeRollbackState>
  // game: the one setup was for; the app restarts when it runs for the other.
  'setup-finish': Op<{ game?: 'poe1' | 'poe2' } | NoArgs, Ok>
  // The settings file once the overlay has saved what it holds (setup window).
  'config-fresh': Op<{ waitMs?: number } | NoArgs, string | null>
  'crash-pending': Op<NoArgs, WokePendingCrash | null>
  'crash-dismiss': Op<NoArgs, Ok>
  'crash-report': Op<{ id?: string | null, context?: string, names?: string[] }, Ok>
  'crash-folder': Op<NoArgs, Ok>
  // "Report an issue": builds the GitHub link (open: false, for the preview) or opens it.
  'issue-report': Op<WokeIssueRequest, WokeIssue>
  'renderer-error': Op<{ text: string }, Ok>
  // A UI step worth reading back later (What's new Show me): one app log line.
  'ui-trace': Op<{ text: string }, Ok>

  // Screen readers
  'map-scan-start': Op<NoArgs, ScanStatus>
  'map-scan-stop': Op<NoArgs, ScanStatus>
  'map-scan-reread': Op<NoArgs, { ok: true }>
  'map-scan-status': Op<NoArgs, ScanStatus>
  'map-scan-auto-start': Op<NoArgs, ScanStatus>
  'map-scan-auto-stop': Op<NoArgs, ScanStatus>
  'map-scan-roll': Op<NoArgs, { running: boolean, rolling: boolean }>
  'essence-scan-start': Op<NoArgs, ScanStatus>
  'essence-scan-stop': Op<NoArgs, ScanStatus>
  'essence-scan-reread': Op<NoArgs, { ok: true }>
  'essence-scan-status': Op<NoArgs, ScanStatus>
  'essence-scan-auto-start': Op<NoArgs, ScanStatus>
  'essence-scan-auto-stop': Op<NoArgs, ScanStatus>
  'essence-scan-once': Op<NoArgs, { labels: Array<{ lines: string[], at: { x: number, y: number } }> }>
  // once: a one-off read, put away by any click in the game.
  'runeshape-scan-start': Op<{ once?: boolean } | NoArgs, ScanStatus>
  'runeshape-scan-stop': Op<NoArgs, ScanStatus>
  'runeshape-scan-reread': Op<NoArgs, { ok: true }>
  'runeshape-scan-status': Op<NoArgs, ScanStatus>
  'runeshape-scan-auto-start': Op<NoArgs, ScanStatus>
  'runeshape-scan-auto-stop': Op<NoArgs, ScanStatus>
  // Where the mouse is, as a fraction of the game window (marking a rune taken).
  'runeshape-scan-cursor': Op<NoArgs, { x: number, y: number } | null>
  // The text of the tooltip by the cursor (a socketed rune's), read once.
  'runeshape-scan-tooltip': Op<NoArgs, { lines: string[] }>
  // The scan area set by hand (fractions of the game window), or null for the
  // built-in place; answers with the built-in place for the window now.
  'runeshape-scan-area': Op<{ area: ScanArea | null }, { auto: ScanArea | null }>
  // Which unique an unidentified item is, from its art at the hotkey (main/src/woke/unid-art.ts).
  'unid-art-guess': Op<{ itemText: string, candidates: Array<{ name: string, icon: string }>, size?: { w: number, h: number } }, { ranked: Array<{ name: string, score: number }>, sure: boolean } | { ranked: null, reason: 'no-art' | 'icons' }>
  'area-mods-read': Op<{ delayMs?: number }, { lines: string[] | null, ocrMissing?: boolean }>
  'stash-read': Op<NoArgs, Json>
  'stash-watch-stop': Op<NoArgs, null>
  'tree-overlay-points': Op<{ x: number[], y: number[], r: number[] }, null>
  'tree-overlay-fit': Op<{ probes: number[][], extra?: number[][], fresh?: boolean }, Json>
  'tree-overlay-stop': Op<NoArgs, null>
  'tree-overlay-tip': Op<boolean, null>
  'atlas-overlay-points': Op<{ x: number[], y: number[], r: number[] }, null>
  'atlas-overlay-fit': Op<{ probes: number[][], extra?: number[][], fresh?: boolean }, Json>
  'atlas-overlay-stop': Op<NoArgs, null>
  // A screenshot (data: URL) read like the game's tree: lit = probes read lax
  // (node frames), extraLit = extra read strict (lines).
  'atlas-shot-points': Op<{ x: number[], y: number[], r: number[] }, null>
  'atlas-shot-read': Op<{ image: string, probes: number[][], extra: number[][] }, Json>

  // Stores of overlay records
  'doc-get': Op<DocKey, Json>
  // Null only when there's nothing to read (no file, or a broken one, moved
  // aside); throws when the file can't be read right now (locked).
  'doc-get-strict': Op<DocKey, Json>
  'doc-list': Op<{ collection: string }, Json[]>
  'doc-put': Op<DocKey & { value: Json }, Ok>
  'doc-delete': Op<DocKey, Ok>
  // True when the document's file is there, false when it isn't; throws when
  // that can't be told (a locked folder), so a caller never takes it as missing.
  'doc-exists': Op<DocKey, boolean>
  'death-recap-read': Op<NoArgs, { deaths: Json[], runs: Json[] }>
  'death-recap-write': Op<{ deaths: Json[], runs: Json[] }, Ok>
  // Main builds the daily rows from the snapshot when `daily` is left out.
  'market-save': Op<{ snapshot: Json, daily?: Json[] }, Ok>
  'market-latest': Op<League & { count: number }, Json[]>
  'market-at': Op<League & { ts: number }, Json>
  // One category's prices at snapshots spread over the last `span` ms
  // (main/src/woke/market-series.ts); `names` keeps only those items.
  'market-series': Op<League & { type: string, span: number, names?: string[], points?: number }, { times: number[], rows: Record<string, Array<number | null>> }>
  'market-daily-date': Op<League & { date: string }, Json[]>
  'market-daily-item': Op<League & { type: string, name: string, variant?: string }, Json[]>
  'market-daily-all': Op<League, Json[]>
  // The saved daily chaos price of the named items on the `days` UTC days
  // before `before` (YYYY-MM-DD), oldest first; rows keyed type\u0000name\u0000variant.
  'market-daily-prices': Op<League & { names: string[], days: number, before: string }, { dates: string[], rows: Record<string, Array<number | null>> }>
  'market-import-status': Op<NoArgs, { imported: boolean }>
  'market-import': Op<{ snapshots?: Json[], daily?: Json[] }, Ok>
  'market-import-done': Op<NoArgs, Ok>
  'sessions-list': Op<NoArgs, Json[]>
  'sessions-save': Op<{ session: Json }, Json>
  'sessions-save-many': Op<{ sessions: Json[] }, Json>
  'sessions-delete': Op<{ id: string }, Json>
  'sessions-export': Op<{ rows: Array<Record<string, unknown>> }, string>
  'deck-sessions-list': Op<NoArgs, Json[]>
  'deck-sessions-save': Op<{ session: Json }, Json>
  'deck-sessions-delete': Op<{ id: string }, Json>
  'trades-list': Op<NoArgs, Json[]>
  'trades-add': Op<{ trade: Json }, Ok>
  'trades-delete': Op<{ id: string, league: string }, Ok>
  'offer-history-list': Op<NoArgs, Json[]>
  'offer-history-add': Op<{ offer: Json }, Ok>
  'offer-history-delete': Op<{ id: string }, Ok>

  // Stash reader (only registered while it's on)
  'stash-auth-status': Op<{ verify?: boolean }, WokeAuthStatus>
  'stash-sign-in': Op<NoArgs, WokeAuthStatus>
  'stash-sign-out': Op<NoArgs, WokeAuthStatus>
  'stash-reader-config': Op<{ league: string | null, accountName?: string }, Json>
  'stash-reader-status': Op<NoArgs, Json>
  'stash-reader-read': Op<NoArgs, Json>
  'stash-cache': Op<{ league?: string }, Json>
  'stash-tab-list': Op<NoArgs, Json>
  'stash-tab-choice': Op<{ league: string, template: string, ids: string[], set?: string }, Json>
  // restoreAt: Undo of a delete puts the set back at that index and keeps the choice.
  'stash-tab-set-save': Op<{ league: string | undefined, name: string, ids: string[], restoreAt?: number }, Json>
  'stash-tab-set-delete': Op<{ league: string | undefined, name: string }, Json>
  'worn-items': Op<{ character?: string }, Json>
  'character-sync': Op<{ character?: string, auto?: boolean, read?: 'now' }, Json>
  'trade-history': Op<{ league?: string, read?: 'manual' | 'auto' | 'none' }, Json>
  // PoE 2 stash sync: the file, or a sync (manual: Sync now). on: the switch.
  'poe2-stash': Op<{ league?: string, read?: 'manual' | 'none' }, Json>
  // Net worth's PoE 2 history: read, or add a sync's priced point.
  'poe2-stash-history': Op<{ league: string, point?: Json }, Json>
  'poe2-stash-sync-set': Op<{ on: boolean }, { on: boolean }>
  // Pause the sync: minutes > 0 pauses that long, 0 resumes, none reads.
  'poe2-stash-sync-pause': Op<{ minutes?: number } | NoArgs, { pausedUntil: number | null }>
  // PoE 2 stash sync's left-out trade categories: no args reads, exclude sets.
  // Set all ({ exclude }), or one type on or off ({ category, excluded }).
  'poe2-sync-exclusions': Op<{ exclude?: string[], category?: string, excluded?: boolean } | NoArgs, { excluded: string[], options: Array<{ key: string, label: string }> }>
  'trade-allowance': Op<NoArgs, WokeTradeAllowance>

  // Claude link (Settings › Experimental) and its Suggestions card
  'claude-link-state': Op<NoArgs, ClaudeLinkState>
  'claude-link-set': Op<{ on: boolean }, ClaudeLinkState>
  'claude-link-new-key': Op<NoArgs, ClaudeLinkState>
  // The overlay's answer to a claude-ask event.
  'claude-answer': Op<{ id: string, ok: boolean, data?: Json, error?: string }, Ok>
  'suggestions-list': Op<NoArgs, ClaudeSuggestion[]>
  'suggestion-resolve': Op<{ id: string, status: 'applied' | 'dismissed' }, Ok>
}

export type WokeOp = keyof WokeOps
export type WokeArgs<K extends WokeOp> = WokeOps[K]['args']
export type WokeResult<K extends WokeOp> = WokeOps[K]['result']
export type WokeHandler<K extends WokeOp> = (args: WokeArgs<K>) => Promise<WokeResult<K>>
export type WokeHandlers = { [K in WokeOp]: WokeHandler<K> }

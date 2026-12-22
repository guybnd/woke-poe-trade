// Main-process side of woke modules: one request/response channel,
// with handlers registered by op name.
import { net } from 'electron'
import type { ServerEvents } from '../server'
import { freshConfig } from '../server'
import type { Logger } from '../RemoteLogger'
import type { GameWindow } from '../windowing/GameWindow'
import { deleteBuild, duplicateBuild, importBuild, listBuilds, moveBuild, moveBuildFolder, openBuild, readBuild, renameBuild, restoreBuild, saveLiveBuild, showBuild } from './pob-builds'
import { timelessRewrites } from './pob-timeless'
import { listFilters, readFilter, writeFilter, showFilterFolder, listSounds, readSound, installSound } from './loot-filter'
import { downloadNeverSink2, latestNeverSink2, pruneNeverSink2, readNeverSink2 } from './poe2/neversink'
import { ScreenScanner, MAP_SCAN, ESSENCE_SCAN, RUNESHAPE_SCAN, ensureOcr, readAllEssenceLabels, readAreaMods, readTooltipByCursor, setRuneshapeArea } from './map-scan'
import { combinationsRegion } from './runeshape-vision'
import { WokeHoverTracker } from './hover'
import { readStashTab } from './stash-read'
import { StashWatch } from './stash-watch'
import { TreeOverlay } from './tree-overlay'
import { ATLAS_FIT, ATLAS_PICTURE_FIT } from './tree-fit'
import { perfRecord } from './perf'
import type { OverlayWindow } from '../windowing/OverlayWindow'
import type { GameLogWatcher } from '../host-files/GameLogWatcher'
import { readGameLogTail } from './game-log-tail'
import { readLogRange } from './game-log-range'
import { perfSnapshot, startProcessSampler } from './perf'
import { hotkeyFailures } from './hotkey-failures'
import { marketHandlers, trimOldSnapshots } from './market-store'
import { labLayoutImage } from './lab-layout'
import { sessionHandlers } from './session-store'
import { tradeLogHandlers } from './trade-log'
import { deathRecapHandlers } from './death-recap-store'
import { docHandlers } from './data-files'
import { browsePath, openTextFile, pathStat, saveTextFile } from './settings-files'
import { cachedLiveData, checkLiveData } from './live-data'
import { initPersonal } from './personal'
import { guessUnidArt, cursorInScreenPixels } from './unid-art'
import { initClaudeLink } from './claude-link'
import { userIssue } from './crash-reports'
import { tradeTraffic } from './trade-traffic'
import { tradeAllowance } from './trade-allowance'
import type { WokeHandler, WokeHandlers, WokeOp } from '../../../ipc/woke-ops'

// Typed by ipc/woke-ops.ts. Partial: some are added later (setup window,
// screen readers, the stash reader while it's on).
const handlers: Partial<WokeHandlers> = {
  'pob-list': listBuilds,
  'pob-read': readBuild,
  'pob-open': openBuild,
  'pob-show': showBuild,
  'pob-import': importBuild,
  'pob-rename': renameBuild,
  'pob-move': moveBuild,
  'pob-move-folder': moveBuildFolder,
  'pob-duplicate': duplicateBuild,
  'pob-delete': deleteBuild,
  'pob-restore': restoreBuild,
  'pob-live-save': saveLiveBuild,
  'pob-timeless': timelessRewrites,
  'filter-list': listFilters,
  'filter-read': readFilter,
  'filter-write': writeFilter,
  'filter-folder': showFilterFolder,
  'filter-sounds': listSounds,
  'filter-sound-read': readSound,
  'filter-sound-install': installSound,
  'ns2-latest': async () => await latestNeverSink2(),
  'ns2-download': downloadNeverSink2,
  'ns2-read': readNeverSink2,
  'ns2-prune': pruneNeverSink2,
  'perf-stats': async () => perfSnapshot(),
  'ocr-check': async () => await ensureOcr(),
  'hotkey-failures': async () => hotkeyFailures(),
  'lab-layout-image': labLayoutImage,
  'path-stat': pathStat,
  'live-data-cached': cachedLiveData,
  'live-data-check': async (args) => await checkLiveData(args, async (url, signal) => await net.fetch(url, { signal })),
  'browse-path': browsePath,
  'text-file-save': saveTextFile,
  'text-file-open': openTextFile,
  'unid-art-guess': guessUnidArt,
  ...marketHandlers,
  ...sessionHandlers,
  ...tradeLogHandlers,
  ...deathRecapHandlers,
  ...docHandlers
}

// For main-process parts set up outside initWoke (setup window, crash reports).
export function registerWokeHandler<K extends WokeOp> (op: K, handler: WokeHandler<K>): void {
  (handlers as Record<K, WokeHandler<K>>)[op] = handler
}

// The fake app (testing/fake-host) runs a handler as the overlay would, to
// put main back as a new install has it between tests (signed out).
export async function runWokeHandler<K extends WokeOp> (op: K, args: Parameters<WokeHandler<K>>[0]): Promise<unknown> {
  const handler = handlers[op] as ((args: unknown) => Promise<unknown>) | undefined
  return handler ? await handler(args) : undefined
}

const TRIM_AFTER_START_MS = 60_000

export function initWoke (server: ServerEvents, logger: Logger, poeWindow: GameWindow, gameLog: GameLogWatcher): void {
  // Old price snapshots go a minute in, out of the way of the start.
  setTimeout(() => {
    trimOldSnapshots()
      .then(n => { if (n) logger.write(`info [market] Trimmed ${n} old price snapshots (day rows kept)`) })
      .catch((e: unknown) => { logger.write(`error [market] Trimming old snapshots failed: ${String(e)}`) })
  }, TRIM_AFTER_START_MS).unref?.()
  registerWokeHandler('config-fresh', async (args) => await freshConfig(typeof args?.waitMs === 'number' ? args.waitMs : undefined))
  registerWokeHandler('game-log-tail', async (args) => await readGameLogTail(gameLog, args ?? undefined))
  // "Report an issue" (Settings, Ctrl+Space): builds or opens the GitHub link.
  registerWokeHandler('issue-report', async (args) => await userIssue(args, logger))
  registerWokeHandler('game-log-range', async (args) => await readLogRange(gameLog.actualPath, Number(args?.from), Number(args?.to), args?.sessions === true))
  // Follow the running game's Client.txt (another drive, another Steam
  // library) instead of a stale copy in a default folder.
  poeWindow.onAttach(() => { gameLog.gameStarted().catch(() => {}) })
  let runeshapeScanner: ScreenScanner | null = null
  for (const kind of [MAP_SCAN, ESSENCE_SCAN, RUNESHAPE_SCAN]) {
    const scanner = new ScreenScanner(server, logger, poeWindow, kind)
    if (kind === RUNESHAPE_SCAN) runeshapeScanner = scanner
    const topic = kind.topic
    registerWokeHandler(`${topic}-start`, async (args) => {
      if ((args as { once?: boolean } | null)?.once === true) return await scanner.startOnce()
      const res = await scanner.start()
      scanner.keepWatching()
      return res
    })
    registerWokeHandler(`${topic}-stop`, async () => scanner.stop())
    registerWokeHandler(`${topic}-reread`, async () => scanner.reread())
    registerWokeHandler(`${topic}-status`, async () => ({ running: scanner.isRunning, paused: scanner.isPaused, rolling: scanner.isRolling, auto: scanner.isAuto }))
    registerWokeHandler(`${topic}-auto-start`, async () => await scanner.autoStart())
    registerWokeHandler(`${topic}-auto-stop`, async () => scanner.autoStop())
    if (kind.canRoll && topic === 'map-scan') registerWokeHandler('map-scan-roll', async () => await scanner.roll())
  }
  registerWokeHandler('essence-scan-once', async () => await readAllEssenceLabels(poeWindow))
  // Expedition Solver's scan area: set by hand, or back to the built-in place.
  registerWokeHandler('runeshape-scan-area', async (args) => {
    setRuneshapeArea(args?.area ?? null)
    runeshapeScanner?.reread()
    const b = poeWindow.bounds
    const auto = b.width && b.height ? combinationsRegion(b.width, b.height) : null
    return { auto: auto && { x: auto.x / b.width, y: auto.y / b.height, width: auto.width / b.width, height: auto.height / b.height } }
  })
  registerWokeHandler('runeshape-scan-tooltip', async () => await readTooltipByCursor(poeWindow))
  registerWokeHandler('runeshape-scan-cursor', async () => {
    const b = poeWindow.bounds
    if (!b.width || !b.height) return null
    const p = cursorInScreenPixels()
    return { x: (p.x - b.x) / b.width, y: (p.y - b.y) / b.height }
  })
  registerWokeHandler('area-mods-read', async (args) => await readAreaMods(poeWindow, Number(args?.delayMs) || 0))
  const stashWatch = new StashWatch(() => {
    server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'stash-clear', data: null } })
  })
  registerWokeHandler('stash-read', async () => {
    const { width, height } = poeWindow.bounds
    if (!width || !height) return { found: false }
    const t0 = performance.now()
    const res = readStashTab(poeWindow.screenshot(), width, height)
    perfRecord('Stash outlines: read', performance.now() - t0)
    if (res.found) stashWatch.start()
    return res
  })
  registerWokeHandler('stash-watch-stop', async () => { stashWatch.stop(); return null })

  // The trade allowance from the site's own replies (trade-allowance.ts):
  // price checks through the proxy and the PoE 2 stash sync, both games.
  tradeTraffic.listen((kind, status, headers, tag) => { tradeAllowance.record(kind, status, headers, { source: 'overlay', tool: tag.tool, category: tag.type }) })
  tradeAllowance.listen((data) => {
    server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'trade-allowance', data } })
  })
  registerWokeHandler('trade-allowance', async () => tradeAllowance.snapshot())

  const treeOverlay = new TreeOverlay(poeWindow, (data) => {
    server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'tree-overlay', data } })
  })
  registerWokeHandler('tree-overlay-points', async (args) => { treeOverlay.setPoints(args); return null })
  registerWokeHandler('tree-overlay-fit', async (args) => treeOverlay.hasPoints ? treeOverlay.fit(args) : { ok: false, reason: 'no-points' })
  registerWokeHandler('tree-overlay-stop', async () => { treeOverlay.stop(); return null })
  registerWokeHandler('tree-overlay-tip', async (on) => { treeOverlay.watchTreeKey(on === true); return null })
  // The selected atlas strategy over the game's atlas tree: the same reading,
  // with the atlas's zoom steps and blue lit lines.
  const atlasOverlay = new TreeOverlay(poeWindow, (data) => {
    server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'atlas-overlay', data } })
  }, ATLAS_FIT, 'blue')
  registerWokeHandler('atlas-overlay-points', async (args) => { atlasOverlay.setPoints(args); return null })
  registerWokeHandler('atlas-overlay-fit', async (args) => atlasOverlay.hasPoints ? atlasOverlay.fit(args) : { ok: false, reason: 'no-points' })
  registerWokeHandler('atlas-overlay-stop', async () => { atlasOverlay.stop(); return null })
  // Screenshots of the atlas tree, pasted or picked in Atlas strategies: their
  // own reader, so the Alt+T drawing's fit and points are never touched.
  const atlasShots = new TreeOverlay(poeWindow, () => {}, ATLAS_FIT, 'blue')
  registerWokeHandler('atlas-shot-points', async (args) => { atlasShots.setPoints(args); return null })
  registerWokeHandler('atlas-shot-read', async (args) => atlasShots.readImage(args, ATLAS_PICTURE_FIT))

  // The stash reader: off unless the player turned it on (or personal.flag).
  // Off, nothing is registered but these three answers.
  const personalOps = new Set<WokeOp>()
  const personal = initPersonal({
    register: (op, handler) => {
      // Never over an always-on handler: turning it off would remove that one.
      if (Object.prototype.hasOwnProperty.call(handlers, op)) {
        logger.write(`error [personal] ${op} is taken`)
        return
      }
      registerWokeHandler(op, handler)
      personalOps.add(op)
    },
    unregister: (op) => {
      if (personalOps.delete(op)) delete handlers[op] // eslint-disable-line @typescript-eslint/no-dynamic-delete
    },
    broadcast: (topic, data) => { server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic, data } }) },
    logger,
    gameLog
  })
  registerWokeHandler('personal-flag', async () => personal.state())
  registerWokeHandler('personal-set', async (args) => await personal.setOn(args?.on === true))
  registerWokeHandler('experimental-set', async (args) => {
    const unlocked = args?.unlocked === true
    if (!unlocked) await claudeLink.turnOff()
    return await personal.setUnlocked(unlocked)
  })

  // The Claude link: read-only calls into the same handlers the overlay uses.
  const claudeLink = initClaudeLink({
    server,
    logger,
    register: registerWokeHandler,
    op: async (op, args) => {
      const handler = Object.prototype.hasOwnProperty.call(handlers, op)
        ? handlers[op as WokeOp] as ((args: unknown) => Promise<unknown>) | undefined
        : undefined
      if (!handler) throw new Error(`Not available now: ${op}`)
      return await handler(args)
    }
  })

  server.onEventAnyClient('CLIENT->MAIN::woke-request', ({ id, op, args }) => {
    // Own keys only: an op like "constructor" must not reach Object.prototype.
    // The op and args come over a socket: the types in woke-ops.ts are what
    // the overlay sends, and handlers still check what they rely on.
    const handler = Object.prototype.hasOwnProperty.call(handlers, op)
      ? handlers[op] as ((args: unknown) => Promise<unknown>) | undefined
      : undefined
    const reply = (payload: { ok: boolean, data?: unknown, error?: string }) => {
      server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-response', payload: { id, ...payload } })
    }
    if (!handler) {
      reply({ ok: false, error: `Unknown op: ${op}` })
      return
    }
    Promise.resolve()
      .then(async () => await handler(args))
      .then(data => reply({ ok: true, data }))
      .catch((err: unknown) => {
        logger.write(`error [woke] ${op}: ${String(err)}`)
        reply({ ok: false, error: err instanceof Error ? err.message : String(err) })
      })
  })

  startProcessSampler(() => poeWindow.isActive)
}

// Needs the overlay window, which main.ts creates later than initWoke runs.
export function initWokeOverlay (server: ServerEvents, overlay: OverlayWindow): void {
  new WokeHoverTracker(server, overlay) // eslint-disable-line no-new
}

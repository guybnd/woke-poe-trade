// Reads your deaths from Client.txt as they happen, and the mods of the maps
// they were in: from the maps you check, and in PoE 1 from the game's own mod
// list on screen. Saved by store.ts. Called once, from the Sessions window's setup.
import { onUnmounted } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { parseClipboard } from '@/parser'
import { followGameLog } from '../shared/game-log'
import { activeGame } from '../game'
import { hostRequest } from '../shared/host'
import { TooltipMatcher } from '../map-mods/tooltip-parse'
import { allAreaMods } from '../map-mods/data'
import { parseAreaModLines } from './area-list'
import { DeathTracker } from './death-log'
import type { AreaRules, LogEvents, MapCheck, MapEntry } from './death-log'
import type { Poe2DeathRules } from './poe2/rules'
import { checkFromItem, useDeathRecap } from './store'

// The game's own mod list, read off the screen after the map has drawn. It only
// looks: nothing goes to the game. No list (collapsed) means the check stands.
// Main does the waiting, so the overlay's page has no timers waking it in a map.
const READ_WAITS_MS = [3000, 5000]

export function recordDeaths (): void {
  const store = useDeathRecap()
  store.load()

  // PoE 2: its own map rules and waystone matching (poe2/rules.ts), loaded
  // before the log is read.
  const poe2 = activeGame.value === 'poe2'
  let poe2Rules: Poe2DeathRules | null = null

  let live = false
  // A line can be in the tail and also queued live while the tail was loading.
  let tailLines = new Set<string>()
  const events: LogEvents = {
    onMap: (map) => {
      store.enterMap(map, live, poe2Rules?.match)
      // The on-screen list reader knows PoE 1's map mods only.
      if (live && !poe2) readModList(map)
    },
    onDeath: (death) => { store.addDeath(death) }
  }
  let tracker = new DeathTracker(events)

  let matcher: TooltipMatcher | null = null
  let readToken = 0
  let ocrMissing = false
  onUnmounted(() => { readToken++ })

  function readModList (map: MapEntry) {
    const token = ++readToken
    if (ocrMissing || store.runByKey.value.get(map.key)?.match === 'screen') return
    const here = () => token === readToken && tracker.currentKey === map.key
    const attempt = async (i: number) => {
      let lines: string[] | null = null
      try {
        const read = await hostRequest('area-mods-read', { delayMs: READ_WAITS_MS[i] }, 20_000)
        // No OCR files: the checks still work. Other failures get the next try.
        if (read.ocrMissing) ocrMissing = true
        lines = read.lines
      } catch {}
      if (ocrMissing || !here()) return
      if (lines) {
        matcher ??= new TooltipMatcher(allAreaMods())
        const { mods, weak } = parseAreaModLines(lines, matcher)
        if (mods.length || weak.length) store.readFromScreen(map, mods, weak)
      }
      // Always both tries: a tooltip can hide part of the list on one of them.
      if (i + 1 < READ_WAITS_MS.length) await attempt(i + 1)
    }
    attempt(0).catch(() => {})
  }

  // The tail gives what happened while the app was closed, and where you are now.
  const follow = () => followGameLog({
    since: () => null,
    onTail: (tail) => {
      live = false
      tailLines = new Set(tail.lines)
      for (const line of tail.lines) tracker.feed(line, Date.now())
    },
    onLines: (lines) => {
      live = true
      for (const { line, at } of lines) {
        if (!tailLines.delete(line)) tracker.feed(line, at)
      }
    }
  })
  // PoE 2 starts following after setup, outside the component's scope: stopped by hand.
  let unmounted = false
  let stopFollow: (() => void) | null = null
  onUnmounted(() => { unmounted = true; stopFollow?.() })
  // Waystones checked before PoE 2's rules are in wait for them.
  const waitingChecks: MapCheck[] = []
  function loadPoe2 () {
    import('./poe2/rules')
      .then(m => m.loadPoe2DeathRules())
      .then(rules => {
        if (unmounted) return
        poe2Rules = rules
        tracker = new DeathTracker(events, rules.areas satisfies AreaRules)
        for (const check of waitingChecks.splice(0)) addCheck(check)
        stopFollow = follow()
      })
      .catch(e => {
        console.warn('[death-recap] PoE 2 rules did not load, trying again', e)
        if (!unmounted) setTimeout(loadPoe2, 30_000)
      })
  }
  if (poe2) loadPoe2()
  else follow()

  // Every way of reading a map counts: the map check, price check and item info.
  const items = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
    if (!e.clipboard.startsWith(poe2 ? 'Item Class: Waystones' : 'Item Class: Maps')) return
    const item = parseClipboard(e.clipboard).unwrapOr(null)
    const check = item && checkFromItem(item, Date.now())
    if (!check) return
    const placed = { ...check, position: e.position }
    if (poe2 && !poe2Rules) waitingChecks.push(placed)
    else addCheck(placed)
  })
  onUnmounted(() => { items.abort() })
  function addCheck (check: MapCheck) {
    if (poe2Rules) check.unknown = check.unknown.map(poe2Rules.clean)
    store.addCheck(check)
  }
}

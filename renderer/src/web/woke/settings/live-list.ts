// Settings edits a copy of the config and merges it into the live one
// (SettingsShell.vue, merge-live.ts). A tool's PoE 2 list that doesn't exist
// yet (Regex library, Trade searches: game-list.ts) is made on the LIVE
// widget, then copied into Settings' copy and into the snapshot it last
// committed. Settings and the live window then never each make a list of
// their own, which the merge would settle by keeping only Settings' one.
import { toRaw } from 'vue'

type BasePatch = (wmId: number, key: string, value: unknown) => void
let patchBase: BasePatch | null = null

// SettingsShell hands in how to change its last committed snapshot.
export function onBasePatch (fn: BasePatch | null): void {
  patchBase = fn
}

type WithPoe2 = { wmId: number, poe2?: { entries?: unknown } }

// Makes the list on the live widget (in `liveWidgets`, AppConfig().widgets)
// with `make` (the tool's gameList), and puts the same into the copy and the
// snapshot. Returns whether it did. No app imports: tests load it on its own.
export function adoptLiveList<W extends WithPoe2> (copy: W, make: (live: W) => object, liveWidgets: readonly unknown[]): boolean {
  if (Array.isArray(toRaw(copy).poe2?.entries)) return false
  const live = (liveWidgets as WithPoe2[]).find(w => w.wmId === copy.wmId) as W | undefined
  if (!live) return false
  const made = JSON.parse(JSON.stringify(toRaw(make(live)))) as W['poe2']
  patchBase?.(copy.wmId, 'poe2', JSON.parse(JSON.stringify(made)))
  copy.poe2 = made
  return true
}

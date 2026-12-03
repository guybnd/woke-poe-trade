// Patch marks for a chart's time range. The list and its merge live in
// patch-marks.ts, loaded on the first chart that asks.
import { computed, shallowRef } from 'vue'
import type { ComputedRef } from 'vue'
import { activeGame } from '../game'
import type { PatchMark } from './patch-marks'
import { seenRev } from './game-version'

export type { PatchMark }

const mod = shallowRef<typeof import('./patch-marks') | null>(null)
let loading = false

export function usePatchMarks (span: () => [number, number] | null): ComputedRef<PatchMark[]> {
  if (!mod.value && !loading) {
    loading = true
    import('./patch-marks').then(m => { mod.value = m; m.startLivePatches() }).catch(() => { loading = false })
  }
  return computed(() => {
    const s = span()
    return s && mod.value ? mod.value.patchMarks(activeGame.value, s[0], s[1], seenRev.value) : []
  })
}

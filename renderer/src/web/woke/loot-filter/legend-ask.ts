// Opens the filter window's Legend tab (Guy 2026-11-29, pick D) on a class:
// a Loot page header or What's new asks; the editor takes the ask when it's
// fresh (it may mount after the ask).
import { ref } from 'vue'

export const legendAsk = ref<{ at: number, kind: string | null }>({ at: 0, kind: null })
export function askLegend (kind: string | null = null) { legendAsk.value = { at: Date.now(), kind } }

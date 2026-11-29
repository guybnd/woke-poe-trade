// Opens How the filter works on its Legend (Guy 2026-11-29, idea 7): a Loot
// page header or What's new asks; the editor opens it when the ask is
// fresh (it may mount after the ask).
import { ref } from 'vue'

export const legendAsk = ref(0)
export function askLegend () { legendAsk.value = Date.now() }

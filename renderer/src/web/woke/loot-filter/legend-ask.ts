// Opens How the filter works on its Legend (Guy 2026-11-29, idea 7): a Loot
// page header asks, the editor opens it.
import { ref } from 'vue'

export const legendAsk = ref(0)
export function askLegend () { legendAsk.value++ }

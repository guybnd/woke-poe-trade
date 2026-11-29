// Whether the Loot pages' On the ground panel is open (Guy's S1, 2026-11-29:
// a side panel that folds to a strip). Shared by every page and remembered
// on this PC.
import { ref, watch } from 'vue'

const KEY = 'woke-loot-ground-open'

function load (): boolean {
  try { return localStorage.getItem(KEY) !== '0' } catch { return true }
}

export const groundOpen = ref(load())

watch(groundOpen, v => {
  try { localStorage.setItem(KEY, v ? '1' : '0') } catch {}
})
